//! Prover rules for `cvlr::mathint::native_math`: each function, through its
//! trait method, against the standard library's operation it is documented to
//! equal, for every input. The host tests cannot reach these paths: on the
//! host every function is the standard library's operation.
//!
//! `saturating_div` panics on a zero divisor, as the standard library's does;
//! the Prover drops the executions where either side panics, so its
//! equivalence rules compare the two on every other input, and each
//! `saturating_div_by_zero_panics_*` rule asserts `false` after a call with a
//! zero divisor: its assertion verifies and its sanity check fails, because no
//! execution gets past the call, which is the claim.
//!
//! An equivalence rule would still verify if a bug dropped some inputs (an
//! assumption failing inside a conversion out of `NativeInt`, say), so each
//! `reach_*` rule witnesses, with `cvlr_satisfy!`, an edge outcome computed
//! here: an overflow, a negative result, a saturated one.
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
        binary!(
            $checked_mul,
            $s,
            |x, y| x.n_checked_mul(y),
            x.checked_mul(y)
        );
        binary!(
            $checked_div,
            $s,
            |x, y| x.n_checked_div(y),
            x.checked_div(y)
        );
        binary!(
            $checked_add,
            $s,
            |x, y| x.n_checked_add(y),
            x.checked_add(y)
        );
        binary!(
            $checked_sub,
            $s,
            |x, y| x.n_checked_sub(y),
            x.checked_sub(y)
        );
        binary!(
            $saturating_mul,
            $s,
            |x, y| x.n_saturating_mul(y),
            x.saturating_mul(y)
        );
        binary!(
            $saturating_add,
            $s,
            |x, y| x.n_saturating_add(y),
            x.saturating_add(y)
        );
        binary!(
            $saturating_sub,
            $s,
            |x, y| x.n_saturating_sub(y),
            x.saturating_sub(y)
        );
        unary!(
            $saturating_neg,
            $s,
            |x| x.n_saturating_neg(),
            x.saturating_neg()
        );
        unary!(
            $saturating_abs,
            $s,
            |x| x.n_saturating_abs(),
            x.saturating_abs()
        );
        binary!(
            $saturating_div,
            $s,
            |x, y| x.n_saturating_div(y),
            x.saturating_div(y)
        );
        binary!(
            $wrapping_sub,
            $s,
            |x, y| x.n_wrapping_sub(y),
            x.wrapping_sub(y)
        );
        binary!($is_gt, $s, |x, y| x.n_is_gt(y), x > y);
        binary!($is_lt, $s, |x, y| x.n_is_lt(y), x < y);
        unary!(
            $neg_to_unsigned,
            $s,
            |x| x.n_neg_to_unsigned(),
            x.wrapping_neg() as $u
        );
        unary!($clamp_pos, $s, |x| x.n_clamp_pos(), x.max(0) as $u);
    };
}

macro_rules! unsigned_rules {
    ($u:ident, $s:ident, {
        $checked_mul:ident, $checked_add:ident, $checked_sub:ident, $checked_div:ident,
        $saturating_add:ident, $saturating_sub:ident, $saturating_mul:ident,
        $saturating_div:ident, $to_signed_clamped:ident $(,)?
    }) => {
        binary!(
            $checked_mul,
            $u,
            |x, y| x.n_checked_mul(y),
            x.checked_mul(y)
        );
        binary!(
            $checked_add,
            $u,
            |x, y| x.n_checked_add(y),
            x.checked_add(y)
        );
        binary!(
            $checked_sub,
            $u,
            |x, y| x.n_checked_sub(y),
            x.checked_sub(y)
        );
        binary!(
            $checked_div,
            $u,
            |x, y| x.n_checked_div(y),
            x.checked_div(y)
        );
        binary!(
            $saturating_add,
            $u,
            |x, y| x.n_saturating_add(y),
            x.saturating_add(y)
        );
        binary!(
            $saturating_sub,
            $u,
            |x, y| x.n_saturating_sub(y),
            x.saturating_sub(y)
        );
        binary!(
            $saturating_mul,
            $u,
            |x, y| x.n_saturating_mul(y),
            x.saturating_mul(y)
        );
        binary!(
            $saturating_div,
            $u,
            |x, y| x.n_saturating_div(y),
            x.saturating_div(y)
        );
        unary!(
            $to_signed_clamped,
            $u,
            |x| x.n_to_signed_clamped(),
            x.min($s::MAX as $u) as $s
        );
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

macro_rules! div_by_zero_panics {
    ($rule:ident, $t:ty) => {
        #[rule]
        pub fn $rule() {
            let x: $t = nondet();
            let y: $t = nondet();
            cvlr_assume!(y == 0);
            let _ = x.n_saturating_div(y);
            cvlr_assert!(false);
        }
    };
}

div_by_zero_panics!(saturating_div_by_zero_panics_i64, i64);
div_by_zero_panics!(saturating_div_by_zero_panics_i128, i128);
div_by_zero_panics!(saturating_div_by_zero_panics_u64, u64);
div_by_zero_panics!(saturating_div_by_zero_panics_u128, u128);

macro_rules! reach {
    ($rule:ident, $t:ty, |$x:ident, $y:ident| $outcome:expr) => {
        #[rule]
        pub fn $rule() {
            let $x: $t = nondet();
            let $y: $t = nondet();
            cvlr_satisfy!($outcome);
        }
    };
}

macro_rules! signed_reach {
    ($s:ident, {
        $mul_overflows:ident, $mul_negative:ident, $div_min_by_minus_one:ident,
        $sub_negative:ident, $saturate_min:ident, $saturate_max:ident,
        $abs_of_min:ident, $wrapping_sub_wraps:ident $(,)?
    }) => {
        reach!($mul_overflows, $s, |x, y| x.n_checked_mul(y).is_none());
        reach!($mul_negative, $s, |x, y| matches!(x.n_checked_mul(y), Some(r) if r < -1));
        reach!($div_min_by_minus_one, $s, |x, y| x == $s::MIN
            && y == -1
            && x.n_checked_div(y).is_none());
        reach!($sub_negative, $s, |x, y| matches!(x.n_checked_sub(y), Some(r) if r < 0));
        reach!($saturate_min, $s, |x, y| x.n_saturating_mul(y) == $s::MIN && x != 0 && y != 0
            && x.n_checked_mul(y).is_none());
        reach!($saturate_max, $s, |x, y| x.n_saturating_add(y) == $s::MAX
            && x.n_checked_add(y).is_none());
        reach!($abs_of_min, $s, |x, y| x == $s::MIN && y == 0
            && x.n_unsigned_abs() == $s::MIN.unsigned_abs());
        reach!($wrapping_sub_wraps, $s, |x, y| x.n_checked_sub(y).is_none()
            && x.n_wrapping_sub(y) == x.wrapping_sub(y));
    };
}

macro_rules! unsigned_reach {
    ($u:ident, { $mul_overflows:ident, $mul_fits_large:ident, $saturate_max:ident, $sub_underflows:ident $(,)? }) => {
        reach!($mul_overflows, $u, |x, y| x.n_checked_mul(y).is_none());
        reach!($mul_fits_large, $u, |x, y| matches!(x.n_checked_mul(y), Some(r) if r > $u::MAX / 2));
        reach!($saturate_max, $u, |x, y| x.n_saturating_mul(y) == $u::MAX && x.n_checked_mul(y).is_none());
        reach!($sub_underflows, $u, |x, y| x.n_checked_sub(y).is_none() && x.n_saturating_sub(y) == 0);
    };
}

signed_reach!(i64, {
    reach_checked_mul_overflows_i64, reach_checked_mul_negative_i64,
    reach_checked_div_min_by_minus_one_i64, reach_checked_sub_negative_i64,
    reach_saturating_mul_min_i64, reach_saturating_add_max_i64,
    reach_unsigned_abs_of_min_i64, reach_wrapping_sub_wraps_i64,
});

signed_reach!(i128, {
    reach_checked_mul_overflows_i128, reach_checked_mul_negative_i128,
    reach_checked_div_min_by_minus_one_i128, reach_checked_sub_negative_i128,
    reach_saturating_mul_min_i128, reach_saturating_add_max_i128,
    reach_unsigned_abs_of_min_i128, reach_wrapping_sub_wraps_i128,
});

unsigned_reach!(u64, {
    reach_checked_mul_overflows_u64, reach_checked_mul_fits_large_u64,
    reach_saturating_mul_max_u64, reach_checked_sub_underflows_u64,
});

unsigned_reach!(u128, {
    reach_checked_mul_overflows_u128, reach_checked_mul_fits_large_u128,
    reach_saturating_mul_max_u128, reach_checked_sub_underflows_u128,
});
