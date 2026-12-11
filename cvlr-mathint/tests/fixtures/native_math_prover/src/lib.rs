//! Prover rules for `cvlr::mathint::native_math`: each function, through its
//! trait method, against the standard library's operation it is documented to
//! equal, for every input. The host tests cannot reach these paths: on the
//! host every function is the standard library's operation.
//!
//! `saturating_div` panics on a zero divisor, as the standard library's does;
//! the Prover drops the executions where either side panics, so its rules
//! compare the two on every other input.
//!
//! Run with `native_math_prover.conf`; see its header.

use cvlr::mathint::native_math::{NativeSignedMath, NativeUnsignedMath};
use cvlr::prelude::*;

macro_rules! unary {
    ($rule:ident, $t:ty, |$x:ident| $native:expr, $std:expr) => {
        #[rule]
        pub fn $rule() {
            let $x: $t = nondet();
            cvlr_assert_eq!($native, $std);
        }
    };
}

macro_rules! binary {
    ($rule:ident, $t:ty, |$x:ident, $y:ident| $native:expr, $std:expr) => {
        #[rule]
        pub fn $rule() {
            let $x: $t = nondet();
            let $y: $t = nondet();
            cvlr_assert_eq!($native, $std);
        }
    };
}

macro_rules! signed_rules {
    ($s:ident, $u:ident, {
        $unsigned_abs:ident, $checked_abs:ident, $is_positive:ident, $is_negative:ident,
        $checked_mul:ident, $checked_div:ident, $checked_add:ident, $checked_sub:ident,
        $saturating_mul:ident, $saturating_add:ident, $saturating_sub:ident,
        $saturating_neg:ident, $saturating_abs:ident, $saturating_div:ident,
        $wrapping_sub:ident, $is_gt:ident, $is_lt:ident, $neg_to_unsigned:ident,
        $clamp_pos:ident $(,)?
    }) => {
        unary!($unsigned_abs, $s, |x| x.n_unsigned_abs(), x.unsigned_abs());
        unary!($checked_abs, $s, |x| x.n_checked_abs(), x.checked_abs());
        unary!($is_positive, $s, |x| x.n_is_positive(), x.is_positive());
        unary!($is_negative, $s, |x| x.n_is_negative(), x.is_negative());
        binary!($checked_mul, $s, |x, y| x.n_checked_mul(y), x.checked_mul(y));
        binary!($checked_div, $s, |x, y| x.n_checked_div(y), x.checked_div(y));
        binary!($checked_add, $s, |x, y| x.n_checked_add(y), x.checked_add(y));
        binary!($checked_sub, $s, |x, y| x.n_checked_sub(y), x.checked_sub(y));
        binary!($saturating_mul, $s, |x, y| x.n_saturating_mul(y), x.saturating_mul(y));
        binary!($saturating_add, $s, |x, y| x.n_saturating_add(y), x.saturating_add(y));
        binary!($saturating_sub, $s, |x, y| x.n_saturating_sub(y), x.saturating_sub(y));
        unary!($saturating_neg, $s, |x| x.n_saturating_neg(), x.saturating_neg());
        unary!($saturating_abs, $s, |x| x.n_saturating_abs(), x.saturating_abs());
        binary!($saturating_div, $s, |x, y| x.n_saturating_div(y), x.saturating_div(y));
        binary!($wrapping_sub, $s, |x, y| x.n_wrapping_sub(y), x.wrapping_sub(y));
        binary!($is_gt, $s, |x, y| x.n_is_gt(y), x > y);
        binary!($is_lt, $s, |x, y| x.n_is_lt(y), x < y);
        unary!($neg_to_unsigned, $s, |x| x.n_neg_to_unsigned(), x.wrapping_neg() as $u);
        unary!($clamp_pos, $s, |x| x.n_clamp_pos(), x.max(0) as $u);
    };
}

macro_rules! unsigned_rules {
    ($u:ident, $s:ident, {
        $checked_mul:ident, $checked_add:ident, $checked_sub:ident, $checked_div:ident,
        $saturating_add:ident, $saturating_sub:ident, $saturating_mul:ident,
        $saturating_div:ident, $to_signed_clamped:ident $(,)?
    }) => {
        binary!($checked_mul, $u, |x, y| x.n_checked_mul(y), x.checked_mul(y));
        binary!($checked_add, $u, |x, y| x.n_checked_add(y), x.checked_add(y));
        binary!($checked_sub, $u, |x, y| x.n_checked_sub(y), x.checked_sub(y));
        binary!($checked_div, $u, |x, y| x.n_checked_div(y), x.checked_div(y));
        binary!($saturating_add, $u, |x, y| x.n_saturating_add(y), x.saturating_add(y));
        binary!($saturating_sub, $u, |x, y| x.n_saturating_sub(y), x.saturating_sub(y));
        binary!($saturating_mul, $u, |x, y| x.n_saturating_mul(y), x.saturating_mul(y));
        binary!($saturating_div, $u, |x, y| x.n_saturating_div(y), x.saturating_div(y));
        unary!($to_signed_clamped, $u, |x| x.n_to_signed_clamped(), x.min($s::MAX as $u) as $s);
    };
}

signed_rules!(i64, u64, {
    unsigned_abs_i64, checked_abs_i64, is_positive_i64, is_negative_i64,
    checked_mul_i64, checked_div_i64, checked_add_i64, checked_sub_i64,
    saturating_mul_i64, saturating_add_i64, saturating_sub_i64,
    saturating_neg_i64, saturating_abs_i64, saturating_div_i64,
    wrapping_sub_i64, is_gt_i64, is_lt_i64, neg_to_unsigned_i64, clamp_pos_i64,
});

signed_rules!(i128, u128, {
    unsigned_abs_i128, checked_abs_i128, is_positive_i128, is_negative_i128,
    checked_mul_i128, checked_div_i128, checked_add_i128, checked_sub_i128,
    saturating_mul_i128, saturating_add_i128, saturating_sub_i128,
    saturating_neg_i128, saturating_abs_i128, saturating_div_i128,
    wrapping_sub_i128, is_gt_i128, is_lt_i128, neg_to_unsigned_i128, clamp_pos_i128,
});

unsigned_rules!(u64, i64, {
    checked_mul_u64, checked_add_u64, checked_sub_u64, checked_div_u64,
    saturating_add_u64, saturating_sub_u64, saturating_mul_u64,
    saturating_div_u64, to_signed_clamped_u64,
});

unsigned_rules!(u128, i128, {
    checked_mul_u128, checked_add_u128, checked_sub_u128, checked_div_u128,
    saturating_add_u128, saturating_sub_u128, saturating_mul_u128,
    saturating_div_u128, to_signed_clamped_u128,
});
