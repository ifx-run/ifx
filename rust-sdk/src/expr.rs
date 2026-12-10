//! Wire [`Expr`] builders (1:1 with on-chain / `@ifx-run/sdk` `expr`).

use ifx_core::wire::{Expr, Value};

use crate::typed::{IntoExpr, ScratchValue};

pub fn r(s: &ScratchValue) -> Expr {
    Expr::Value(Value { index: s.index })
}

pub fn bool(v: bool) -> Expr {
    Expr::ConstBool(v)
}

pub fn u8(v: u8) -> Expr {
    Expr::ConstU8(v)
}

pub fn u16(v: u16) -> Expr {
    Expr::ConstU16(v)
}

pub fn u32(v: u32) -> Expr {
    Expr::ConstU32(v)
}

pub fn u64(v: u64) -> Expr {
    Expr::ConstU64(v)
}

pub fn u128(v: u128) -> Expr {
    Expr::ConstU128(v)
}

pub fn i8(v: i8) -> Expr {
    Expr::ConstI8(v)
}

pub fn i16(v: i16) -> Expr {
    Expr::ConstI16(v)
}

pub fn i32(v: i32) -> Expr {
    Expr::ConstI32(v)
}

pub fn i64(v: i64) -> Expr {
    Expr::ConstI64(v)
}

pub fn i128(v: i128) -> Expr {
    Expr::ConstI128(v)
}

pub fn f32(v: f32) -> Expr {
    Expr::ConstF32(v)
}

pub fn f64(v: f64) -> Expr {
    Expr::ConstF64(v)
}

pub fn pubkey(bytes: [u8; 32]) -> Expr {
    Expr::ConstPubkey(bytes)
}

macro_rules! unary {
    ($fn:ident, $variant:ident) => {
        pub fn $fn(operand: impl IntoExpr) -> Expr {
            Expr::$variant {
                operand: Box::new(operand.into_expr()),
            }
        }
    };
}

unary!(not, Not);
unary!(neg, Neg);
unary!(is_zero, IsZero);
unary!(non_zero, NonZero);
unary!(as_u8, AsU8);
unary!(as_u16, AsU16);
unary!(as_u32, AsU32);
unary!(as_u64, AsU64);
unary!(as_u128, AsU128);
unary!(as_i8, AsI8);
unary!(as_i16, AsI16);
unary!(as_i32, AsI32);
unary!(as_i64, AsI64);
unary!(as_i128, AsI128);

macro_rules! binary {
    ($fn:ident, $variant:ident) => {
        pub fn $fn(lhs: impl IntoExpr, rhs: impl IntoExpr) -> Expr {
            Expr::$variant {
                lhs: Box::new(lhs.into_expr()),
                rhs: Box::new(rhs.into_expr()),
            }
        }
    };
}

binary!(add, Add);
binary!(sub, Sub);
binary!(mul, Mul);
binary!(div, Div);
binary!(div_floor, DivFloor);
binary!(div_ceil, DivCeil);
binary!(min, Min);
binary!(max, Max);
binary!(eq, Eq);
binary!(ne, Ne);
binary!(gt, Gt);
binary!(ge, Ge);
binary!(lt, Lt);
binary!(le, Le);
binary!(saturating_sub, SaturatingSub);
binary!(and, And);
binary!(or, Or);

/// `⌊amount × bps / 10_000⌋` — `amount` is `U64`; `bps` may be `U8`/`U16`/`U32`/`U64`.
pub fn bps_mul_floor(amount: impl IntoExpr, bps: impl IntoExpr) -> Expr {
    Expr::BpsMulFloor {
        amount: Box::new(amount.into_expr()),
        bps: Box::new(bps.into_expr()),
    }
}

/// Like [`bps_mul_floor`] with ceiling division.
pub fn bps_mul_ceil(amount: impl IntoExpr, bps: impl IntoExpr) -> Expr {
    Expr::BpsMulCeil {
        amount: Box::new(amount.into_expr()),
        bps: Box::new(bps.into_expr()),
    }
}

macro_rules! ternary {
    ($fn:ident, $variant:ident) => {
        pub fn $fn(a: impl IntoExpr, b: impl IntoExpr, c: impl IntoExpr) -> Expr {
            Expr::$variant {
                a: Box::new(a.into_expr()),
                b: Box::new(b.into_expr()),
                c: Box::new(c.into_expr()),
            }
        }
    };
}

// mul_div_floor: ⌊a × b / c⌋ — a/b are U64 or U128 (same); c same or narrower unsigned.
ternary!(mul_div_floor, MulDivFloor);
// mul_div_ceil: like mul_div_floor with ceiling division.
ternary!(mul_div_ceil, MulDivCeil);

pub fn clamp(value: impl IntoExpr, lo: impl IntoExpr, hi: impl IntoExpr) -> Expr {
    Expr::Clamp {
        value: Box::new(value.into_expr()),
        lo: Box::new(lo.into_expr()),
        hi: Box::new(hi.into_expr()),
    }
}

pub fn select(cond: impl IntoExpr, then_expr: impl IntoExpr, else_expr: impl IntoExpr) -> Expr {
    Expr::Select {
        cond: Box::new(cond.into_expr()),
        then_expr: Box::new(then_expr.into_expr()),
        else_expr: Box::new(else_expr.into_expr()),
    }
}

/// Current `Frame.generation`. → `U64`.
pub fn frame_generation() -> Expr {
    Expr::FrameGeneration
}

/// Current `Frame.index_count`. → `U16`.
pub fn frame_index_count() -> Expr {
    Expr::FrameIndexCount
}

/// Current `Frame.authority`. → `Pubkey`.
pub fn frame_authority() -> Expr {
    Expr::FrameAuthority
}

/// `Clock::get()?.slot`. → `U64`.
pub fn sysvar_clock_slot() -> Expr {
    Expr::SysvarClockSlot
}

/// `Clock::get()?.epoch_start_timestamp`. → `I64`.
pub fn sysvar_clock_epoch_start_timestamp() -> Expr {
    Expr::SysvarClockEpochStartTimestamp
}

/// `Clock::get()?.epoch`. → `U64`.
pub fn sysvar_clock_epoch() -> Expr {
    Expr::SysvarClockEpoch
}

/// `Clock::get()?.leader_schedule_epoch`. → `U64`.
pub fn sysvar_clock_leader_schedule_epoch() -> Expr {
    Expr::SysvarClockLeaderScheduleEpoch
}

/// `Clock::get()?.unix_timestamp`. → `I64`.
pub fn sysvar_clock_unix_timestamp() -> Expr {
    Expr::SysvarClockUnixTimestamp
}

/// `Rent::get()?.minimum_balance(data_len)`. → `U64`. `data_len` must be `U32`.
pub fn sysvar_rent_minimum_balance(data_len: impl IntoExpr) -> Expr {
    Expr::SysvarRentMinimumBalance {
        data_len: Box::new(data_len.into_expr()),
    }
}
