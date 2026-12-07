English | [中文](./CHANGELOG.zh-CN.md)

# Changelog

All notable changes to `@ifx-run/sdk` are documented here. Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

**Status:** npm release **`0.2.0`** — default program id is **mainnet** (`ifxmwW…`). Aligned with `ifx-sdk` / `go-sdk` **0.2.0** and on-chain program / `ifx-core` **0.2.0**. Pre-`0.1.0` `*-devnet.*` npm releases are deprecated (wire-incompatible).

## [Unreleased]

## [0.2.0] - 2026-12-07

### Changed

- **`ifx_close_frame`** adds a writable `destination` account after `frame`. Rent lamports go to `destination`. `authority` must still match `Frame.authority`; the instruction stays top-level. `createIxCloseFrame(frame, authority, destination, opts?)` requires `destination`. `FrameScratch.ixCloseFrame(authority, opts?)` defaults `destination` to `authority`. Requires program redeploy (**`ifx` / `ifx-core` 0.2.0**). Discriminator **1** is unchanged.

## [0.1.4] - 2026-11-27

### Added

- **`ifx_let_patched_cpi`** (discriminator **8**): one CPI, then append fixed-width slices of that call's return data (`{ ty, offset: u16 }`, count 1–255). Top-level only; not valid inside `ifx_if_else`. Static, non-empty RawPatched, or Structured. Logs `cpi …` then `let $N: ty = return_data[+offset]; //= value`.
- Errors **6040–6044**.

### Changed

- Requires program redeploy (**`ifx` / `ifx-core` 0.1.4**). Discriminators 0–7 are unchanged.

## [0.1.3] - 2026-07-18

### Changed

- **`bpsMulFloor` / `bpsMulCeil`:** `bps` may be `u8`/`u16`/`u32`/`u64` (was `u64` only); result remains `u64`. Requires program redeploy (**`ifx` / `ifx-core` 0.1.2**).
- **`mulDivFloor` / `mulDivCeil`:** divisor `c` may be any unsigned type no wider than `a`/`b` (`u64`|`u128`); `a`/`b` unchanged. Requires program redeploy.
- **Examples:** personal AMM fee bps uses `expr.u16(...)`.

## [0.1.2] - 2026-07-03

### Added

- **`StructuredCpiPatch` tag 33:** SPL Token / p-token `UnwrapLamports` — `structuredCpiPatch.tokenUnwrapLamports.all()` / `.amount()`; infer from legacy token program ix templates (disc `45`). **Wire-breaking** — requires Ifx program redeploy aligned with this SDK.

## [0.1.1] - 2026-06-14

### Added

- **`LetAccountInput` duck typing:** `toLetAccountMeta` accepts any pubkey-like object (`toBase58` + `toBytes`/`toBuffer`) — fixes duplicate `@solana/web3.js` `instanceof PublicKey` failures ([#integrator feedback](../docs/sdk-integrator-feedback-plan.md)).
- **Binding type aliases:** `U64Binding`, `BoolBinding`, `PubkeyBinding`, etc.
- **`FrameScratch.forPublicFrame({ framePubkey, programId?, tapeLen? })`:** planner for an already provisioned public Frame (`authority === frame`).
- **`decodeIfxInstruction` / `ifxIxHint`:** 1-byte Ifx ix discriminator decode for tx inspection.
- **`parseIfxLogs` / `firstIfxErrorInLogs`:** extract Ifx error names and instruction failure indices from simulation logs.

### Changed

- **Tape / binding planner errors:** clearer messages (binding index, cursor delta, suggested reset / larger Frame).

**No on-chain / wire changes** — safe patch upgrade from `0.1.0`; program redeploy not required.

## [0.1.0] - 2026-06-13

### Added

- First **mainnet-default** npm release; aligned with **`ifx-sdk@0.1.0`** and **`go-sdk@v0.1.0`** (same wire revision).
- **`StructuredCpiPatch` tags 29–32 (SP-5):** Stake `Withdraw` / `Split` / `Deactivate` / `DelegateStake` — `structuredCpiPatch.stakeWithdraw` / `stakeSplit` / `stakeDeactivate` / `stakeDelegateStake`; infer from native stake ix templates.
- **Examples:** `stake-conditional-withdraw.ts` (`planStakeStructuredWithdrawTx`), `upgradeable-program-guard.ts`, `guardrail-two-account-lamports-diff.ts`.

### Changed

- **`DEFAULT_IFX_PROGRAM_ID`** = **`IFX_MAINNET_PROGRAM_ID`** (`ifxmwW…`).
- Deprecated npm `*-devnet.*` preview releases (`0.1.0-devnet.0` … `0.3.0-devnet.0`).

## [0.4.0-devnet.0] - 2026-06-08

### Breaking

- **`Cpi::Structured` wire layout (Borsh):** `[2][accounts_start][accounts_len][StructuredCpiPatch…]` — patch variant tag moved **after** account slice (was `[2][patch_tag][start][len][payload]`). Single-slot `Value` fields are **one byte** (binding index only; removed legacy `[0][index]` prefix). Requires program redeploy.
- **`encodeStructuredCpiPatchPayload` deprecated** — use **`encodeStructuredCpiPatch`** (includes top-level variant tag). Go: `EncodeStructuredCpiPatch` / updated `EncodeStructuredCpiStep`.

### Changed

- Documentation: Structured CPI Borsh wire layout aligned across implementation guides, glossary, and READMEs.

## [0.3.0-devnet.0] - 2026-06-08

### Breaking

- **`immortalCloseAuthority` / `isImmortalCloseAuthority` removed** — use **`publicFrameAuthority` / `isPublicFrameAuthority`** from `@ifx-run/sdk` (`frame-authority` module). Same semantics: Frame PDA as public Frame `authority`.
- **`IFX_ERROR.InvalidCloseAuthority` removed** — use **`InvalidAuthority`** (6003).
- **Frame `authority`:** `close_authority` → **`authority`** (same account offset). `planNewFrame({ authority })`; `ixReset` / `ixLet` include authority meta (signer when on-curve). New errors `ResetNotTopLevel`, `CloseNotTopLevel`, `CreateNotTopLevel`, `UnauthorizedFrameWrite`; `InvalidCloseAuthority` → `InvalidAuthority` (6003).
- **Frame account layout:** new **`generation: u64`** field (+8 B rent at create); **`payload_at`** vec offset shifts. Requires program redeploy; decode with pre-generation layout will fail.
- **IDL / wire naming:** on-chain `CpiPatch` → **`RawCpiPatch`**; `Cpi::GenericPatched` → **`Cpi::RawPatched`**; structured mint pubkey slots **`PubkeySlot` → `PubkeyValue`**. SDK: **`rawCpiPatch`**, deprecated aliases `cpi` / `cpiPatch` / `CpiGenericPatched` retained.
- **`IFX_ERROR`:** through **6035** (see `docs/errors.md`).

### Added

- **`Frame.generation`** on-chain (`0` at create; `wrapping_add(1)` on each `ifx_reset_frame`).
- **`LetBinding` tags 27–28:** `FrameGeneration` / `FrameIndexCount` — SDK `letFrameGeneration()`, `letFrameIndexCount()`, `letBuilder.frameGeneration()` / `frameIndexCount()`; Go `LetFrameGeneration()` / `LetFrameIndexCount()`.
- Integration tests: `tests/ifx_frame_generation.ts`, `go-sdk/integration/frame_generation_test.go`.
- **`frameAuthorityRequiresSigner` / `frameWriteAuthorityMeta`** — SDK helpers for reset/let authority accounts.
- **`letAccountKey` / `LetIxBuilder.letAccountKey`:** accept `PublicKey` or `AccountMeta` (`LetAccountInput`); only the pubkey is used for the `AccountKey` binding.
- **`structuredCpiPatch`:** full registry (wire tags **0–28**); infer patch tag from official ix when omitted.
- Go SDK parity: `patch.RawCpiPatch`, `patchedcpi.RawCpi`, `CpiWireRawPatched` wire tag `1`.
- Go SDK: `structuredcpi` builders + `WireBuildResult`; `IxCpi` / `BuildCpi` structured path; 29-tag wire tests + InitializeMint2 localnet e2e.
- Go SDK: dust integration fixture is pure Go (`integration/dust_fixture_test.go`, `spltoken/setup.go`); removed `go-sdk/scripts/dust-fixture.ts`.

### Changed

- Go SDK: `FrameScratch.Ix*` and `LetBuilder.BuildIx()` no longer take per-ix `*ix.Options` — set `ProgramID` on `FrameScratch` only (matches TS default; TS still supports optional `IxOpts` per call).

## [0.2.0-devnet.0] - 2026-06-08

### Breaking

- **Unified wire type `Cpi`:** one struct with optional `patches` (`PatchList` = `U16LenVec`; empty = static step, non-empty = patched). Removed the old static-only `Cpi` type and separate `PatchedCpi` type.
- **SDK renames:** `patchedCpi()` → **`rawCpi()`**; `scratch.ixPatchedCpi` / `createIxPatchedCpi` → **`ixCpi` / `createIxCpi`**; `arm.patchedCpi` → **`arm.cpi`**. Instruction name **`ifx_patched_cpi`** unchanged (still requires non-empty patches).
- **`IfElseArm` wire:** tag `0x00` skip · `0xff` revert · `1..254` = N × `Cpi` steps (mixed static + patched per arm). Replaces separate static/patched arm tag ranges.
- **`IFX_ERROR`:** `InvalidPatchedCpiPatches` (6029) when `ifx_patched_cpi` is invoked with empty `patches`.
- **Requires matching on-chain program** (devnet redeploy with this wire). Do not mix with `@ifx-run/sdk@0.1.0-devnet.0`.

### Added

- **`IFX_ERROR`** / `ifxErrorName()` — named Anchor error codes (`6000`–`6031`) aligned with `docs/errors.md`.
- **`EXPR_VARIANT`** — single source for flat `Expr` wire tags (`0`–`42`); parity test vs IDL.
- **`FrameScratch`:** sysvar helpers (`clockSlot`, `rentMinimumBalance`, …) and Token-2022 `letSplToken2022*` (mirror legacy SPL + `LetIxBuilder`).
- Module exports: `letClockSlot`, `letSplToken2022Amount`, … (by `remaining_accounts` index).

- **`FrameScratch.programId`:** set once via `planNewFrame({ programId })` or constructor; all `scratch.ix*` / `letBuilder().buildIx()` inherit it (`IxOpts` overrides per call).
- **`DEFAULT_IFX_PROGRAM_ID`:** npm default; equals `IFX_DEVNET_PROGRAM_ID` until mainnet. Localnet / Surfpool tests pass `IFX_LOCALNET_PROGRAM_ID` explicitly.
- **`FrameScratch.planNewFrame`:** returns `{ scratch, ixCreate, frame, frameBump }` — no need to call `framePda` again.

### Wire (first release)

- **Frame (index addressing):** `tape` + `Value.index` + `payload_at` — replaces an early **temporary in-repo prototype** that used `memory` and byte `Value.offset` (never published to npm).
- **`ifx_create_frame`:** arg `tape_len` (max **65_535** bytes); fixed `payload_at` at create (`index_cap = min(256, tape_len / 2)`).
- **`FrameScratch`:** `tapeLen`; first binding index is **0** (the temporary prototype used payload byte offset **1**).
- Errors: `MemoryOutOfBounds` → `TapeOutOfBounds`; `InvalidMemoryLen` → `InvalidTapeLen`; `InvalidValueOffset` → `InvalidValueIndex`; new `IndexCapReached`.
- SDK: `memory-layout.ts` → `tape-layout.ts`; `indexCapForTapeLen()` helper.

- Instruction builders: `createIxCreateFrame`, `createIxCloseFrame`, `createIxResetFrame`, `createIxLet`, `createIxAssert`, `createIxCpi`, `createIxIfElse`
- Hand-written Borsh codec (`codec.ts`) for `Expr`, `U8LenVec` / `U16LenVec`, and instruction payloads
- `FrameScratch` / `expr` / `bindings` aligned with on-chain cursor append rules; use `tx.add(scratch.ix*(…))` (no `addIx*` helpers)
- SPL Token legacy layout helpers (`bindSplTokenAmount`, etc.)
- Bundled IDL types (`src/idl/ifx.ts`) and JSON (`dist/idl/ifx.json` after build)
- **Sysvar `LetBinding` opcodes (tags 3–8):** `Clock::get()` / `Rent::get()` via `letBuilder.clockUnixTimestamp()`, `rentMinimumBalance(165)`, etc. (`sdk/src/sysvar/`). No `remaining` account. Deprecated Rent fields (`lamports_per_byte_year`, `exemption_threshold`, `burn_percent`) are intentionally omitted.
- **`LetIxBuilder` Token-2022 helpers:** `splToken2022Amount`, `splToken2022TransferFeeWithheld`, mint TransferFee / DefaultAccountState methods, etc. (`sdk/src/spl/token2022-bind.ts`). Pass accounts directly — same dedupe as legacy `splTokenAmount`.
- **`splTokenAccountState`:** `letBuilder.splTokenAccountState(account)` / `binding.splTokenAccountState` (SPL Token tag 11).
- **`let-binding-variants.ts`:** single source of wire tag order (`LET_BINDING_VARIANT`); must match Rust `LetBinding` enum and IDL.
- **`staticCpi(ix)`:** build `{ staticStep, remaining }` for `arm.cpi` when instruction `data` is fixed (no Frame patches). Use **`rawCpi()`** + **`rawCpiPatch`** when patching from tape bindings.
- **`Expr` flat enum** (one tag per operator): `expr.add`, `isZero`, `nonZero`, `asU64`, `asU128`, `saturatingSub`, `and`, `or`, `mulDivFloor`/`Ceil`, `clamp`, `select`, `divFloor`/`Ceil`, `bpsMulFloor`/`Ceil`, etc.
- **`IfElseArm`:** sequential **`Cpi`** steps (static and/or patched); SDK **`arm.cpi`** / **`arm.cpis`**.

### Not included

- **`ReturnDataSlice`** (`LetBinding` tag 2) and errors `ReturnDataMissing` / `ReturnDataProgramMismatch` / `ReturnDataTooShort`. CPI return data is not visible to a separate top-level `ifx_let`; use account reads (e.g. token balance) or same-batch `Eval` instead.
- **`SysvarRentLamportsPerByteYear`** and SDK `rentLamportsPerByteYear()`. Use `rentMinimumBalance(dataLen)` for rent-exempt thresholds.
- **`sdk/src/source.ts`** (incomplete aliases); use `binding` / `let-binding-variants` instead.

### Wire format

- **`LetBinding` tags:** generic **0–2**; sysvar **3–8** (Rent: `minimum_balance` only at tag 8); SPL **9–13**; Token-2022 **14–23**. Single wire enum; use `binding.*` helpers and typed SPL opcodes (e.g. `splTokenAccountAmount`), not `accountDataSlice@offset`.
- **`AccountDataSlice`** (owner check via **`expectedProgramOwner`**: `account.owner == remaining[expectedProgramOwner].key` before slicing).
- **`AccountLamports`:** always **u64**.
- **`ifx_patched_cpi`** (SDK `createIxCpi` / `scratch.ixCpi`; `patches` must be non-empty).
- Collections: **`U8LenVec`** / **`U16LenVec`**.
- `Value.index` wire: **u8** binding index; `MAX_FRAME_TAPE_LEN` = **65_535**; `index_cap = min(256, tape_len / 2)`.
- On-chain error codes **6010–6029** (contiguous block for binding / eval failures).

### Notes

- Default `DEFAULT_IFX_PROGRAM_ID` equals `IFX_DEVNET_PROGRAM_ID` (`ifxdR1RBRCsyXy7eRXGMxc2KEYWhoHSYvpP18yJ5vTc`). Localnet: `IFX_LOCALNET_PROGRAM_ID`.
- Instruction data for types containing `Expr` must use this SDK — not Anchor’s recursive instruction coder.
- After publish + devnet redeploy: `npm deprecate @ifx-run/sdk@0.1.0-devnet.0 "Incompatible with current devnet program (Cpi/IfElseArm wire). Use @ifx-run/sdk@devnet."`

## [0.1.0-devnet.0] - 2026-06-04

### Changed

- **npm package name:** `@ifx-run/sdk` (org `@ifx` was unavailable on npm).
- **`DEFAULT_IFX_PROGRAM_ID`:** npm default is now `IFX_DEVNET_PROGRAM_ID` (`ifxdR1RBRCsyXy7eRXGMxc2KEYWhoHSYvpP18yJ5vTc`). Priority when choosing default: mainnet → testnet → devnet → localnet. Localnet repo tests must pass `IFX_LOCALNET_PROGRAM_ID` explicitly.
