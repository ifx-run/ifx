//! Multi-binding `ifx_let` batch with deduped remaining accounts.

use std::collections::HashMap;

use ifx_core::wire::{LetBinding, ValueType};
use solana_sdk::instruction::{AccountMeta, Instruction};
use solana_sdk::pubkey::Pubkey;

use crate::error::ScratchError;
use crate::ix::let_args_from_bindings;
use crate::scratch::FrameScratch;
use crate::typed::ScratchValue;

pub struct LetBuilderFinish<'a> {
    pub args: ifx_core::wire::LetArgs,
    pub bindings: Vec<ScratchValue>,
    pub remaining: Vec<AccountMeta>,
    pub scratch: &'a FrameScratch,
}

pub struct LetBuilder<'a> {
    scratch: &'a mut FrameScratch,
    accounts: Vec<AccountMeta>,
    index_by_key: HashMap<Pubkey, usize>,
    bindings: Vec<ScratchValue>,
}

impl<'a> LetBuilder<'a> {
    pub(crate) fn new(scratch: &'a mut FrameScratch) -> Self {
        Self {
            scratch,
            accounts: Vec::new(),
            index_by_key: HashMap::new(),
            bindings: Vec::new(),
        }
    }

    fn account_index(&mut self, account: Pubkey) -> u8 {
        if let Some(&idx) = self.index_by_key.get(&account) {
            return idx as u8;
        }
        let idx = self.accounts.len();
        self.index_by_key.insert(account, idx);
        self.accounts.push(AccountMeta {
            pubkey: account,
            is_signer: false,
            is_writable: false,
        });
        idx as u8
    }

    fn push(&mut self, sv: ScratchValue) -> ScratchValue {
        self.bindings.push(sv.clone());
        sv
    }

    fn plan_at(&mut self, binding: LetBinding, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        let i = self.account_index(account);
        let sv = self
            .scratch
            .plan_at_remaining_index(binding, i)?;
        Ok(self.push(sv))
    }

    pub fn let_eval(&mut self, expr: impl crate::typed::IntoExpr) -> Result<ScratchValue, ScratchError> {
        let sv = self.scratch.let_eval(expr)?;
        Ok(self.push(sv))
    }

    pub fn let_const_u64(&mut self, n: u64) -> Result<ScratchValue, ScratchError> {
        let sv = self.scratch.let_const_u64(n)?;
        Ok(self.push(sv))
    }

    pub fn let_const_bool(&mut self, v: bool) -> Result<ScratchValue, ScratchError> {
        let sv = self.scratch.let_const_bool(v)?;
        Ok(self.push(sv))
    }

    pub fn lamports(&mut self, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        self.plan_at(LetBinding::AccountLamports { account_index: 0 }, account)
    }

    pub fn data_len(&mut self, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        self.plan_at(LetBinding::AccountDataLen { account_index: 0 }, account)
    }

    pub fn let_account_key(&mut self, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        self.plan_at(LetBinding::AccountKey { account_index: 0 }, account)
    }

    pub fn spl_token_amount(&mut self, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        self.plan_at(LetBinding::SplTokenAccountAmount { account_index: 0 }, account)
    }

    pub fn spl_token2022_amount(&mut self, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        self.plan_at(LetBinding::SplToken2022AccountAmount { account_index: 0 }, account)
    }

    pub fn spl_token2022_transfer_fee_withheld(
        &mut self,
        account: Pubkey,
    ) -> Result<ScratchValue, ScratchError> {
        self.plan_at(
            LetBinding::SplToken2022AccountTransferFeeWithheld { account_index: 0 },
            account,
        )
    }

    pub fn spl_token2022_mint_decimals(&mut self, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        self.plan_at(LetBinding::SplToken2022MintDecimals { account_index: 0 }, account)
    }

    pub fn spl_mint_decimals(&mut self, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        self.plan_at(LetBinding::SplMintDecimals { account_index: 0 }, account)
    }

    pub fn clock_slot(&mut self) -> Result<ScratchValue, ScratchError> {
        let sv = self.scratch.clock_slot()?;
        Ok(self.push(sv))
    }

    pub fn rent_minimum_balance(&mut self, data_len: u32) -> Result<ScratchValue, ScratchError> {
        let sv = self.scratch.rent_minimum_balance(data_len)?;
        Ok(self.push(sv))
    }

    pub fn frame_authority(&mut self) -> Result<ScratchValue, ScratchError> {
        let sv = self.scratch.let_frame_authority()?;
        Ok(self.push(sv))
    }

    /// Copy `source` from another Ifx Frame (planned by another `FrameScratch`).
    /// The foreign Frame pubkey, binding slot, and type all come from `source`.
    pub fn foreign_frame_value(
        &mut self,
        source: &ScratchValue,
    ) -> Result<ScratchValue, ScratchError> {
        if source.frame == self.scratch.frame {
            return Err(ScratchError::BindingType(
                "foreign_frame_value cannot target the same Frame (on-chain ForeignFrameIsSelf)"
                    .into(),
            ));
        }
        let idx = self.account_index(source.frame);
        let sv = self.scratch.plan_typed(
            LetBinding::ForeignFrameValue {
                account_index: idx,
                value_index: source.index,
            },
            &[],
            source.ty,
        )?;
        Ok(self.push(sv))
    }

    /// Low-level escape hatch: copy raw `value_index` with known type `ty` from an external
    /// Ifx Frame whose planner is not in this process. Prefer [`Self::foreign_frame_value`].
    pub fn foreign_frame_value_at(
        &mut self,
        account: Pubkey,
        value_index: u8,
        ty: ValueType,
    ) -> Result<ScratchValue, ScratchError> {
        if account == self.scratch.frame {
            return Err(ScratchError::BindingType(
                "foreign_frame_value_at cannot target the same Frame (on-chain ForeignFrameIsSelf)"
                    .into(),
            ));
        }
        let idx = self.account_index(account);
        let sv = self.scratch.plan_typed(
            LetBinding::ForeignFrameValue {
                account_index: idx,
                value_index,
            },
            &[],
            ty,
        )?;
        Ok(self.push(sv))
    }

    pub fn foreign_frame_generation(&mut self, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        self.plan_at(
            LetBinding::ForeignFrameGeneration { account_index: 0 },
            account,
        )
    }

    pub fn foreign_frame_index_count(&mut self, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        self.plan_at(
            LetBinding::ForeignFrameIndexCount { account_index: 0 },
            account,
        )
    }

    pub fn foreign_frame_authority(&mut self, account: Pubkey) -> Result<ScratchValue, ScratchError> {
        self.plan_at(
            LetBinding::ForeignFrameAuthority { account_index: 0 },
            account,
        )
    }

    pub fn let_account_data_slice(
        &mut self,
        account: Pubkey,
        expected_owner: Pubkey,
        ty: ValueType,
        offset: u32,
    ) -> Result<ScratchValue, ScratchError> {
        let data_idx = self.account_index(account);
        let owner_idx = self.account_index(expected_owner);
        let sv = self.scratch.plan(
            LetBinding::AccountDataSlice {
                ty,
                account_index: data_idx,
                offset,
                expected_program_owner: owner_idx,
            },
            &[],
        )?;
        Ok(self.push(sv))
    }

    pub fn finish(&self) -> LetBuilderFinish<'_> {
        LetBuilderFinish {
            args: let_args_from_bindings(
                &self.bindings.iter().map(|v| v.binding.clone()).collect::<Vec<_>>(),
            ),
            bindings: self.bindings.clone(),
            remaining: self.accounts.clone(),
            scratch: self.scratch,
        }
    }

    pub fn build_ix(&mut self) -> Result<Instruction, ScratchError> {
        let fin = self.finish();
        self.scratch.ix_let_batch(&fin.bindings, &fin.remaining)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::IFX_LOCALNET_PROGRAM_ID;

    #[test]
    fn foreign_frame_value_handle_and_at() {
        let frame_a = Pubkey::new_unique();
        let frame_b = Pubkey::new_unique();
        let authority = Pubkey::new_unique();
        let mut s_a = FrameScratch::new(frame_a, Some(512), Some(IFX_LOCALNET_PROGRAM_ID), authority);
        let mut s_b = FrameScratch::new(frame_b, Some(512), Some(IFX_LOCALNET_PROGRAM_ID), authority);

        let val_a = s_a.let_const_u64(42).unwrap();
        assert_eq!(val_a.frame, frame_a);

        // Self-frame rejection.
        let self_b = s_b.let_const_u64(7).unwrap();
        assert!(s_b.let_foreign_frame_value(&self_b).is_err());
        assert!(s_b
            .let_foreign_frame_value_at(frame_b, 0, ValueType::U64)
            .is_err());

        // Cross-frame handle and explicit _at escape hatch.
        let mut lb = s_b.let_builder();
        let v1 = lb.foreign_frame_value(&val_a).unwrap();
        let v2 = lb
            .foreign_frame_value_at(frame_a, 0, ValueType::U64)
            .unwrap();
        assert_eq!(v1.ty, ValueType::U64);
        assert_eq!(v2.ty, ValueType::U64);
        let fin = lb.finish();
        assert_eq!(fin.remaining.len(), 1);
        assert_eq!(fin.remaining[0].pubkey, frame_a);
    }
}
