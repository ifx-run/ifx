English | [中文](./CHANGELOG.zh-CN.md)

# Changelog

Go SDK (`github.com/ifx-run/ifx/go-sdk`) changes. Aligned with `@ifx-run/sdk` and `ifx-sdk` on the same git tag.

## [Unreleased]

## [0.2.0] - 2026-12-07

### Changed

- **`ifx_close_frame`** adds a writable `destination` account. `BuildCloseFrame(frame, authority, destination, opts)` requires it. `FrameScratch.IxCloseFrame(authority, destination...)` reclaims rent to `authority` when `destination` is omitted or the zero pubkey. Requires program redeploy (**`ifx` / `ifx-core` 0.2.0**). Discriminator **1** is unchanged.

## [0.1.4] - 2026-11-27

### Added

- **`ifx_let_patched_cpi`** (discriminator **8**): one CPI, then append fixed-width slices of that call's return data. Top-level only. Requires program redeploy (**`ifx` / `ifx-core` 0.1.4**).
- **`expr` builders** accept a planned binding (`ScratchValue`). Callers pass the value; `.Index` is not required. `Ref(0)` still accepts a raw index.

## [0.1.3] - 2026-07-18

### Changed

- **`BpsMulFloor` / `BpsMulCeil`:** `bps` may be `U8`/`U16`/`U32`/`U64` (on-chain promote). Example uses `expr.U16` for fee bps.
- **`MulDivFloor` / `MulDivCeil`:** divisor `c` may be narrower unsigned than `a`/`b` (`U64`|`U128`). Requires program redeploy (**`ifx` / `ifx-core` 0.1.2**).

## [0.1.2] - 2026-07-03

### Added

- **`StructuredCpiPatch` tag 33:** SPL Token / p-token `UnwrapLamports` — `StructuredCpiPatch.TokenUnwrapLamportsAll()` / `.TokenUnwrapLamportsAmount()`; infer from legacy token program ix templates (disc `45`). **Wire-breaking** — requires Ifx program redeploy aligned with this SDK.

## [0.1.1] - 2026-06-14

### Added

- **`scratch.ForPublicFrame`:** planner for an existing public Frame (`authority == frame` PDA).
- **`codec.DecodeIfxInstruction` / `IfxIxHint`:** 1-byte Ifx ix discriminator decode.
- **`errors.ParseIfxLogs` / `FirstIfxErrorInLogs`:** simulation log parsing for Ifx errors.

### Changed

- **Tape / binding planner errors:** clearer messages in `FrameScratch.plan`.

## [0.1.0] - 2026-06-13

First mainnet-default release; wire-aligned with `@ifx-run/sdk@0.1.0` and `ifx-sdk@0.1.0`.
