//! Scratch planner value handles.

use ifx_core::wire::{Expr, LetBinding, ValueType};
use solana_sdk::instruction::AccountMeta;
use solana_sdk::pubkey::Pubkey;

/// One planned binding: wire `LetBinding`, assigned index, origin frame, optional remaining accounts.
#[derive(Clone, Debug)]
pub struct ScratchValue {
    pub binding: LetBinding,
    pub index: u8,
    pub ty: ValueType,
    pub frame: Pubkey,
    pub remaining: Vec<AccountMeta>,
}

impl ScratchValue {
    pub fn as_expr(&self) -> Expr {
        crate::expr::r(self)
    }
}

impl From<&ScratchValue> for Expr {
    fn from(s: &ScratchValue) -> Self {
        crate::expr::r(s)
    }
}

impl From<ScratchValue> for Expr {
    fn from(s: ScratchValue) -> Self {
        crate::expr::r(&s)
    }
}

/// Anything that can be passed directly as an [`Expr`] operand:
/// an [`Expr`], `&Expr`, [`ScratchValue`], or `&ScratchValue`.
pub trait IntoExpr {
    fn into_expr(self) -> Expr;
}

impl IntoExpr for Expr {
    #[inline]
    fn into_expr(self) -> Expr {
        self
    }
}

impl IntoExpr for &Expr {
    #[inline]
    fn into_expr(self) -> Expr {
        self.clone()
    }
}

impl IntoExpr for ScratchValue {
    #[inline]
    fn into_expr(self) -> Expr {
        crate::expr::r(&self)
    }
}

impl IntoExpr for &ScratchValue {
    #[inline]
    fn into_expr(self) -> Expr {
        crate::expr::r(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expr;
    use crate::if_else;
    use crate::scratch::{FrameScratch, PlanNewFrameParams};
    use solana_sdk::pubkey::Pubkey;

    #[test]
    fn scratch_value_works_directly_as_expr() {
        let payer = Pubkey::new_unique();
        let frame_id = [1u8; 32];
        let mut plan = FrameScratch::plan_new_frame(PlanNewFrameParams {
            payer,
            frame_id: &frame_id,
            authority: payer,
            tape_len: 256,
            program_id: None,
        })
        .unwrap();

        let a = plan.scratch.let_const_u64(10).unwrap();
        let b = plan.scratch.let_const_u64(20).unwrap();
        let sum = plan.scratch.let_eval(expr::add(&a, &b)).unwrap();
        let cond = expr::gt(&sum, expr::u64(0));

        // Works with &Expr, Expr, and &ScratchValue without .as_expr() / expr::r(...)
        assert!(plan.scratch.ix_assert(&cond).is_ok());
        assert!(plan.scratch.ix_assert(expr::non_zero(&sum)).is_ok());

        let flag = plan.scratch.let_const_bool(true).unwrap();
        assert!(plan.scratch.ix_assert(&flag).is_ok());
        let _args = if_else::args(&flag, if_else::skip(), if_else::revert());

        // From / Into conversions also work
        let idx = a.index;
        let e1: Expr = (&a).into();
        let e2: Expr = a.into();
        assert!(matches!(e1, Expr::Value(v) if v.index == idx));
        assert!(matches!(e2, Expr::Value(v) if v.index == idx));
    }
}
