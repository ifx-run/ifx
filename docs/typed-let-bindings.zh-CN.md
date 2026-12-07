[English](./typed-let-bindings.md) | 中文

# Typed `ifx_let` bindings

[`LetBinding`](../programs/ifx/src/state/types.rs) 的 **wire enum**（tag `0`–`67`）。每个变体追加一条 frame 记录 **`[ty:1][payload:ty.size()]`**；类型由变体决定（slice / `Eval` 显式指定）。

SDK：[`@ifx-run/sdk`](../sdk/README.zh-CN.md) / [`ifx-sdk`](../rust-sdk/README.zh-CN.md) / [`go-sdk`](../go-sdk/README.zh-CN.md) — `FrameScratch` / `letBuilder`（Go/Rust 为 `LetBuilder`）。

---

## 通用 binding（tag 0–2）

| Tag | 变体 | Frame 类型 | Wire 字段 |
|-----|------|------------|-----------|
| `0` | `AccountDataSlice` | 调用方 `ty` | `ty`, `account_index`, `offset`, `expected_program_owner` |
| `1` | `AccountLamports` | **U64**（固定） | `account_index` |
| `24` | `AccountDataLen` | **U32**（固定） | `account_index` |
| `2` | `Eval` | 由 `expr` 推断 | `expr: Expr` |

### `AccountDataSlice`

带 owner 检查的原始读取：`remaining[account_index].owner` 须等于 `remaining[expected_program_owner].key()`。不解包 layout — 调用方提供 `ty` 与字节 `offset`。优先使用 typed sysvar / SPL opcode。

### `AccountLamports`

固定从 `remaining[account_index].lamports` 读取 **8 字节 LE u64**。

### `AccountDataLen`

固定从 `remaining[account_index].data_len()` 读取 **4 字节 LE u32**（账户 data 字段字节长度，含 SPL/Frame 等任意 owner）。与 `AccountDataSlice` 互补：无需指定 offset/owner 即可拿到长度（例如与 `SysvarRentMinimumBalance` 的静态 `data_len` 对照、或分支判断 extension 布局）。

### `Eval`

对已有 frame 槽求值 `expr`；存储类型由推断得出（链上 `infer_expr_ty`，SDK `inferIfxTyFromExpr`）。

**说明：** CPI 的 `set_return_data` 无法在另一条 top-level `ifx_let` 里读取。要捕获这次调用的返回值，用 `ifx_let_patched_cpi`（同一条指令里 CPI，再按 `{ ty, offset }` 定宽切片 append）。账户上已经写好的量（如 token `amount`）仍用对应的 typed let。同一 batch 里引用已有槽用 `Eval`。

---

## Sysvar — tag 3–8

链上通过 **`Clock::get()`** / **`Rent::get()`** syscall — **无需 `remaining` 账户**。

### Clock（tag 3–7）

| Tag | 变体 | 字段 | Frame 类型 |
|-----|------|------|------------|
| `3` | `SysvarClockSlot` | `slot` | U64 |
| `4` | `SysvarClockEpochStartTimestamp` | `epoch_start_timestamp` | I64 |
| `5` | `SysvarClockEpoch` | `epoch` | U64 |
| `6` | `SysvarClockLeaderScheduleEpoch` | `leader_schedule_epoch` | U64 |
| `7` | `SysvarClockUnixTimestamp` | `unix_timestamp` | I64 |

### Rent（tag 8）

| Tag | 变体 | 字段 / 方法 | Frame 类型 | Wire 字段 |
|-----|------|-------------|------------|-----------|
| `8` | `SysvarRentMinimumBalance` | `minimum_balance(data_len)` | U64 | `data_len: u32` |

已废弃的 Rent 字段（`lamports_per_byte_year`、`exemption_threshold`、`burn_percent`）未纳入 — 租金豁免阈值请用 `minimum_balance(data_len)`。

SDK：`clockUnixTimestamp()`、`rentMinimumBalance(165)` 等（见 `sdk/src/sysvar/`）。

---

## SPL Token（`spl_token::ID`）— tag 9–13

链上：`owner == spl_token::ID`，固定账户长度，官方 unpack。

| Tag | 变体 | 字段 | Frame 类型 |
|-----|------|------|------------|
| `9` | `SplTokenAccountAmount` | `amount` | U64 |
| `10` | `SplTokenAccountDelegatedAmount` | `delegated_amount` | U64 |
| `11` | `SplTokenAccountState` | `state` | U8 |
| `12` | `SplMintSupply` | `supply` | U64 |
| `13` | `SplMintDecimals` | `decimals` | U8 |

SDK：`splTokenAmount`、`splMintDecimals` 等（见 `sdk/src/spl/`）。

---

## SPL Token-2022（`spl_token_2022::ID`）— tag 14–23

与 SPL Token 分 opcode — owner 与 unpack（`StateWithExtensions`）不同。同一 `ifx_let` batch 内按 `account_index` 缓存已解析的 base/extension **字段值**（cache miss 时短 borrow；不拷贝整段 account data 到堆）。

### 基础 layout（tag 14–18）

| Tag | 变体 | 字段 | Frame 类型 |
|-----|------|------|------------|
| `14` | `SplToken2022AccountAmount` | `amount` | U64 |
| `15` | `SplToken2022AccountDelegatedAmount` | `delegated_amount` | U64 |
| `16` | `SplToken2022AccountState` | `state` | U8 |
| `17` | `SplToken2022MintSupply` | `supply` | U64 |
| `18` | `SplToken2022MintDecimals` | `decimals` | U8 |

### 扩展（tag 19–23）

| Tag | 变体 | 字段 | Frame 类型 |
|-----|------|------|------------|
| `19` | `SplToken2022AccountTransferFeeWithheld` | `withheld_amount` | U64 |
| `20` | `SplToken2022MintTransferFeeBasisPoints` | 当前 `transfer_fee_basis_points` | U16 |
| `21` | `SplToken2022MintTransferFeeMaximum` | 当前 `maximum_fee` | U64 |
| `22` | `SplToken2022MintWithheldAmount` | mint 上 `withheld_amount` | U64 |
| `23` | `SplToken2022MintDefaultAccountState` | `state` | U8 |

缺少 extension → `Token2022ExtensionNotPresent`。

---

## Pubkey — tag 25–26

Frame 类型 **`Pubkey`**（`ValueType` tag `13`，32 字节原始公钥）。比较仅支持 `Eq` / `Ne`。

| Tag | 变体 | 来源 | Frame 类型 | Wire 字段 |
|-----|------|------|------------|-----------|
| `25` | `AccountKey` | `remaining[account_index].key` | **Pubkey** | `account_index` |
| `26` | `ConstPubkey` | ix-data 字面量 | **Pubkey** | `bytes: [u8; 32]` |

优先 **`AccountKey`**（ALT 友好、不占 32 B ix data）。需要时可使用 **`ConstPubkey`**（自负 wire 成本）。

SDK：`scratch.letAccountKey(account)` — `PublicKey` 或 `AccountMeta`（只读 pubkey；忽略 signer/writable）。另有 `scratch.letConstPubkey(pk)`、`expr.pubkey(pk)`。

Structured CPI（`InitializeMint`）：mint authority 经 `PubkeyValue::FromFrame` / `Literal`；freeze 经 `FreezeAuthPatch`（`None` / `SomeValue` / `SomeLiteral`）。见 [structured-cpi-patches.md](./structured-cpi-patches.zh-CN.md)。

---

## Frame 元数据 — tag 27–28

| Tag | 变体 | 来源 | Frame 类型 | Wire 字段 |
|-----|------|------|------------|-----------|
| `27` | `FrameGeneration` | `Frame.generation` | **U64** | _(无)_ |
| `28` | `FrameIndexCount` | `Frame.index_count` | **U16** | _(无)_ |

create 时 `generation = 0`；每次 `ifx_reset_frame` 执行 `wrapping_add(1)`。无需 `remaining` 账户。

SDK：`scratch.letFrameGeneration()`、`scratch.letFrameIndexCount()`（`letBuilder.frameGeneration()` / `frameIndexCount()`）。

---

## 账户元数据 — tag 29–30

| Tag | 变体 | 字段 | Frame 类型 | Wire 字段 |
|-----|------|------|------------|-----------|
| `29` | `AccountIsSigner` | `is_signer` | **Bool** | `account_index` |
| `30` | `AccountIsWritable` | `is_writable` | **Bool** | `account_index` |

链上读 `remaining[account_index]` 的 **运行时** meta（非 account data）。

SDK：`letBuilder.accountIsSigner(account)`、`accountIsWritable(account)`。

---

## SPL Stake（`Stake11111111111111111111111111111111111111`）— tag 31–38

链上：`owner == stake program`，`data.len() == 200`，Borsh 解包 `StakeStateV2`（允许尾部 padding）。

| Tag | 变体 | 字段 | Frame 类型 | 状态要求 |
|-----|------|------|------------|----------|
| `31` | `StakeDelegationStake` | `delegation.stake` | U64 | `Stake` |
| `32` | `StakeDelegationActivationEpoch` | `delegation.activation_epoch` | U64 | `Stake` |
| `33` | `StakeDelegationDeactivationEpoch` | `delegation.deactivation_epoch` | U64 | `Stake` |
| `34` | `StakeLockupUnixTimestamp` | `meta.lockup.unix_timestamp` | I64 | `Initialized` / `Stake` |
| `35` | `StakeLockupEpoch` | `meta.lockup.epoch` | U64 | `Initialized` / `Stake` |
| `36` | `StakeAuthorizedStaker` | `meta.authorized.staker` | Pubkey | `Initialized` / `Stake` |
| `37` | `StakeAuthorizedWithdrawer` | `meta.authorized.withdrawer` | Pubkey | `Initialized` / `Stake` |
| `38` | `StakeDelegationVoter` | `delegation.voter_pubkey` | Pubkey | `Stake` |

delegation 字段在 `Initialized` 上返回 `StakeStateMismatch`（6033）。

SDK：`letBuilder.stakeAuthorizedStaker(stakeAcc)` 等；示例 [`sdk/examples/stake-conditional-withdraw.ts`](../sdk/examples/stake-conditional-withdraw.ts)；测试 `tests/stake_typed_lets.ts`。

---

## SPL Mint 扩展 — tag 39–44

经典 Token（tag 39–41）与 Token-2022 base mint（tag 42–44）：

| Tag | 变体 | 字段 | Frame 类型 |
|-----|------|------|------------|
| `39` | `SplMintIsInitialized` | `is_initialized` | Bool |
| `40` | `SplMintMintAuthority` | `mint_authority` (Some) | Pubkey |
| `41` | `SplMintFreezeAuthority` | `freeze_authority` (Some) | Pubkey |
| `42` | `SplToken2022MintIsInitialized` | base `is_initialized` | Bool |
| `43` | `SplToken2022MintMintAuthority` | base `mint_authority` (Some) | Pubkey |
| `44` | `SplToken2022MintFreezeAuthority` | base `freeze_authority` (Some) | Pubkey |

`COption::None` → `SplMintOptionEmpty`（6038）。无 freeze authority 的 mint 请读 COption tag 字节（[`sdk/src/spl/layout.ts`](../sdk/src/spl/layout.ts) `SPL_MINT_LAYOUT`）或只用 `is_initialized` + supply/decimals。

SDK：`letBuilder.splMintMintAuthority(mint)` 等；示例 [`mint-authority-guard.ts`](../sdk/examples/mint-authority-guard.ts)。

---

## Lighthouse 全绿 — tag 45–67（R5 / LB-5）

规格见 [lighthouse-full-coverage.zh-CN.md](./lighthouse-full-coverage.zh-CN.md)。摘要：

| Tag 段 | 域 | 变体 |
|--------|-----|------|
| 45–47 | AccountInfo | `AccountProgramOwner`, `AccountExecutable`, `AccountRentEpoch` |
| 48–53 | SPL Token 账户 | mint/owner/delegate/close/is_native/**OwnerIsDerived** |
| 54–59 | Token-2022 账户 | 与 48–53 对称 |
| 60–64 | Stake | `StakeAccountState`, lockup custodian, rent_exempt_reserve, credits_observed, flags |
| 65–67 | Upgradeable loader | ProgramData tag / upgrade_authority / programdata_address |

空 `COption` / 空 `Option` → `SplMintOptionEmpty`（6038）。Stake-only 字段在 `Initialized` → `StakeStateMismatch`（6033）。

SDK：`letBuilder.accountProgramOwner(acc)`、`splTokenAccountOwnerIsDerived(ata)`、`upgradeableProgramDataTag(programData)` 等；测试 [`tests/lighthouse_coverage_lets.ts`](../tests/lighthouse_coverage_lets.ts)。

---

## 当前 Frame 与外部 Frame — tag 68–72

| Tag | 变体 | 类型 | 账户 |
|-----|------|------|------|
| 68 | `FrameAuthority` | Pubkey | 无 |
| 69 | `ForeignFrameValue { account_index, value_index }` | 源 tape 类型（不在 wire 上） | remaining 中的 Frame，且不能是本指令的 `frame` |
| 70 | `ForeignFrameGeneration` | U64 | remaining Frame |
| 71 | `ForeignFrameIndexCount` | U16 | remaining Frame |
| 72 | `ForeignFrameAuthority` | Pubkey | remaining Frame |

`ForeignFrame*` 指向本指令的 `frame` 时失败，错误 `ForeignFrameIsSelf`（6045）。SDK 类型来自源 `ScratchValue`（`letForeignFrameValue`）或显式 `ValueType`（`plan_foreign_frame_value`）。

**下一 append-only tag：`73`。**

---

## 账户 data 长度 — tag 24

| Tag | 变体 | 字段 | Frame 类型 | Wire 字段 |
|-----|------|------|------------|-----------|
| `24` | `AccountDataLen` | `data_len()` | **U32** | `account_index` |

链上 `remaining[account_index].data_len()` — 账户 data 字节长度（任意 owner）。与 `AccountDataSlice` 互补：只需长度时无需指定 offset/owner（例如与 `SysvarRentMinimumBalance` 的静态 `data_len` 对照、或判断 Token-2022 extension 布局）。

---

## SDK 映射

优先用 **`LetIxBuilder`** —— 账户类 load 传 `AccountMeta` / pubkey；sysvar load 无需账户。

| `letBuilder` 方法 | `LetBinding` 变体 |
|-------------------|-------------------|
| `lamports(account)` | `AccountLamports` |
| `dataLen(account)` | `AccountDataLen` |
| `clockUnixTimestamp()` | `SysvarClockUnixTimestamp` |
| `clockSlot()` | `SysvarClockSlot` |
| `rentMinimumBalance(dataLen)` | `SysvarRentMinimumBalance` |
| `splTokenAmount(account)` | `SplTokenAccountAmount` |
| `splTokenAccountState(account)` | `SplTokenAccountState` |
| `splToken2022Amount(account)` | `SplToken2022AccountAmount` |
| `letEval(expr)` | `Eval { expr }` |
| `accountDataSlice(...)` | `AccountDataSlice` |
| `letAccountKey(account)` | `AccountKey` |
| `letConstPubkey(pk)` | `ConstPubkey` |
| `frameGeneration()` | `FrameGeneration` |
| `frameIndexCount()` | `FrameIndexCount` |
| `frameAuthority()` | `FrameAuthority` |
| `foreignFrameValue(frame, source)` | `ForeignFrameValue` |
| `foreignFrameGeneration(frame)` | `ForeignFrameGeneration` |
| `foreignFrameIndexCount(frame)` | `ForeignFrameIndexCount` |
| `foreignFrameAuthority(frame)` | `ForeignFrameAuthority` |
| `accountIsSigner(account)` | `AccountIsSigner` |
| `accountIsWritable(account)` | `AccountIsWritable` |
| `stakeAuthorizedStaker(stake)` | `StakeAuthorizedStaker` |
| `stakeLockupEpoch(stake)` | `StakeLockupEpoch` |
| `stakeDelegationStake(stake)` | `StakeDelegationStake` |

底层：`binding.*` + `scratch.plan` / `scratch.planAtRemainingIndex`（维护者 / 代码生成用）。

---

## 新增 opcode

Tag **只增不改**。下一个空闲 id：**73**。新变体须同步 program、SDK、IDL 与本文档。
