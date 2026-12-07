import type { Expr, LetBinding, ValueType } from "./types";
import type { IfxTy } from "./typed";
/** `LetBinding` builders for `ifx_let` (wire enum tags `0`–`72`). */
export declare const binding: {
    accountDataSlice(ty: ValueType, accountIndex: number, offset: number, expectedProgramOwner: number): LetBinding;
    accountLamports(accountIndex: number): LetBinding;
    accountDataLen(accountIndex: number): LetBinding;
    eval(expression: Expr): LetBinding;
    sysvarClockSlot(): LetBinding;
    sysvarClockEpochStartTimestamp(): LetBinding;
    sysvarClockEpoch(): LetBinding;
    sysvarClockLeaderScheduleEpoch(): LetBinding;
    sysvarClockUnixTimestamp(): LetBinding;
    sysvarRentMinimumBalance(dataLen: number): LetBinding;
    splTokenAccountAmount(accountIndex: number): LetBinding;
    splTokenAccountDelegatedAmount(accountIndex: number): LetBinding;
    splTokenAccountState(accountIndex: number): LetBinding;
    splMintSupply(accountIndex: number): LetBinding;
    splMintDecimals(accountIndex: number): LetBinding;
    splToken2022AccountAmount(accountIndex: number): LetBinding;
    splToken2022AccountDelegatedAmount(accountIndex: number): LetBinding;
    splToken2022AccountState(accountIndex: number): LetBinding;
    splToken2022MintSupply(accountIndex: number): LetBinding;
    splToken2022MintDecimals(accountIndex: number): LetBinding;
    splToken2022AccountTransferFeeWithheld(accountIndex: number): LetBinding;
    splToken2022MintTransferFeeBasisPoints(accountIndex: number): LetBinding;
    splToken2022MintTransferFeeMaximum(accountIndex: number): LetBinding;
    splToken2022MintWithheldAmount(accountIndex: number): LetBinding;
    splToken2022MintDefaultAccountState(accountIndex: number): LetBinding;
    accountKey(accountIndex: number): LetBinding;
    constPubkey(bytes: Buffer): LetBinding;
    frameGeneration(): LetBinding;
    frameIndexCount(): LetBinding;
    accountIsSigner(accountIndex: number): LetBinding;
    accountIsWritable(accountIndex: number): LetBinding;
    stakeDelegationStake(accountIndex: number): LetBinding;
    stakeDelegationActivationEpoch(accountIndex: number): LetBinding;
    stakeDelegationDeactivationEpoch(accountIndex: number): LetBinding;
    stakeLockupUnixTimestamp(accountIndex: number): LetBinding;
    stakeLockupEpoch(accountIndex: number): LetBinding;
    stakeAuthorizedStaker(accountIndex: number): LetBinding;
    stakeAuthorizedWithdrawer(accountIndex: number): LetBinding;
    stakeDelegationVoter(accountIndex: number): LetBinding;
    splMintIsInitialized(accountIndex: number): LetBinding;
    splMintMintAuthority(accountIndex: number): LetBinding;
    splMintFreezeAuthority(accountIndex: number): LetBinding;
    splToken2022MintIsInitialized(accountIndex: number): LetBinding;
    splToken2022MintMintAuthority(accountIndex: number): LetBinding;
    splToken2022MintFreezeAuthority(accountIndex: number): LetBinding;
    accountProgramOwner(accountIndex: number): LetBinding;
    accountExecutable(accountIndex: number): LetBinding;
    accountRentEpoch(accountIndex: number): LetBinding;
    splTokenAccountMint(accountIndex: number): LetBinding;
    splTokenAccountOwner(accountIndex: number): LetBinding;
    splTokenAccountDelegate(accountIndex: number): LetBinding;
    splTokenAccountCloseAuthority(accountIndex: number): LetBinding;
    splTokenAccountIsNative(accountIndex: number): LetBinding;
    splTokenAccountOwnerIsDerived(accountIndex: number): LetBinding;
    splToken2022AccountMint(accountIndex: number): LetBinding;
    splToken2022AccountOwner(accountIndex: number): LetBinding;
    splToken2022AccountDelegate(accountIndex: number): LetBinding;
    splToken2022AccountCloseAuthority(accountIndex: number): LetBinding;
    splToken2022AccountIsNative(accountIndex: number): LetBinding;
    splToken2022AccountOwnerIsDerived(accountIndex: number): LetBinding;
    stakeAccountState(accountIndex: number): LetBinding;
    stakeLockupCustodian(accountIndex: number): LetBinding;
    stakeRentExemptReserve(accountIndex: number): LetBinding;
    stakeCreditsObserved(accountIndex: number): LetBinding;
    stakeStakeFlags(accountIndex: number): LetBinding;
    upgradeableProgramDataTag(accountIndex: number): LetBinding;
    upgradeableProgramDataUpgradeAuthority(accountIndex: number): LetBinding;
    upgradeableProgramProgramDataAddress(accountIndex: number): LetBinding;
    /** Current `Frame.authority`. No remaining account. */
    frameAuthority(): LetBinding;
    /**
     * Copy binding `valueIndex` from another Ifx Frame in `remaining`.
     * Tape type is **not** on the wire — use {@link FrameScratch.letForeignFrameValue}.
     */
    foreignFrameValue(accountIndex: number, valueIndex: number): LetBinding;
    /** `remaining[accountIndex]` Frame `generation`. */
    foreignFrameGeneration(accountIndex: number): LetBinding;
    /** `remaining[accountIndex]` Frame `index_count`. */
    foreignFrameIndexCount(accountIndex: number): LetBinding;
    /** `remaining[accountIndex]` Frame `authority`. */
    foreignFrameAuthority(accountIndex: number): LetBinding;
};
/** Frame tape type implied by a `LetBinding` variant. */
export declare function inferBindingTy(b: LetBinding, indexTypes?: ReadonlyMap<number, IfxTy>): IfxTy;
/** Remap `account_index` (and preserve other indices) for account-scoped bindings. */
export declare function remapBindingAccountIndex(b: LetBinding, accountIndex: number): LetBinding;
export declare function accountDataSliceBinding<T extends IfxTy>(ty: T, accountIndex: number, offset: number, expectedProgramOwner: number): LetBinding;
