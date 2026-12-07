[English](./CHANGELOG.md) | 中文

# 更新日志

Go SDK（`github.com/ifx-run/ifx/go-sdk`）。与 `@ifx-run/sdk`、`ifx-sdk` 同 git tag 对齐。

## [Unreleased]

## [0.2.0] - 2026-12-07

### 变更

- **`ifx_close_frame`** 增加可写账户 `destination`。`BuildCloseFrame(frame, authority, destination, opts)` 必填。`FrameScratch.IxCloseFrame(authority, destination...)` 在省略或传入零公钥时把 rent 退给 `authority`。需 program redeploy（**`ifx` / `ifx-core` 0.2.0**）。discriminator **1** 不变。

## [0.1.4] - 2026-11-27

### 新增

- **`ifx_let_patched_cpi`**（discriminator **8**）：一次 CPI，然后把这次调用的 return data 按定宽切片 append。仅顶层。需 program redeploy（**`ifx` / `ifx-core` 0.1.4**）。
- **`expr` 构造函数**接受已规划的 binding（`ScratchValue`）。调用方直接传入该值，不必写 `.Index`。`Ref(0)` 仍接受原始下标。

## [0.1.3] - 2026-07-18

### 变更

- **`BpsMulFloor` / `BpsMulCeil`：** `bps` 可为 `U8`/`U16`/`U32`/`U64`（链上 promote）。示例费率用 `expr.U16`。
- **`MulDivFloor` / `MulDivCeil`：** 除数 `c` 可比 `a`/`b`（`U64`|`U128`）更窄。需 program redeploy（**`ifx` / `ifx-core` 0.1.2**）。

## [0.1.2] - 2026-07-03

### 新增

- **`StructuredCpiPatch` tag 33：** SPL Token / p-token `UnwrapLamports` — `StructuredCpiPatch.TokenUnwrapLamportsAll()` / `.TokenUnwrapLamportsAmount()`；可从 legacy token program 模板推断（disc `45`）。**Wire breaking** — 需与本 SDK 对齐的 Ifx program 重新部署。

## [0.1.1] - 2026-06-14

### 新增

- **`scratch.ForPublicFrame`：** 已有公共 Frame 的 planner（`authority == frame`）。
- **`codec.DecodeIfxInstruction` / `IfxIxHint`：** Ifx 指令 discriminator 解码。
- **`errors.ParseIfxLogs` / `FirstIfxErrorInLogs`：** simulation 日志 Ifx 错误解析。

### 变更

- **`FrameScratch.plan`：** tape / binding 规划期报错更清晰。

## [0.1.0] - 2026-06-13

首个默认主网版本；与 `@ifx-run/sdk@0.1.0`、`ifx-sdk@0.1.0` wire 对齐。
