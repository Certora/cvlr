//! `native_math` against the standard library, on the host.
//!
//! Under `rt` every function is the standard library's operation, so these
//! tests check the wiring: each function and trait method reaches the
//! operation it is documented to equal, and panics where it does. The
//! native-integer paths are checked by the Prover rules in
//! `fixtures/native_math_prover`.

use std::panic::{catch_unwind, AssertUnwindSafe};

use cvlr_mathint::native_math::{NativeSignedMath, NativeUnsignedMath};

fn outcome<T>(f: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(f)).ok()
}

macro_rules! signed_agrees {
    ($test:ident, $s:ident, $u:ident) => {
        #[test]
        fn $test() {
            let edges: [$s; 11] = [
                $s::MIN,
                $s::MIN + 1,
                $s::MIN / 2,
                -7,
                -1,
                0,
                1,
                7,
                $s::MAX / 2,
                $s::MAX - 1,
                $s::MAX,
            ];
            for &x in &edges {
                assert_eq!(x.n_unsigned_abs(), x.unsigned_abs());
                assert_eq!(x.n_checked_abs(), x.checked_abs());
                assert_eq!(x.n_is_positive(), x.is_positive());
                assert_eq!(x.n_is_negative(), x.is_negative());
                assert_eq!(x.n_saturating_neg(), x.saturating_neg());
                assert_eq!(x.n_saturating_abs(), x.saturating_abs());
                assert_eq!(x.n_neg_to_unsigned(), x.wrapping_neg() as $u);
                assert_eq!(x.n_clamp_pos(), x.max(0) as $u);
                for &y in &edges {
                    assert_eq!(x.n_checked_mul(y), x.checked_mul(y));
                    assert_eq!(x.n_checked_div(y), x.checked_div(y));
                    assert_eq!(x.n_checked_add(y), x.checked_add(y));
                    assert_eq!(x.n_checked_sub(y), x.checked_sub(y));
                    assert_eq!(x.n_saturating_mul(y), x.saturating_mul(y));
                    assert_eq!(x.n_saturating_add(y), x.saturating_add(y));
                    assert_eq!(x.n_saturating_sub(y), x.saturating_sub(y));
                    assert_eq!(
                        outcome(|| x.n_saturating_div(y)),
                        outcome(|| x.saturating_div(y))
                    );
                    assert_eq!(x.n_wrapping_sub(y), x.wrapping_sub(y));
                    assert_eq!(x.n_is_gt(y), x > y);
                    assert_eq!(x.n_is_lt(y), x < y);
                }
            }
        }
    };
}

macro_rules! unsigned_agrees {
    ($test:ident, $u:ident, $s:ident) => {
        #[test]
        fn $test() {
            let edges: [$u; 9] = [
                0,
                1,
                7,
                $s::MAX as $u,
                $s::MAX as $u + 1,
                $u::MAX / 3,
                $u::MAX / 2 + 7,
                $u::MAX - 1,
                $u::MAX,
            ];
            for &x in &edges {
                assert_eq!(x.n_to_signed_clamped(), x.min($s::MAX as $u) as $s);
                for &y in &edges {
                    assert_eq!(x.n_checked_mul(y), x.checked_mul(y));
                    assert_eq!(x.n_checked_add(y), x.checked_add(y));
                    assert_eq!(x.n_checked_sub(y), x.checked_sub(y));
                    assert_eq!(x.n_checked_div(y), x.checked_div(y));
                    assert_eq!(x.n_saturating_add(y), x.saturating_add(y));
                    assert_eq!(x.n_saturating_sub(y), x.saturating_sub(y));
                    assert_eq!(x.n_saturating_mul(y), x.saturating_mul(y));
                    assert_eq!(
                        outcome(|| x.n_saturating_div(y)),
                        outcome(|| x.saturating_div(y))
                    );
                }
            }
        }
    };
}

signed_agrees!(i64_agrees_with_std, i64, u64);
signed_agrees!(i128_agrees_with_std, i128, u128);
unsigned_agrees!(u64_agrees_with_std, u64, i64);
unsigned_agrees!(u128_agrees_with_std, u128, i128);

#[test]
fn saturating_div_by_zero_panics() {
    assert!(outcome(|| 5i128.n_saturating_div(0)).is_none());
    assert!(outcome(|| 5u64.n_saturating_div(0)).is_none());
}
