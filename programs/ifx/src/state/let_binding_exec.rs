use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;
use anchor_lang::solana_program::instruction::get_stack_height;
use anchor_lang::solana_program::rent::Rent;
use solana_stake_interface::state::StakeStateV2;
use spl_token::solana_program::program_option::COption;
use spl_token::solana_program::program_pack::Pack;
use spl_token::state::{Account as SplAccount, Mint as SplMint};
use spl_token_2022::extension::transfer_fee::{TransferFeeAmount, TransferFeeConfig};
use spl_token_2022::extension::{
    default_account_state::DefaultAccountState, BaseStateWithExtensions, StateWithExtensions,
};
use spl_token_2022::state::{Account as Spl2022Account, Mint as Spl2022Mint};

use crate::{
    error::ErrorCode,
    pseudocode,
    state::types::{LetArgs, LetBinding, ValueType},
    state::value_codec::{copy_from, encode_typed, TypedValue, ValueBytes},
};

use super::frame_access::{FrameReader, FrameWriter};
use super::frame_account::FrameAccount;
use super::let_exec::{eval_expr, get_remaining, infer_expr_ty};
use super::stake_load::{
    load_stake_state, require_stake_delegation, require_stake_meta, require_stake_record,
    stake_state_tag,
};
use super::upgradeable_load::{
    load_upgradeable_state, program_data_tag, require_program, require_program_data,
};

const SPL_TOKEN_ACCOUNT_LEN: usize = SplAccount::LEN;
const SPL_TOKEN_MINT_LEN: usize = SplMint::LEN;

/// Base fields unpacked once per Token-2022 token account (`account_index`) per `ifx_let`.
#[derive(Clone, Copy, Default)]
struct Token2022AccountCache {
    base: Option<(u64, u64, u8)>,
    transfer_fee_withheld: Option<u64>,
}

/// Base + extension fields unpacked once per Token-2022 mint per `ifx_let`.
#[derive(Clone, Copy, Default)]
struct Token2022MintCache {
    base: Option<(u64, u8)>,
    transfer_fee_config: Option<(u16, u64, u64)>,
    default_account_state: Option<u8>,
}

/// Per-`ifx_let` batch: short borrows + owned field cache (no full account-data heap copy).
struct LetBatchCache {
    token2022_accounts: Vec<Option<Token2022AccountCache>>,
    token2022_mints: Vec<Option<Token2022MintCache>>,
}

impl LetBatchCache {
    fn new() -> Self {
        Self {
            token2022_accounts: Vec::new(),
            token2022_mints: Vec::new(),
        }
    }

    fn account_slot(&mut self, account_index: u8) -> &mut Token2022AccountCache {
        let i = account_index as usize;
        if i >= self.token2022_accounts.len() {
            self.token2022_accounts.resize_with(i + 1, || None);
        }
        self.token2022_accounts[i].get_or_insert_with(Token2022AccountCache::default)
    }

    fn mint_slot(&mut self, account_index: u8) -> &mut Token2022MintCache {
        let i = account_index as usize;
        if i >= self.token2022_mints.len() {
            self.token2022_mints.resize_with(i + 1, || None);
        }
        self.token2022_mints[i].get_or_insert_with(Token2022MintCache::default)
    }
}

fn ensure_token2022_account_base<'info>(
    remaining: &'info [AccountInfo<'info>],
    cache: &mut LetBatchCache,
    account_index: u8,
) -> Result<(u64, u64, u8)> {
    let slot = cache.account_slot(account_index);
    if let Some(base) = slot.base {
        return Ok(base);
    }
    let acc = get_remaining(remaining, account_index)?;
    require_owner_bytes(acc, &spl_token_2022::ID.to_bytes())?;
    let data = acc.try_borrow_data()?;
    require!(
        data.len() >= Spl2022Account::LEN,
        ErrorCode::AccountDataLenMismatch
    );
    let parsed = StateWithExtensions::<Spl2022Account>::unpack(&data)
        .map_err(|_| ErrorCode::SplToken2022UnpackFailed)?;
    let base = (
        parsed.base.amount,
        parsed.base.delegated_amount,
        parsed.base.state as u8,
    );
    slot.base = Some(base);
    Ok(base)
}

fn ensure_token2022_transfer_fee_withheld<'info>(
    remaining: &'info [AccountInfo<'info>],
    cache: &mut LetBatchCache,
    account_index: u8,
) -> Result<u64> {
    let slot = cache.account_slot(account_index);
    if let Some(v) = slot.transfer_fee_withheld {
        return Ok(v);
    }
    let acc = get_remaining(remaining, account_index)?;
    require_owner_bytes(acc, &spl_token_2022::ID.to_bytes())?;
    let data = acc.try_borrow_data()?;
    require!(
        data.len() >= Spl2022Account::LEN,
        ErrorCode::AccountDataLenMismatch
    );
    let parsed = StateWithExtensions::<Spl2022Account>::unpack(&data)
        .map_err(|_| ErrorCode::SplToken2022UnpackFailed)?;
    let ext = parsed
        .get_extension::<TransferFeeAmount>()
        .map_err(|_| ErrorCode::Token2022ExtensionNotPresent)?;
    let v = ext.withheld_amount.into();
    slot.transfer_fee_withheld = Some(v);
    Ok(v)
}

fn ensure_token2022_mint_base<'info>(
    remaining: &'info [AccountInfo<'info>],
    cache: &mut LetBatchCache,
    account_index: u8,
) -> Result<(u64, u8)> {
    let slot = cache.mint_slot(account_index);
    if let Some(base) = slot.base {
        return Ok(base);
    }
    let acc = get_remaining(remaining, account_index)?;
    require_owner_bytes(acc, &spl_token_2022::ID.to_bytes())?;
    let data = acc.try_borrow_data()?;
    require!(
        data.len() >= Spl2022Mint::LEN,
        ErrorCode::AccountDataLenMismatch
    );
    let parsed = StateWithExtensions::<Spl2022Mint>::unpack(&data)
        .map_err(|_| ErrorCode::SplToken2022UnpackFailed)?;
    let base = (parsed.base.supply, parsed.base.decimals);
    slot.base = Some(base);
    Ok(base)
}

fn ensure_token2022_transfer_fee_config<'info>(
    remaining: &'info [AccountInfo<'info>],
    cache: &mut LetBatchCache,
    account_index: u8,
) -> Result<(u16, u64, u64)> {
    let slot = cache.mint_slot(account_index);
    if let Some(cfg) = slot.transfer_fee_config {
        return Ok(cfg);
    }
    let acc = get_remaining(remaining, account_index)?;
    require_owner_bytes(acc, &spl_token_2022::ID.to_bytes())?;
    let data = acc.try_borrow_data()?;
    require!(
        data.len() >= Spl2022Mint::LEN,
        ErrorCode::AccountDataLenMismatch
    );
    let parsed = StateWithExtensions::<Spl2022Mint>::unpack(&data)
        .map_err(|_| ErrorCode::SplToken2022UnpackFailed)?;
    let ext = parsed
        .get_extension::<TransferFeeConfig>()
        .map_err(|_| ErrorCode::Token2022ExtensionNotPresent)?;
    let cfg = (
        ext.newer_transfer_fee.transfer_fee_basis_points.into(),
        ext.newer_transfer_fee.maximum_fee.into(),
        ext.withheld_amount.into(),
    );
    slot.transfer_fee_config = Some(cfg);
    Ok(cfg)
}

fn ensure_token2022_default_account_state<'info>(
    remaining: &'info [AccountInfo<'info>],
    cache: &mut LetBatchCache,
    account_index: u8,
) -> Result<u8> {
    let slot = cache.mint_slot(account_index);
    if let Some(v) = slot.default_account_state {
        return Ok(v);
    }
    let acc = get_remaining(remaining, account_index)?;
    require_owner_bytes(acc, &spl_token_2022::ID.to_bytes())?;
    let data = acc.try_borrow_data()?;
    require!(
        data.len() >= Spl2022Mint::LEN,
        ErrorCode::AccountDataLenMismatch
    );
    let parsed = StateWithExtensions::<Spl2022Mint>::unpack(&data)
        .map_err(|_| ErrorCode::SplToken2022UnpackFailed)?;
    let ext = parsed
        .get_extension::<DefaultAccountState>()
        .map_err(|_| ErrorCode::Token2022ExtensionNotPresent)?;
    let v: u8 = ext.state;
    slot.default_account_state = Some(v);
    Ok(v)
}

pub fn execute_let<'info>(
    frame: &'info AccountInfo<'info>,
    remaining: &'info [AccountInfo<'info>],
    args: LetArgs,
) -> Result<()> {
    require!(get_stack_height() == 1, ErrorCode::LetNotTopLevel);

    let mut cache = LetBatchCache::new();
    let fa = FrameAccount::try_from(frame)?;
    let frame_key = *frame.key;
    let frame_data_len = fa.layout().total_data_len();
    for binding in args.bindings.iter() {
        let (ty, bytes) = fa.with_read(|tape| {
            eval_binding(
                &tape,
                remaining,
                &mut cache,
                binding,
                frame_key,
                frame_data_len,
            )
        })?;
        let idx = fa.with_write(|tape| tape.append_value(ty, bytes.as_slice()))?;
        pseudocode::log_let_binding(idx, binding, ty, bytes.as_slice());
    }

    Ok(())
}

fn eval_binding<'info>(
    frame: &impl FrameReader,
    remaining: &'info [AccountInfo<'info>],
    cache: &mut LetBatchCache,
    binding: &LetBinding,
    frame_key: Pubkey,
    frame_data_len: u32,
) -> Result<(ValueType, ValueBytes)> {
    let bytes = match binding {
        LetBinding::AccountDataSlice {
            ty,
            account_index,
            offset,
            expected_program_owner,
        } => load_account_data_slice(
            remaining,
            *account_index,
            *offset,
            *ty,
            *expected_program_owner,
        )?,
        LetBinding::AccountLamports { account_index } => {
            load_account_lamports(remaining, *account_index)?
        }
        LetBinding::AccountDataLen { account_index } => {
            load_account_data_len(remaining, *account_index, frame_key, frame_data_len)?
        }
        LetBinding::AccountKey { account_index } => load_account_key(remaining, *account_index)?,
        LetBinding::ConstPubkey { bytes } => {
            encode_typed(ValueType::Pubkey, TypedValue::Pubkey(*bytes))?
        }
        LetBinding::FrameGeneration => {
            encode_typed(ValueType::U64, TypedValue::U64(frame.generation()?))?
        }
        LetBinding::FrameIndexCount => {
            encode_typed(ValueType::U16, TypedValue::U16(frame.index_count()?))?
        }
        LetBinding::AccountIsSigner { account_index } => {
            let acc = get_remaining(remaining, *account_index)?;
            encode_typed(ValueType::Bool, TypedValue::Bool(acc.is_signer))?
        }
        LetBinding::AccountIsWritable { account_index } => {
            let acc = get_remaining(remaining, *account_index)?;
            encode_typed(ValueType::Bool, TypedValue::Bool(acc.is_writable))?
        }
        LetBinding::StakeDelegationStake { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let delegation = require_stake_delegation(&state)?;
            encode_typed(ValueType::U64, TypedValue::U64(delegation.stake))?
        }
        LetBinding::StakeDelegationActivationEpoch { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let delegation = require_stake_delegation(&state)?;
            encode_typed(ValueType::U64, TypedValue::U64(delegation.activation_epoch))?
        }
        LetBinding::StakeDelegationDeactivationEpoch { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let delegation = require_stake_delegation(&state)?;
            encode_typed(
                ValueType::U64,
                TypedValue::U64(delegation.deactivation_epoch),
            )?
        }
        LetBinding::StakeLockupUnixTimestamp { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let meta = require_stake_meta(&state)?;
            encode_typed(ValueType::I64, TypedValue::I64(meta.lockup.unix_timestamp))?
        }
        LetBinding::StakeLockupEpoch { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let meta = require_stake_meta(&state)?;
            encode_typed(ValueType::U64, TypedValue::U64(meta.lockup.epoch))?
        }
        LetBinding::StakeAuthorizedStaker { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let meta = require_stake_meta(&state)?;
            encode_typed(
                ValueType::Pubkey,
                TypedValue::Pubkey(meta.authorized.staker.to_bytes()),
            )?
        }
        LetBinding::StakeAuthorizedWithdrawer { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let meta = require_stake_meta(&state)?;
            encode_typed(
                ValueType::Pubkey,
                TypedValue::Pubkey(meta.authorized.withdrawer.to_bytes()),
            )?
        }
        LetBinding::StakeDelegationVoter { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let delegation = require_stake_delegation(&state)?;
            encode_typed(
                ValueType::Pubkey,
                TypedValue::Pubkey(delegation.voter_pubkey.to_bytes()),
            )?
        }
        LetBinding::SplMintIsInitialized { account_index } => {
            let mint = load_spl_token_mint(remaining, *account_index)?;
            encode_typed(ValueType::Bool, TypedValue::Bool(mint.is_initialized))?
        }
        LetBinding::SplMintMintAuthority { account_index } => {
            let mint = load_spl_token_mint(remaining, *account_index)?;
            encode_coption_pubkey(mint.mint_authority)?
        }
        LetBinding::SplMintFreezeAuthority { account_index } => {
            let mint = load_spl_token_mint(remaining, *account_index)?;
            encode_coption_pubkey(mint.freeze_authority)?
        }
        LetBinding::SplToken2022MintIsInitialized { account_index } => {
            let mint = load_spl_token_2022_mint_base(remaining, *account_index)?;
            encode_typed(ValueType::Bool, TypedValue::Bool(mint.is_initialized))?
        }
        LetBinding::SplToken2022MintMintAuthority { account_index } => {
            let mint = load_spl_token_2022_mint_base(remaining, *account_index)?;
            encode_coption_pubkey(mint.mint_authority)?
        }
        LetBinding::SplToken2022MintFreezeAuthority { account_index } => {
            let mint = load_spl_token_2022_mint_base(remaining, *account_index)?;
            encode_coption_pubkey(mint.freeze_authority)?
        }
        LetBinding::AccountProgramOwner { account_index } => {
            load_account_program_owner(remaining, *account_index)?
        }
        LetBinding::AccountExecutable { account_index } => {
            let acc = get_remaining(remaining, *account_index)?;
            encode_typed(ValueType::Bool, TypedValue::Bool(acc.executable))?
        }
        LetBinding::AccountRentEpoch { account_index } => {
            let acc = get_remaining(remaining, *account_index)?;
            // Solana 3.x: legacy `rent_epoch` ABI slot (`_unused` on `AccountInfo`).
            #[allow(deprecated)]
            let rent_epoch = acc._unused;
            encode_typed(ValueType::U64, TypedValue::U64(rent_epoch))?
        }
        LetBinding::SplTokenAccountMint { account_index } => {
            let acc = load_spl_token_account(remaining, *account_index)?;
            encode_typed(ValueType::Pubkey, TypedValue::Pubkey(acc.mint.to_bytes()))?
        }
        LetBinding::SplTokenAccountOwner { account_index } => {
            let acc = load_spl_token_account(remaining, *account_index)?;
            encode_typed(ValueType::Pubkey, TypedValue::Pubkey(acc.owner.to_bytes()))?
        }
        LetBinding::SplTokenAccountDelegate { account_index } => {
            let acc = load_spl_token_account(remaining, *account_index)?;
            encode_coption_pubkey(acc.delegate)?
        }
        LetBinding::SplTokenAccountCloseAuthority { account_index } => {
            let acc = load_spl_token_account(remaining, *account_index)?;
            encode_coption_pubkey(acc.close_authority)?
        }
        LetBinding::SplTokenAccountIsNative { account_index } => {
            let acc = load_spl_token_account(remaining, *account_index)?;
            encode_coption_u64(acc.is_native)?
        }
        LetBinding::SplTokenAccountOwnerIsDerived { account_index } => {
            let acc_info = get_remaining(remaining, *account_index)?;
            let acc = load_spl_token_account(remaining, *account_index)?;
            let derived =
                spl_token_owner_is_derived(acc_info, &acc.owner, &acc.mint, &spl_token::ID);
            encode_typed(ValueType::Bool, TypedValue::Bool(derived))?
        }
        LetBinding::SplToken2022AccountMint { account_index } => {
            let acc = load_spl_token_2022_account(remaining, *account_index)?;
            encode_typed(ValueType::Pubkey, TypedValue::Pubkey(acc.mint.to_bytes()))?
        }
        LetBinding::SplToken2022AccountOwner { account_index } => {
            let acc = load_spl_token_2022_account(remaining, *account_index)?;
            encode_typed(ValueType::Pubkey, TypedValue::Pubkey(acc.owner.to_bytes()))?
        }
        LetBinding::SplToken2022AccountDelegate { account_index } => {
            let acc = load_spl_token_2022_account(remaining, *account_index)?;
            encode_coption_pubkey(acc.delegate)?
        }
        LetBinding::SplToken2022AccountCloseAuthority { account_index } => {
            let acc = load_spl_token_2022_account(remaining, *account_index)?;
            encode_coption_pubkey(acc.close_authority)?
        }
        LetBinding::SplToken2022AccountIsNative { account_index } => {
            let acc = load_spl_token_2022_account(remaining, *account_index)?;
            encode_coption_u64(acc.is_native)?
        }
        LetBinding::SplToken2022AccountOwnerIsDerived { account_index } => {
            let acc_info = get_remaining(remaining, *account_index)?;
            let acc = load_spl_token_2022_account(remaining, *account_index)?;
            let derived =
                spl_token_owner_is_derived(acc_info, &acc.owner, &acc.mint, &spl_token_2022::ID);
            encode_typed(ValueType::Bool, TypedValue::Bool(derived))?
        }
        LetBinding::StakeAccountState { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            encode_typed(ValueType::U8, TypedValue::U8(stake_state_tag(&state)))?
        }
        LetBinding::StakeLockupCustodian { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let meta = require_stake_meta(&state)?;
            encode_typed(
                ValueType::Pubkey,
                TypedValue::Pubkey(meta.lockup.custodian.to_bytes()),
            )?
        }
        LetBinding::StakeRentExemptReserve { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let meta = require_stake_meta(&state)?;
            encode_typed(ValueType::U64, TypedValue::U64(meta.rent_exempt_reserve))?
        }
        LetBinding::StakeCreditsObserved { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let stake = require_stake_record(&state)?;
            encode_typed(ValueType::U64, TypedValue::U64(stake.credits_observed))?
        }
        LetBinding::StakeStakeFlags { account_index } => {
            let state = load_stake_state(remaining, *account_index)?;
            let flags_byte = match &state {
                StakeStateV2::Stake(_, _, flags) => {
                    borsh::to_vec(flags).map_err(|_| ErrorCode::StakeUnpackFailed)?[0]
                }
                _ => return err!(ErrorCode::StakeStateMismatch),
            };
            encode_typed(ValueType::U8, TypedValue::U8(flags_byte))?
        }
        LetBinding::UpgradeableProgramDataTag { account_index } => {
            let state = load_upgradeable_state(remaining, *account_index)?;
            encode_typed(ValueType::U32, TypedValue::U32(program_data_tag(&state)))?
        }
        LetBinding::UpgradeableProgramDataUpgradeAuthority { account_index } => {
            let state = load_upgradeable_state(remaining, *account_index)?;
            let (_, auth) = require_program_data(state)?;
            encode_option_pubkey(auth)?
        }
        LetBinding::UpgradeableProgramProgramDataAddress { account_index } => {
            let state = load_upgradeable_state(remaining, *account_index)?;
            let addr = require_program(state)?;
            encode_typed(ValueType::Pubkey, TypedValue::Pubkey(addr.to_bytes()))?
        }
        LetBinding::Eval { expr } => {
            let ty = infer_expr_ty(frame, expr)?;
            return Ok((ty, eval_expr(frame, ty, expr)?));
        }
        LetBinding::SysvarClockSlot => {
            encode_typed(ValueType::U64, TypedValue::U64(Clock::get()?.slot))?
        }
        LetBinding::SysvarClockEpochStartTimestamp => encode_typed(
            ValueType::I64,
            TypedValue::I64(Clock::get()?.epoch_start_timestamp),
        )?,
        LetBinding::SysvarClockEpoch => {
            encode_typed(ValueType::U64, TypedValue::U64(Clock::get()?.epoch))?
        }
        LetBinding::SysvarClockLeaderScheduleEpoch => encode_typed(
            ValueType::U64,
            TypedValue::U64(Clock::get()?.leader_schedule_epoch),
        )?,
        LetBinding::SysvarClockUnixTimestamp => encode_typed(
            ValueType::I64,
            TypedValue::I64(Clock::get()?.unix_timestamp),
        )?,
        LetBinding::SysvarRentMinimumBalance { data_len } => {
            let rent = Rent::get()?;
            let min = rent.minimum_balance(*data_len as usize);
            encode_typed(ValueType::U64, TypedValue::U64(min))?
        }
        LetBinding::SplTokenAccountAmount { account_index } => {
            let acc = load_spl_token_account(remaining, *account_index)?;
            encode_typed(ValueType::U64, TypedValue::U64(acc.amount))?
        }
        LetBinding::SplTokenAccountDelegatedAmount { account_index } => {
            let acc = load_spl_token_account(remaining, *account_index)?;
            encode_typed(ValueType::U64, TypedValue::U64(acc.delegated_amount))?
        }
        LetBinding::SplTokenAccountState { account_index } => {
            let acc = load_spl_token_account(remaining, *account_index)?;
            encode_typed(ValueType::U8, TypedValue::U8(acc.state as u8))?
        }
        LetBinding::SplMintSupply { account_index } => {
            let mint = load_spl_token_mint(remaining, *account_index)?;
            encode_typed(ValueType::U64, TypedValue::U64(mint.supply))?
        }
        LetBinding::SplMintDecimals { account_index } => {
            let mint = load_spl_token_mint(remaining, *account_index)?;
            encode_typed(ValueType::U8, TypedValue::U8(mint.decimals))?
        }
        LetBinding::SplToken2022AccountAmount { account_index } => {
            let (amount, _, _) = ensure_token2022_account_base(remaining, cache, *account_index)?;
            encode_typed(ValueType::U64, TypedValue::U64(amount))?
        }
        LetBinding::SplToken2022AccountDelegatedAmount { account_index } => {
            let (_, delegated, _) =
                ensure_token2022_account_base(remaining, cache, *account_index)?;
            encode_typed(ValueType::U64, TypedValue::U64(delegated))?
        }
        LetBinding::SplToken2022AccountState { account_index } => {
            let (_, _, state) = ensure_token2022_account_base(remaining, cache, *account_index)?;
            encode_typed(ValueType::U8, TypedValue::U8(state))?
        }
        LetBinding::SplToken2022MintSupply { account_index } => {
            let (supply, _) = ensure_token2022_mint_base(remaining, cache, *account_index)?;
            encode_typed(ValueType::U64, TypedValue::U64(supply))?
        }
        LetBinding::SplToken2022MintDecimals { account_index } => {
            let (_, decimals) = ensure_token2022_mint_base(remaining, cache, *account_index)?;
            encode_typed(ValueType::U8, TypedValue::U8(decimals))?
        }
        LetBinding::SplToken2022AccountTransferFeeWithheld { account_index } => {
            let withheld =
                ensure_token2022_transfer_fee_withheld(remaining, cache, *account_index)?;
            encode_typed(ValueType::U64, TypedValue::U64(withheld))?
        }
        LetBinding::SplToken2022MintTransferFeeBasisPoints { account_index } => {
            let (bps, _, _) =
                ensure_token2022_transfer_fee_config(remaining, cache, *account_index)?;
            encode_typed(ValueType::U16, TypedValue::U16(bps))?
        }
        LetBinding::SplToken2022MintTransferFeeMaximum { account_index } => {
            let (_, max, _) =
                ensure_token2022_transfer_fee_config(remaining, cache, *account_index)?;
            encode_typed(ValueType::U64, TypedValue::U64(max))?
        }
        LetBinding::SplToken2022MintWithheldAmount { account_index } => {
            let (_, _, withheld) =
                ensure_token2022_transfer_fee_config(remaining, cache, *account_index)?;
            encode_typed(ValueType::U64, TypedValue::U64(withheld))?
        }
        LetBinding::SplToken2022MintDefaultAccountState { account_index } => {
            let state = ensure_token2022_default_account_state(remaining, cache, *account_index)?;
            encode_typed(ValueType::U8, TypedValue::U8(state))?
        }
        LetBinding::FrameAuthority => {
            encode_typed(
                ValueType::Pubkey,
                TypedValue::Pubkey(frame.authority()?.to_bytes()),
            )?
        }
        LetBinding::ForeignFrameValue {
            account_index,
            value_index,
        } => {
            let (ty, payload) =
                load_foreign_frame_value(remaining, *account_index, *value_index, frame_key)?;
            return Ok((ty, payload));
        }
        LetBinding::ForeignFrameGeneration { account_index } => {
            let gen = with_foreign_frame(remaining, *account_index, frame_key, |src| {
                src.generation()
            })?;
            encode_typed(ValueType::U64, TypedValue::U64(gen))?
        }
        LetBinding::ForeignFrameIndexCount { account_index } => {
            let count = with_foreign_frame(remaining, *account_index, frame_key, |src| {
                src.index_count()
            })?;
            encode_typed(ValueType::U16, TypedValue::U16(count))?
        }
        LetBinding::ForeignFrameAuthority { account_index } => {
            let auth = with_foreign_frame(remaining, *account_index, frame_key, |src| {
                src.authority()
            })?;
            encode_typed(ValueType::Pubkey, TypedValue::Pubkey(auth.to_bytes()))?
        }
    };
    Ok((binding.value_type(), bytes))
}

fn with_foreign_frame<'info, R>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
    frame_key: Pubkey,
    f: impl FnOnce(super::frame_access::FrameRef<'_>) -> Result<R>,
) -> Result<R> {
    let acc = get_remaining(remaining, account_index)?;
    require!(*acc.key != frame_key, ErrorCode::ForeignFrameIsSelf);
    let fa = FrameAccount::try_from(acc)?;
    fa.with_read(f)
}

fn load_foreign_frame_value<'info>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
    value_index: u8,
    frame_key: Pubkey,
) -> Result<(ValueType, ValueBytes)> {
    with_foreign_frame(remaining, account_index, frame_key, |src| {
        let ty = src.read_value_type(value_index)?;
        let bytes = src.read_bytes(value_index, ty)?;
        Ok((ty, bytes))
    })
}

fn require_owner_bytes(acc: &AccountInfo<'_>, expected: &[u8; 32]) -> Result<()> {
    require!(
        acc.owner.to_bytes() == *expected,
        ErrorCode::AccountOwnerMismatch
    );
    Ok(())
}

fn load_account_data_slice<'info>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
    offset: u32,
    ty: ValueType,
    expected_program_owner: u8,
) -> Result<ValueBytes> {
    let acc = get_remaining(remaining, account_index)?;
    let owner_ref = get_remaining(remaining, expected_program_owner)?;
    require!(
        *acc.owner == *owner_ref.key,
        ErrorCode::AccountOwnerMismatch
    );
    let data = acc.try_borrow_data()?;
    let off = offset as usize;
    let end = off
        .checked_add(ty.size())
        .ok_or(ErrorCode::AccountDataTooShort)?;
    require!(data.len() >= end, ErrorCode::AccountDataTooShort);
    copy_from(ty, &data[off..end])
}

fn load_account_lamports<'info>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
) -> Result<ValueBytes> {
    let acc = get_remaining(remaining, account_index)?;
    let lamports = acc.lamports();
    encode_typed(ValueType::U64, TypedValue::U64(lamports))
}

fn load_account_key<'info>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
) -> Result<ValueBytes> {
    let acc = get_remaining(remaining, account_index)?;
    encode_typed(ValueType::Pubkey, TypedValue::Pubkey(acc.key.to_bytes()))
}

fn load_account_data_len<'info>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
    frame_key: Pubkey,
    frame_data_len: u32,
) -> Result<ValueBytes> {
    let acc = get_remaining(remaining, account_index)?;
    let len = if acc.key == &frame_key {
        // Caller may already hold a data borrow on `frame`; use cached layout length.
        frame_data_len
    } else {
        u32::try_from(acc.data_len()).map_err(|_| ErrorCode::IntegerOverflow)?
    };
    encode_typed(ValueType::U32, TypedValue::U32(len))
}

fn load_spl_token_account<'info>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
) -> Result<SplAccount> {
    let acc = get_remaining(remaining, account_index)?;
    require_owner_bytes(acc, &spl_token::ID.to_bytes())?;
    let data = acc.try_borrow_data()?;
    require!(
        data.len() == SPL_TOKEN_ACCOUNT_LEN,
        ErrorCode::AccountDataLenMismatch
    );
    SplAccount::unpack(&data).map_err(|_| ErrorCode::SplTokenUnpackFailed.into())
}

fn load_spl_token_mint<'info>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
) -> Result<SplMint> {
    let acc = get_remaining(remaining, account_index)?;
    require_owner_bytes(acc, &spl_token::ID.to_bytes())?;
    let data = acc.try_borrow_data()?;
    require!(
        data.len() == SPL_TOKEN_MINT_LEN,
        ErrorCode::AccountDataLenMismatch
    );
    SplMint::unpack(&data).map_err(|_| ErrorCode::SplTokenUnpackFailed.into())
}

fn load_spl_token_2022_mint_base<'info>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
) -> Result<Spl2022Mint> {
    let acc = get_remaining(remaining, account_index)?;
    require_owner_bytes(acc, &spl_token_2022::ID.to_bytes())?;
    let data = acc.try_borrow_data()?;
    require!(
        data.len() >= Spl2022Mint::LEN,
        ErrorCode::AccountDataLenMismatch
    );
    let parsed = StateWithExtensions::<Spl2022Mint>::unpack(&data)
        .map_err(|_| ErrorCode::SplToken2022UnpackFailed)?;
    Ok(parsed.base)
}

fn encode_coption_pubkey(opt: COption<Pubkey>) -> Result<ValueBytes> {
    match opt {
        COption::Some(pk) => encode_typed(ValueType::Pubkey, TypedValue::Pubkey(pk.to_bytes())),
        COption::None => Err(ErrorCode::SplMintOptionEmpty.into()),
    }
}

fn encode_coption_u64(opt: COption<u64>) -> Result<ValueBytes> {
    match opt {
        COption::Some(v) => encode_typed(ValueType::U64, TypedValue::U64(v)),
        COption::None => Err(ErrorCode::SplMintOptionEmpty.into()),
    }
}

fn encode_option_pubkey(opt: Option<Pubkey>) -> Result<ValueBytes> {
    match opt {
        Some(pk) => encode_typed(ValueType::Pubkey, TypedValue::Pubkey(pk.to_bytes())),
        None => Err(ErrorCode::SplMintOptionEmpty.into()),
    }
}

fn load_account_program_owner<'info>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
) -> Result<ValueBytes> {
    let acc = get_remaining(remaining, account_index)?;
    encode_typed(ValueType::Pubkey, TypedValue::Pubkey(acc.owner.to_bytes()))
}

fn load_spl_token_2022_account<'info>(
    remaining: &'info [AccountInfo<'info>],
    account_index: u8,
) -> Result<Spl2022Account> {
    let acc = get_remaining(remaining, account_index)?;
    require_owner_bytes(acc, &spl_token_2022::ID.to_bytes())?;
    let data = acc.try_borrow_data()?;
    require!(
        data.len() >= Spl2022Account::LEN,
        ErrorCode::AccountDataLenMismatch
    );
    StateWithExtensions::<Spl2022Account>::unpack(&data)
        .map_err(|_| ErrorCode::SplToken2022UnpackFailed.into())
        .map(|p| p.base)
}

const ATA_PROGRAM_ID: Pubkey = pubkey!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");

fn spl_token_owner_is_derived(
    acc: &AccountInfo<'_>,
    owner: &spl_token::solana_program::pubkey::Pubkey,
    mint: &spl_token::solana_program::pubkey::Pubkey,
    token_program: &Pubkey,
) -> bool {
    let (ata, _) = Pubkey::find_program_address(
        &[owner.as_ref(), token_program.as_ref(), mint.as_ref()],
        &ATA_PROGRAM_ID,
    );
    *acc.key == ata
}
