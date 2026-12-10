import {
  AccountMeta,
  Connection,
  PublicKey,
  TransactionInstruction,
  type Commitment,
} from "@solana/web3.js";

import {
  DEFAULT_IFX_PROGRAM_ID,
  DEFAULT_TAPE_LEN,
  indexCapForTapeLen,
} from "./constants";
import { publicFrameAuthority } from "./frame-authority";
import { planRecordOffsets, recordByteLength } from "./tape-layout";
import { decodeFrameAccount, type DecodedFrame, framePda } from "./layout";
import {
  accountDataSliceBinding,
  binding,
  inferBindingTy,
  remapBindingAccountIndex,
} from "./binding";
import { expr } from "./expr";
import type { Cpi, Expr, IfElseArgs, LetArgs, LetBinding, ValueType } from "./types";
import {
  scratchValue,
  tyForIfxTy,
  type Cond,
  type IfxTy,
  type ScratchValue,
  type TypedExpr,
} from "./typed";
import type { CpiWireBuildResult } from "./cpi";
import { Ty } from "./ty";
import {
  buildIxAssert,
  buildIxAssertMulti,
  buildIxLet,
  buildIxResetFrame,
  createIxCloseFrame,
  createIxCreateFrame,
  createIxIfElse,
  createIxCpi,
  createIxLetPatchedCpi,
  mergeIxOpts,
  type CreateIxCreateFrameParams,
  type IxOpts,
} from "./ix";
import {
  LetAccountInput,
  toLetAccountMeta,
} from "./let-account";
import { LetIxBuilder } from "./let-builder";

function scratchTy<T extends IfxTy>(source: ScratchValue<T>): T {
  if (source.__ifxTy === undefined) {
    throw new Error(
      "foreignFrameValue requires a typed ScratchValue (plan the source with let* first)"
    );
  }
  return source.__ifxTy;
}

/** Zero literal used only to reserve a tape slot of `ty`. Not submitted as `ifx_let`. */
function zeroExpr(ty: IfxTy): Expr {
  switch (ty) {
    case "bool":
      return expr.bool(false);
    case "u8":
      return expr.u8(0);
    case "u16":
      return expr.u16(0);
    case "u32":
      return expr.u32(0);
    case "u64":
      return expr.u64(0);
    case "u128":
      return expr.u128(0);
    case "i8":
      return expr.i8(0);
    case "i16":
      return expr.i16(0);
    case "i32":
      return expr.i32(0);
    case "i64":
      return expr.i64(0);
    case "i128":
      return expr.i128(0);
    case "f32":
      return expr.f32(0);
    case "f64":
      return expr.f64(0);
    case "pubkey":
      return expr.pubkey(PublicKey.default);
  }
}

export type { CreateIxCreateFrameParams } from "./ix";

/** Params for {@link FrameScratch.planPublicFrame} — `authority` is set to {@link publicFrameAuthority}. */
export type PlanPublicFrameParams = Omit<
  CreateIxCreateFrameParams,
  "authority"
>;

/** Params for {@link FrameScratch.forPublicFrame} — planner on an already provisioned public Frame. */
export type ForPublicFrameParams = {
  framePubkey: PublicKey;
  programId?: PublicKey;
  tapeLen?: number;
};

/** Options for {@link FrameScratch.fetchDecodedFrame}. */
export type FrameScratchReadOpts = {
  commitment?: Commitment;
};

export type {
  Cond,
  ExprInput,
  IfxTy,
  ScratchValue,
  TypedExpr,
} from "./typed";

/** Result of {@link FrameScratch.planNewFrame}. */
export type PlanNewFrameResult = {
  scratch: FrameScratch;
  ixCreate: TransactionInstruction;
  /** Frame PDA (same as `scratch.frame`). */
  frame: PublicKey;
  frameBump: number;
};

/**
 * Off-chain mirror of Frame scratch tape: `cursor` + binding indices for `ifx_let`.
 * Plan values with `let*`; build frame instructions via `ix*` (reset / let / assert / patched_cpi / if_else).
 */
export class FrameScratch {
  cursor: number;
  nextIndex: number;
  readonly tapeLen?: number;
  readonly indexCap?: number;
  /** Frame PDA (may be derived before the account exists on-chain). */
  readonly frame: PublicKey;
  /** Ifx program id for all {@link FrameScratch} `ix*` builders (override per call via `IxOpts`). */
  readonly programId: PublicKey;
  /** Frame `authority` from create; required for `ixReset` / `ixLet`. */
  readonly authority: PublicKey;
  private readonly indexTypes = new Map<number, IfxTy>();

  constructor(
    frame: PublicKey,
    tapeLen?: number,
    cursor = 0,
    nextIndex = 0,
    programId: PublicKey = DEFAULT_IFX_PROGRAM_ID,
    authority: PublicKey = PublicKey.unique()
  ) {
    this.frame = frame;
    this.programId = programId;
    this.authority = authority;
    this.tapeLen = tapeLen;
    this.indexCap =
      tapeLen === undefined ? undefined : indexCapForTapeLen(tapeLen);
    this.cursor = cursor;
    this.nextIndex = nextIndex;
  }

  /** Sync planner from a fetched frame account (`frame` must match the fetch address). Tests / local debug only. */
  static fromFrame(
    account: DecodedFrame,
    frame: PublicKey,
    programId: PublicKey = DEFAULT_IFX_PROGRAM_ID
  ): FrameScratch {
    return new FrameScratch(
      frame,
      account.tape.length,
      account.cursor,
      account.indexCount,
      programId,
      account.authority
    );
  }

  /**
   * Plan a new frame PDA + scratch planner, and the `ifx_create_frame` instruction.
   * `scratch.frame` matches the account `ixCreate` will allocate.
   */
  static planNewFrame(params: CreateIxCreateFrameParams): PlanNewFrameResult {
    const programId = params.programId ?? DEFAULT_IFX_PROGRAM_ID;
    const [frame, frameBump] = framePda(params.payer, params.frameId, programId);
    return {
      scratch: new FrameScratch(
        frame,
        params.tapeLen,
        0,
        0,
        programId,
        params.authority
      ),
      ixCreate: createIxCreateFrame({ ...params, programId }),
      frame,
      frameBump,
    };
  }

  /**
   * Like {@link planNewFrame}, but sets `authority` to the Frame PDA itself
   * ({@link publicFrameAuthority}) — shared / config-pinned Frames with no close Signer.
   * Reset and let remain open to anyone (scratch semantics).
   */
  static planPublicFrame(params: PlanPublicFrameParams): PlanNewFrameResult {
    const programId = params.programId ?? DEFAULT_IFX_PROGRAM_ID;
    return FrameScratch.planNewFrame({
      ...params,
      programId,
      authority: publicFrameAuthority(
        params.payer,
        params.frameId,
        programId
      ),
    });
  }

  /**
   * Planner for an **existing** public Frame (`authority === frame` PDA).
   * Use {@link planPublicFrame} once to create the account; then this for every business tx.
   */
  static forPublicFrame(params: ForPublicFrameParams): FrameScratch {
    const programId = params.programId ?? DEFAULT_IFX_PROGRAM_ID;
    const tapeLen = params.tapeLen ?? DEFAULT_TAPE_LEN;
    return new FrameScratch(
      params.framePubkey,
      tapeLen,
      0,
      0,
      programId,
      params.framePubkey
    );
  }

  /** `ifx_create_frame` when you already have a {@link FrameScratch} planner. */
  static ixCreateFrame(
    params: CreateIxCreateFrameParams
  ): TransactionInstruction {
    return createIxCreateFrame(params);
  }

  /**
   * `ifx_close_frame` for this planner's frame PDA.
   * Rent goes to `opts.destination`, or `authority` when omitted.
   */
  ixCloseFrame(
    authority: PublicKey,
    opts?: IxOpts & { destination?: PublicKey }
  ): TransactionInstruction {
    const destination = opts?.destination ?? authority;
    return createIxCloseFrame(
      this.frame,
      authority,
      destination,
      this.mergeIxOpts(opts)
    );
  }

  private mergeIxOpts(opts?: IxOpts): IxOpts {
    return mergeIxOpts({ programId: this.programId }, opts);
  }

  syncCursor(onChainCursor: number): void {
    this.cursor = onChainCursor;
  }

  syncIndexCount(onChainIndexCount: number): void {
    this.nextIndex = onChainIndexCount;
  }

  /** Fetch and decode this frame account from RPC. Tests / local debug only — not production. */
  async fetchDecodedFrame(
    connection: Connection,
    opts?: FrameScratchReadOpts
  ): Promise<DecodedFrame> {
    const info = await connection.getAccountInfo(
      this.frame,
      opts?.commitment
    );
    if (!info) {
      throw new Error(`frame account missing: ${this.frame.toBase58()}`);
    }
    return decodeFrameAccount(Buffer.from(info.data));
  }

  /** Align local planner with on-chain session from RPC. Tests / local debug only — not production. */
  async refreshFromChain(
    connection: Connection,
    opts?: FrameScratchReadOpts
  ): Promise<DecodedFrame> {
    const decoded = await this.fetchDecodedFrame(connection, opts);
    this.syncCursor(decoded.cursor);
    this.syncIndexCount(decoded.indexCount);
    return decoded;
  }

  /** Next binding index if `ty` were appended now. */
  peekIndex(): number {
    return this.nextIndex;
  }

  /** Start a multi-binding `ifx_let` planner (remaining dedup). */
  letBuilder(): LetIxBuilder {
    return new LetIxBuilder(this);
  }

  letEval<T extends IfxTy>(e: TypedExpr<T>): ScratchValue<T> {
    return this.plan(binding.eval(e));
  }

  letConstU64(n: number | bigint): ScratchValue<"u64"> {
    return this.letEval(expr.u64(n));
  }

  letConstBool(v: boolean): ScratchValue<"bool"> {
    return this.letEval(expr.bool(v));
  }

  letLamports(account: LetAccountInput): ScratchValue<"u64"> {
    const meta = toLetAccountMeta(account);
    return this.plan(binding.accountLamports(0), [meta]);
  }

  /** `remaining[i].data.byteLength` on-chain (`AccountInfo::data_len`). */
  letDataLen(account: LetAccountInput): ScratchValue<"u32"> {
    const meta = toLetAccountMeta(account);
    return this.plan(binding.accountDataLen(0), [meta]);
  }

  /** `remaining[i].key` (account address; ALT-friendly). Pass {@link PublicKey} only — readonly, non-signer. */
  letAccountKey(account: LetAccountInput): ScratchValue<"pubkey"> {
    const meta = toLetAccountMeta(account);
    return this.plan(binding.accountKey(0), [meta]);
  }

  /** Wire literal pubkey on `ifx_let` args (no ALT — prefer {@link letAccountKey}). */
  letConstPubkey(pk: PublicKey | Buffer): ScratchValue<"pubkey"> {
    const bytes = Buffer.isBuffer(pk) ? pk : pk.toBuffer();
    return this.plan(binding.constPubkey(bytes));
  }

  /** `Frame.generation` (increments on reset; no remaining account). */
  letFrameGeneration(): ScratchValue<"u64"> {
    return this.plan(binding.frameGeneration());
  }

  /** `Frame.index_count` (bindings since last reset; no remaining account). */
  letFrameIndexCount(): ScratchValue<"u16"> {
    return this.plan(binding.frameIndexCount());
  }

  /** `Frame.authority` (no remaining account). */
  letFrameAuthority(): ScratchValue<"pubkey"> {
    return this.plan(binding.frameAuthority());
  }

  /**
   * Copy `source` from another Ifx Frame (planned by another `FrameScratch`).
   * The foreign Frame pubkey, binding slot, and type `T` all come from `source`.
   * Rejects self-frame handles at plan time.
   */
  letForeignFrameValue<T extends IfxTy>(
    source: ScratchValue<T>
  ): ScratchValue<T> {
    if (!source.frame) {
      throw new Error(
        "letForeignFrameValue requires a ScratchValue planned by another FrameScratch (missing source.frame); for external frames use letForeignFrameValueAt(frame, index, ty)"
      );
    }
    if (source.frame.equals(this.frame)) {
      throw new Error(
        "letForeignFrameValue cannot target the same Frame (on-chain ForeignFrameIsSelf)"
      );
    }
    return this.plan(
      binding.foreignFrameValue(0, source.ref.index),
      [toLetAccountMeta(source.frame)],
      scratchTy(source)
    );
  }

  /**
   * Low-level escape hatch: copy raw `valueIndex` with known type `ty` from an external
   * Ifx Frame whose planner is not in this process. Prefer {@link letForeignFrameValue}.
   */
  letForeignFrameValueAt<T extends IfxTy>(
    account: LetAccountInput,
    valueIndex: number,
    ty: T
  ): ScratchValue<T> {
    const meta = toLetAccountMeta(account);
    if (meta.pubkey.equals(this.frame)) {
      throw new Error(
        "letForeignFrameValueAt cannot target the same Frame (on-chain ForeignFrameIsSelf)"
      );
    }
    return this.plan(
      binding.foreignFrameValue(0, valueIndex),
      [meta],
      ty
    );
  }

  /** Foreign Frame `generation`. */
  letForeignFrameGeneration(account: LetAccountInput): ScratchValue<"u64"> {
    return this.plan(binding.foreignFrameGeneration(0), [
      toLetAccountMeta(account),
    ]);
  }

  /** Foreign Frame `index_count`. */
  letForeignFrameIndexCount(account: LetAccountInput): ScratchValue<"u16"> {
    return this.plan(binding.foreignFrameIndexCount(0), [
      toLetAccountMeta(account),
    ]);
  }

  /** Foreign Frame `authority`. */
  letForeignFrameAuthority(account: LetAccountInput): ScratchValue<"pubkey"> {
    return this.plan(binding.foreignFrameAuthority(0), [
      toLetAccountMeta(account),
    ]);
  }

  /** `remaining[i].is_signer` (runtime account meta). */
  letAccountIsSigner(account: LetAccountInput): ScratchValue<"bool"> {
    return this.plan(binding.accountIsSigner(0), [toLetAccountMeta(account)]);
  }

  /** `remaining[i].is_writable` (runtime account meta). */
  letAccountIsWritable(account: LetAccountInput): ScratchValue<"bool"> {
    return this.plan(binding.accountIsWritable(0), [toLetAccountMeta(account)]);
  }

  /** Stake `meta.authorized.staker` (`StakeStateV2`, stake program owner). */
  letStakeAuthorizedStaker(account: LetAccountInput): ScratchValue<"pubkey"> {
    return this.plan(binding.stakeAuthorizedStaker(0), [toLetAccountMeta(account)]);
  }

  /** Stake `meta.authorized.withdrawer`. */
  letStakeAuthorizedWithdrawer(account: LetAccountInput): ScratchValue<"pubkey"> {
    return this.plan(binding.stakeAuthorizedWithdrawer(0), [
      toLetAccountMeta(account),
    ]);
  }

  /** Stake `meta.lockup.unix_timestamp`. */
  letStakeLockupUnixTimestamp(account: LetAccountInput): ScratchValue<"i64"> {
    return this.plan(binding.stakeLockupUnixTimestamp(0), [
      toLetAccountMeta(account),
    ]);
  }

  /** Stake `meta.lockup.epoch`. */
  letStakeLockupEpoch(account: LetAccountInput): ScratchValue<"u64"> {
    return this.plan(binding.stakeLockupEpoch(0), [toLetAccountMeta(account)]);
  }

  /** Stake `delegation.stake` (`Stake` state only). */
  letStakeDelegationStake(account: LetAccountInput): ScratchValue<"u64"> {
    return this.plan(binding.stakeDelegationStake(0), [toLetAccountMeta(account)]);
  }

  letAccountDataSlice<T extends IfxTy>(
    account: LetAccountInput,
    expectedOwner: LetAccountInput,
    ty: T,
    dataOffset: number
  ): ScratchValue<T> {
    const dataMeta = toLetAccountMeta(account);
    const ownerMeta = toLetAccountMeta(expectedOwner);
    return this.plan(
      accountDataSliceBinding(ty, 0, dataOffset, 1),
      [dataMeta, ownerMeta]
    );
  }

  /** `Clock::get()?.slot` (syscall; no remaining account). */
  clockSlot(): ScratchValue<"u64"> {
    return this.plan(binding.sysvarClockSlot());
  }

  clockEpochStartTimestamp(): ScratchValue<"i64"> {
    return this.plan(binding.sysvarClockEpochStartTimestamp());
  }

  clockEpoch(): ScratchValue<"u64"> {
    return this.plan(binding.sysvarClockEpoch());
  }

  clockLeaderScheduleEpoch(): ScratchValue<"u64"> {
    return this.plan(binding.sysvarClockLeaderScheduleEpoch());
  }

  clockUnixTimestamp(): ScratchValue<"i64"> {
    return this.plan(binding.sysvarClockUnixTimestamp());
  }

  /** `Rent::get()?.minimum_balance(dataLen)` — e.g. `165` for a classic SPL token account. */
  rentMinimumBalance(dataLen: number): ScratchValue<"u64"> {
    return this.plan(binding.sysvarRentMinimumBalance(dataLen));
  }

  /** Token-2022 token account (`spl_token_2022` owner). */
  letSplToken2022Amount(account: LetAccountInput): ScratchValue<"u64"> {
    return this.plan(binding.splToken2022AccountAmount(0), [
      toLetAccountMeta(account),
    ]);
  }

  letSplToken2022DelegatedAmount(account: LetAccountInput): ScratchValue<"u64"> {
    return this.plan(binding.splToken2022AccountDelegatedAmount(0), [
      toLetAccountMeta(account),
    ]);
  }

  letSplToken2022AccountState(account: LetAccountInput): ScratchValue<"u8"> {
    return this.plan(binding.splToken2022AccountState(0), [
      toLetAccountMeta(account),
    ]);
  }

  letSplToken2022TransferFeeWithheld(
    account: LetAccountInput
  ): ScratchValue<"u64"> {
    return this.plan(binding.splToken2022AccountTransferFeeWithheld(0), [
      toLetAccountMeta(account),
    ]);
  }

  /** Token-2022 mint (`spl_token_2022` owner). */
  letSplToken2022MintSupply(mint: LetAccountInput): ScratchValue<"u64"> {
    return this.plan(binding.splToken2022MintSupply(0), [
      toLetAccountMeta(mint),
    ]);
  }

  letSplToken2022MintDecimals(mint: LetAccountInput): ScratchValue<"u8"> {
    return this.plan(binding.splToken2022MintDecimals(0), [
      toLetAccountMeta(mint),
    ]);
  }

  letSplToken2022MintTransferFeeBasisPoints(
    mint: LetAccountInput
  ): ScratchValue<"u16"> {
    return this.plan(binding.splToken2022MintTransferFeeBasisPoints(0), [
      toLetAccountMeta(mint),
    ]);
  }

  letSplToken2022MintTransferFeeMaximum(
    mint: LetAccountInput
  ): ScratchValue<"u64"> {
    return this.plan(binding.splToken2022MintTransferFeeMaximum(0), [
      toLetAccountMeta(mint),
    ]);
  }

  letSplToken2022MintWithheldAmount(mint: LetAccountInput): ScratchValue<"u64"> {
    return this.plan(binding.splToken2022MintWithheldAmount(0), [
      toLetAccountMeta(mint),
    ]);
  }

  letSplToken2022MintDefaultAccountState(
    mint: LetAccountInput
  ): ScratchValue<"u8"> {
    return this.plan(binding.splToken2022MintDefaultAccountState(0), [
      toLetAccountMeta(mint),
    ]);
  }

  /**
   * `ifx_reset_frame` — clears on-chain scratch and the local planner.
   * Call once per business tx, then plan `let*` / CPI (same tx). Reuse the returned ix in `tx.add` / `sendAndConfirm`.
   */
  ixReset(opts?: IxOpts): TransactionInstruction {
    this.cursor = 0;
    this.nextIndex = 0;
    this.indexTypes.clear();
    return buildIxResetFrame(
      this.frame,
      this.authority,
      this.mergeIxOpts(opts)
    );
  }

  /** One `ifx_let` from a single {@link ScratchValue} or a {@link LetIxBuilder} batch. */
  ixLet(
    target: ScratchValue<IfxTy> | LetIxBuilder,
    opts?: IxOpts
  ): TransactionInstruction {
    const ixOpts = this.mergeIxOpts(opts);
    if (target instanceof LetIxBuilder) {
      const { args, remaining } = target.finish();
      return buildIxLet(
        this.frame,
        this.authority,
        args,
        remaining,
        ixOpts
      );
    }
    return buildIxLet(
      this.frame,
      this.authority,
      FrameScratch.toLetArgs([target]),
      [...(target.letRemaining ?? [])],
      ixOpts
    );
  }

  ixAssert(cond: Cond, opts?: IxOpts): TransactionInstruction {
    return buildIxAssert(this.frame, cond, this.mergeIxOpts(opts));
  }

  /**
   * Multiple guards in one ix (`ifx_assert_multi`); short-circuits on first failure.
   * Prefer **3–10** conditions per ix ({@link RECOMMENDED_ASSERT_MULTI_MAX}); wire max
   * {@link MAX_ASSERT_MULTI_CONDS}.
   */
  ixAssertMulti(conds: readonly Cond[], opts?: IxOpts): TransactionInstruction {
    return buildIxAssertMulti(this.frame, conds, this.mergeIxOpts(opts));
  }

  /** Patched CPI (`ifx_patched_cpi`). */
  ixCpi(built: CpiWireBuildResult, opts?: IxOpts): TransactionInstruction {
    return createIxCpi(this.frame, built, this.mergeIxOpts(opts));
  }

  /**
   * `ifx_let_patched_cpi`: one CPI, then append each return-data slice as a let.
   * `lets.length` is the number of tape indices reserved (static).
   * Static CPI: `{ cpi: staticCpi(ix).staticStep, remaining }`.
   */
  ixLetPatchedCpi(
    built: { cpi: Cpi; remaining: AccountMeta[] },
    lets: readonly { ty: IfxTy; offset: number }[],
    opts?: IxOpts
  ): { ix: TransactionInstruction; values: ScratchValue<IfxTy>[] } {
    const ix = createIxLetPatchedCpi(
      this.frame,
      this.authority,
      built,
      lets.map((item) => ({ ty: Ty[item.ty](), offset: item.offset })),
      this.mergeIxOpts(opts)
    );
    const values = lets.map((item) => this.plan(binding.eval(zeroExpr(item.ty))));
    return { ix, values };
  }

  /** Conditional CPI arms (`ifx_if_else`). */
  ixIfElse(
    args: IfElseArgs,
    remainingAccounts?: AccountMeta[] | PublicKey[],
    opts?: IxOpts
  ): TransactionInstruction {
    return createIxIfElse(
      this.frame,
      args,
      remainingAccounts,
      this.mergeIxOpts(opts)
    );
  }

  /** @internal */
  plan<T extends IfxTy = IfxTy>(
    letBinding: LetBinding,
    letRemaining?: readonly AccountMeta[],
    explicitTy?: T
  ): ScratchValue<T> {
    const ty = (
      explicitTy !== undefined
        ? explicitTy
        : inferBindingTy(letBinding, this.indexTypes)
    ) as T;
    const valueType = tyForIfxTy(ty);
    const bindingIndex = this.nextIndex;
    if (this.indexCap !== undefined && bindingIndex >= this.indexCap) {
      throw new Error(
        `scratch binding index cap reached (binding #${bindingIndex} >= ${this.indexCap}); ` +
          `${this.nextIndex} bindings planned — increase tapeLen (indexCap scales with tape) or reset`
      );
    }
    const recordLen = recordByteLength(valueType);
    const { endCursor } = planRecordOffsets(this.cursor, valueType);
    if (this.tapeLen !== undefined && endCursor > this.tapeLen) {
      throw new Error(
        `scratch would exceed tape (cursor ${this.cursor} + ${recordLen} B → ${endCursor} > tapeLen ${this.tapeLen}, binding #${bindingIndex}); ` +
          `${this.nextIndex} bindings planned — ixReset() or create a larger Frame`
      );
    }
    this.cursor = endCursor;
    this.nextIndex += 1;
    this.indexTypes.set(bindingIndex, ty);
    return scratchValue<T>(
      letBinding,
      { index: bindingIndex },
      letRemaining,
      ty,
      this.frame
    );
  }

  /** @internal Used by {@link LetIxBuilder} and SPL helpers. */
  planAtRemainingIndex<T extends IfxTy = IfxTy>(
    letBinding: LetBinding,
    remainingAccountIndex: number,
    explicitTy?: T
  ): ScratchValue<T> {
    return this.plan(
      remapBindingAccountIndex(letBinding, remainingAccountIndex),
      undefined,
      explicitTy
    );
  }

  static toLetArgs(scratchValues: ScratchValue<IfxTy>[]): LetArgs {
    return { bindings: scratchValues.map((p) => p.binding) };
  }
}

// Re-export SPL helpers (use with letBuilder account indices).

import {
  bindSplMintDecimals as letSplMintDecimalsImpl,
  bindSplMintSupply as letSplMintSupplyImpl,
  bindSplTokenAccountState as letSplTokenAccountStateImpl,
  bindSplTokenAmount as letSplTokenAmountImpl,
  bindSplTokenDelegatedAmount as letSplTokenDelegatedAmountImpl,
} from "./spl/bind";

export function letSplTokenAmount(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u64"> {
  return letSplTokenAmountImpl(scratch, remainingAccountIndex);
}

export function letSplTokenDelegatedAmount(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u64"> {
  return letSplTokenDelegatedAmountImpl(scratch, remainingAccountIndex);
}

export function letSplTokenAccountState(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u8"> {
  return letSplTokenAccountStateImpl(scratch, remainingAccountIndex);
}

export function letSplMintSupply(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u64"> {
  return letSplMintSupplyImpl(scratch, remainingAccountIndex);
}

export function letSplMintDecimals(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u8"> {
  return letSplMintDecimalsImpl(scratch, remainingAccountIndex);
}

import {
  bindSplToken2022AccountAmount,
  bindSplToken2022AccountDelegatedAmount,
  bindSplToken2022AccountState,
  bindSplToken2022AccountTransferFeeWithheld,
  bindSplToken2022MintDecimals,
  bindSplToken2022MintDefaultAccountState,
  bindSplToken2022MintSupply,
  bindSplToken2022MintTransferFeeBasisPoints,
  bindSplToken2022MintTransferFeeMaximum,
  bindSplToken2022MintWithheldAmount,
} from "./spl/token2022-bind";

import {
  bindClockEpoch,
  bindClockEpochStartTimestamp,
  bindClockLeaderScheduleEpoch,
  bindClockSlot,
  bindClockUnixTimestamp,
  bindRentMinimumBalance,
} from "./sysvar/bind";

/** Sysvar reads — `remaining` index not used (syscall). */
export function letClockSlot(scratch: FrameScratch): ScratchValue<"u64"> {
  return bindClockSlot(scratch);
}

export function letClockEpochStartTimestamp(
  scratch: FrameScratch
): ScratchValue<"i64"> {
  return bindClockEpochStartTimestamp(scratch);
}

export function letClockEpoch(scratch: FrameScratch): ScratchValue<"u64"> {
  return bindClockEpoch(scratch);
}

export function letClockLeaderScheduleEpoch(
  scratch: FrameScratch
): ScratchValue<"u64"> {
  return bindClockLeaderScheduleEpoch(scratch);
}

export function letClockUnixTimestamp(scratch: FrameScratch): ScratchValue<"i64"> {
  return bindClockUnixTimestamp(scratch);
}

export function letRentMinimumBalance(
  scratch: FrameScratch,
  dataLen: number
): ScratchValue<"u64"> {
  return bindRentMinimumBalance(scratch, dataLen);
}

/** Token-2022 loads by `remaining_accounts` index (multi-binding batches). */
export function letSplToken2022Amount(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u64"> {
  return bindSplToken2022AccountAmount(scratch, remainingAccountIndex);
}

export function letSplToken2022DelegatedAmount(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u64"> {
  return bindSplToken2022AccountDelegatedAmount(scratch, remainingAccountIndex);
}

export function letSplToken2022AccountState(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u8"> {
  return bindSplToken2022AccountState(scratch, remainingAccountIndex);
}

export function letSplToken2022TransferFeeWithheld(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u64"> {
  return bindSplToken2022AccountTransferFeeWithheld(
    scratch,
    remainingAccountIndex
  );
}

export function letSplToken2022MintSupply(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u64"> {
  return bindSplToken2022MintSupply(scratch, remainingAccountIndex);
}

export function letSplToken2022MintDecimals(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u8"> {
  return bindSplToken2022MintDecimals(scratch, remainingAccountIndex);
}

export function letSplToken2022MintTransferFeeBasisPoints(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u16"> {
  return bindSplToken2022MintTransferFeeBasisPoints(
    scratch,
    remainingAccountIndex
  );
}

export function letSplToken2022MintTransferFeeMaximum(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u64"> {
  return bindSplToken2022MintTransferFeeMaximum(
    scratch,
    remainingAccountIndex
  );
}

export function letSplToken2022MintWithheldAmount(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u64"> {
  return bindSplToken2022MintWithheldAmount(scratch, remainingAccountIndex);
}

export function letSplToken2022MintDefaultAccountState(
  scratch: FrameScratch,
  remainingAccountIndex: number
): ScratchValue<"u8"> {
  return bindSplToken2022MintDefaultAccountState(scratch, remainingAccountIndex);
}
