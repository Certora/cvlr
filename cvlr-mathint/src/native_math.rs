//! The standard library's checked and saturating integer operations, and
//! `wrapping_sub`, computed on native integers.
//!
//! A program's `checked_mul`, `saturating_sub` and the like are, to the
//! Prover, a bit-vector operation with an overflow test hanging off it, and
//! for 128-bit signed operands a call into compiler-rt (`__muloti4`). Each
//! function here returns exactly what the standard library's operation of the
//! same name returns, including `None` and the saturated value on overflow,
//! and panics where it panics, but computes it as integer arithmetic on
//! [`NativeInt`](crate::NativeInt)s and range checks against constants. Overflow stays
//! reachable, so a property that something cannot overflow is still proved
//! rather than assumed.
//!
//! There is one module per type ([`i64_ops`], [`i128_ops`], [`u64_ops`],
//! [`u128_ops`]) and the same functions as methods of [`NativeSignedMath`] and
//! [`NativeUnsignedMath`]. The methods are prefixed `n_` because an inherent
//! method of a primitive type always wins over a trait method of the same
//! name. To use them in a program, redirect its arithmetic helpers to them
//! under the verification feature:
//!
//! ```ignore
//! impl SafeMath for i128 {
//!     fn safe_mul(self, v: Self) -> Result<Self> {
//!         #[cfg(feature = "certora")]
//!         let product = cvlr::mathint::native_math::NativeSignedMath::n_checked_mul(self, v);
//!         #[cfg(not(feature = "certora"))]
//!         let product = self.checked_mul(v);
//!         product.ok_or(ErrorCode::MathOverflow.into())
//!     }
//! }
//! ```
//!
//! A few functions have no operation of the same name in the standard library:
//! [`is_gt`](i128_ops::is_gt), [`is_lt`](i128_ops::is_lt),
//! [`neg_to_unsigned`](i128_ops::neg_to_unsigned),
//! [`clamp_pos`](i128_ops::clamp_pos) and
//! [`to_signed_clamped`](u128_ops::to_signed_clamped). Each one's
//! documentation gives the expression it equals.
//!
//! # What the Prover needs
//!
//! Run with `-solanaTACMathInt true` and `-solanaTACSoundSignedMath true`.
//! Without sound signed math, a negative result computed here is not
//! represented the way the program's own negative values are: it can compare
//! unequal to the standard library's result, even where each equals the exact
//! value the Prover computes for it, and the program's signed comparisons on
//! it cannot be trusted. The rules in `tests/fixtures/native_math_prover`
//! check every function against the standard library's operation; they need
//! a Prover that encodes 128-bit arithmetic and overflow checks correctly
//! under sound signed math, which the Prover does from release 8.20.0.
//!
//! The functions are `#[inline(never)]`, so that a program reaches the bodies
//! the rules verified, whatever its opt-level; the Prover inlines them itself.
//! Forced into the caller with `#[inline(always)]`, the rules for
//! `checked_mul` on `i64` and `i128` and `saturating_mul` on `i128` time out.
//! Do not mark them `#[inline(never)]` in a Prover inlining file: each call
//! would then be opaque to the Prover, its result unconstrained.
//!
//! Each 128-bit result reaches the program as a `u128` through
//! `NativeInt::into_u128`. The Prover writes that `u128` only when it can find
//! the stack slot that receives it. Otherwise it logs "Cannot determine the
//! returned low and high bits" and writes nothing, so the slot keeps whatever
//! it held: unconstrained if fresh, but the previous value if the program wrote
//! the slot before, which can make a false assertion verify. A run that logs
//! that warning cannot be trusted.
//!
//! # Run-time implementation
//!
//! With the `rt` feature, where native integers are 64 bits wide, every
//! function is the standard library's operation.

/// Signed integer operations computed on native integers.
///
/// Implemented for `i64` and `i128`. See the [module documentation](self).
pub trait NativeSignedMath: Sized + Copy {
    /// The unsigned type of the same width.
    type Unsigned;

    /// As [`i128::unsigned_abs`].
    fn n_unsigned_abs(self) -> Self::Unsigned;
    /// As [`i128::checked_abs`].
    fn n_checked_abs(self) -> Option<Self>;
    /// As [`i128::is_positive`].
    fn n_is_positive(self) -> bool;
    /// As [`i128::is_negative`].
    fn n_is_negative(self) -> bool;
    /// As [`i128::checked_mul`].
    fn n_checked_mul(self, rhs: Self) -> Option<Self>;
    /// As [`i128::checked_div`].
    fn n_checked_div(self, rhs: Self) -> Option<Self>;
    /// As [`i128::checked_add`].
    fn n_checked_add(self, rhs: Self) -> Option<Self>;
    /// As [`i128::checked_sub`].
    fn n_checked_sub(self, rhs: Self) -> Option<Self>;
    /// As [`i128::saturating_mul`].
    fn n_saturating_mul(self, rhs: Self) -> Self;
    /// As [`i128::saturating_add`].
    fn n_saturating_add(self, rhs: Self) -> Self;
    /// As [`i128::saturating_sub`].
    fn n_saturating_sub(self, rhs: Self) -> Self;
    /// As [`i128::saturating_neg`].
    fn n_saturating_neg(self) -> Self;
    /// As [`i128::saturating_abs`].
    fn n_saturating_abs(self) -> Self;
    /// As [`i128::saturating_div`]: panics if `rhs` is zero.
    fn n_saturating_div(self, rhs: Self) -> Self;
    /// As [`i128::wrapping_sub`].
    fn n_wrapping_sub(self, rhs: Self) -> Self;
    /// `self > other`.
    fn n_is_gt(self, other: Self) -> bool;
    /// `self < other`.
    fn n_is_lt(self, other: Self) -> bool;
    /// `self.wrapping_neg() as Self::Unsigned`.
    fn n_neg_to_unsigned(self) -> Self::Unsigned;
    /// `self.max(0) as Self::Unsigned`.
    fn n_clamp_pos(self) -> Self::Unsigned;
}

/// Unsigned integer operations computed on native integers.
///
/// Implemented for `u64` and `u128`. See the [module documentation](self).
pub trait NativeUnsignedMath: Sized + Copy {
    /// The signed type of the same width.
    type Signed;

    /// As [`u128::checked_mul`].
    fn n_checked_mul(self, rhs: Self) -> Option<Self>;
    /// As [`u128::checked_add`].
    fn n_checked_add(self, rhs: Self) -> Option<Self>;
    /// As [`u128::checked_sub`].
    fn n_checked_sub(self, rhs: Self) -> Option<Self>;
    /// As [`u128::checked_div`].
    fn n_checked_div(self, rhs: Self) -> Option<Self>;
    /// As [`u128::saturating_add`].
    fn n_saturating_add(self, rhs: Self) -> Self;
    /// As [`u128::saturating_sub`].
    fn n_saturating_sub(self, rhs: Self) -> Self;
    /// As [`u128::saturating_mul`].
    fn n_saturating_mul(self, rhs: Self) -> Self;
    /// As [`u128::saturating_div`]: panics if `rhs` is zero.
    fn n_saturating_div(self, rhs: Self) -> Self;
    /// `self.min(Self::Signed::MAX as Self) as Self::Signed`.
    fn n_to_signed_clamped(self) -> Self::Signed;
}

macro_rules! impl_native_signed_math {
    ($mod_name:ident, $signed:ident, $unsigned:ident, $bits:literal, $u_max:expr) => {
        #[doc = concat!("[`NativeSignedMath`] for `", stringify!($signed), "`, as free functions.")]
        ///
        /// See the [module documentation](super).
        pub mod $mod_name {
            use crate::NativeInt;

            #[inline(never)]
            fn zero() -> NativeInt {
                NativeInt::from(0u64)
            }

            /// The largest value of the signed type.
            #[inline(never)]
            fn smax() -> NativeInt {
                $u_max / 2u64
            }

            /// The smallest value of the signed type, sign-extended, from
            /// `smax()`.
            #[inline(never)]
            fn smin(smax: NativeInt) -> NativeInt {
                (smax + 1u64).sext($bits)
            }

            #[inline(never)]
            fn widen(x: $signed) -> NativeInt {
                NativeInt::from(x as $unsigned).sext($bits)
            }

            /// `r` modulo `2^bits`, as the signed type.
            #[inline(never)]
            fn wrap(r: NativeInt) -> $signed {
                <$unsigned>::from(r.mask($bits)) as $signed
            }

            #[inline(never)]
            fn checked(r: NativeInt) -> Option<$signed> {
                let smax = smax();
                if r.sge(smin(smax)) && r.sle(smax) {
                    Some(wrap(r))
                } else {
                    None
                }
            }

            #[inline(never)]
            fn saturated(r: NativeInt) -> $signed {
                let smax = smax();
                if r.slt(smin(smax)) {
                    $signed::MIN
                } else if r.sgt(smax) {
                    $signed::MAX
                } else {
                    wrap(r)
                }
            }

            /// `|w|` for a widened `w`, and whether `w` is negative.
            #[inline(never)]
            fn abs_sign(w: NativeInt) -> (NativeInt, bool) {
                if w.slt(zero()) {
                    (-w, true)
                } else {
                    (w, false)
                }
            }

            /// `|x|`, which for the smallest value is `smax() + 1`.
            #[inline(never)]
            fn magnitude(x: $signed) -> NativeInt {
                abs_sign(widen(x)).0
            }

            /// `lhs / rhs` rounded toward zero, for `rhs != 0`, unbounded.
            #[inline(never)]
            fn quotient(lhs: $signed, rhs: $signed) -> NativeInt {
                let (l, l_negative) = abs_sign(widen(lhs));
                let (r, r_negative) = abs_sign(widen(rhs));
                let q = l / r;
                if l_negative != r_negative {
                    -q
                } else {
                    q
                }
            }

            #[doc = concat!("As [`", stringify!($signed), "::unsigned_abs`].")]
            #[inline(never)]
            pub fn unsigned_abs(x: $signed) -> $unsigned {
                if cfg!(feature = "rt") {
                    return x.unsigned_abs();
                }
                <$unsigned>::from(magnitude(x))
            }

            #[doc = concat!("As [`", stringify!($signed), "::checked_abs`].")]
            #[inline(never)]
            pub fn checked_abs(x: $signed) -> Option<$signed> {
                if cfg!(feature = "rt") {
                    return x.checked_abs();
                }
                checked(magnitude(x))
            }

            #[doc = concat!("As [`", stringify!($signed), "::is_positive`].")]
            #[inline(never)]
            pub fn is_positive(x: $signed) -> bool {
                if cfg!(feature = "rt") {
                    return x.is_positive();
                }
                widen(x).sgt(zero())
            }

            #[doc = concat!("As [`", stringify!($signed), "::is_negative`].")]
            #[inline(never)]
            pub fn is_negative(x: $signed) -> bool {
                if cfg!(feature = "rt") {
                    return x.is_negative();
                }
                widen(x).slt(zero())
            }

            #[doc = concat!("As [`", stringify!($signed), "::checked_mul`].")]
            #[inline(never)]
            pub fn checked_mul(lhs: $signed, rhs: $signed) -> Option<$signed> {
                if cfg!(feature = "rt") {
                    return lhs.checked_mul(rhs);
                }
                checked(widen(lhs) * widen(rhs))
            }

            #[doc = concat!("As [`", stringify!($signed), "::checked_div`].")]
            #[inline(never)]
            pub fn checked_div(lhs: $signed, rhs: $signed) -> Option<$signed> {
                if cfg!(feature = "rt") {
                    return lhs.checked_div(rhs);
                }
                if rhs == 0 {
                    return None;
                }
                checked(quotient(lhs, rhs))
            }

            #[doc = concat!("As [`", stringify!($signed), "::checked_add`].")]
            #[inline(never)]
            pub fn checked_add(lhs: $signed, rhs: $signed) -> Option<$signed> {
                if cfg!(feature = "rt") {
                    return lhs.checked_add(rhs);
                }
                checked(widen(lhs) + widen(rhs))
            }

            #[doc = concat!("As [`", stringify!($signed), "::checked_sub`].")]
            #[inline(never)]
            pub fn checked_sub(lhs: $signed, rhs: $signed) -> Option<$signed> {
                if cfg!(feature = "rt") {
                    return lhs.checked_sub(rhs);
                }
                checked(widen(lhs) - widen(rhs))
            }

            #[doc = concat!("As [`", stringify!($signed), "::saturating_mul`].")]
            #[inline(never)]
            pub fn saturating_mul(lhs: $signed, rhs: $signed) -> $signed {
                if cfg!(feature = "rt") {
                    return lhs.saturating_mul(rhs);
                }
                saturated(widen(lhs) * widen(rhs))
            }

            #[doc = concat!("As [`", stringify!($signed), "::saturating_add`].")]
            #[inline(never)]
            pub fn saturating_add(lhs: $signed, rhs: $signed) -> $signed {
                if cfg!(feature = "rt") {
                    return lhs.saturating_add(rhs);
                }
                saturated(widen(lhs) + widen(rhs))
            }

            #[doc = concat!("As [`", stringify!($signed), "::saturating_sub`].")]
            #[inline(never)]
            pub fn saturating_sub(lhs: $signed, rhs: $signed) -> $signed {
                if cfg!(feature = "rt") {
                    return lhs.saturating_sub(rhs);
                }
                saturated(widen(lhs) - widen(rhs))
            }

            #[doc = concat!("As [`", stringify!($signed), "::saturating_neg`].")]
            #[inline(never)]
            pub fn saturating_neg(x: $signed) -> $signed {
                if cfg!(feature = "rt") {
                    return x.saturating_neg();
                }
                saturated(-widen(x))
            }

            #[doc = concat!("As [`", stringify!($signed), "::saturating_abs`].")]
            #[inline(never)]
            pub fn saturating_abs(x: $signed) -> $signed {
                if cfg!(feature = "rt") {
                    return x.saturating_abs();
                }
                saturated(magnitude(x))
            }

            #[doc = concat!("As [`", stringify!($signed), "::saturating_div`]: panics if `rhs` is zero.")]
            #[inline(never)]
            pub fn saturating_div(lhs: $signed, rhs: $signed) -> $signed {
                if cfg!(feature = "rt") {
                    return lhs.saturating_div(rhs);
                }
                if rhs == 0 {
                    panic!("attempt to divide by zero");
                }
                saturated(quotient(lhs, rhs))
            }

            #[doc = concat!("As [`", stringify!($signed), "::wrapping_sub`].")]
            #[inline(never)]
            pub fn wrapping_sub(lhs: $signed, rhs: $signed) -> $signed {
                if cfg!(feature = "rt") {
                    return lhs.wrapping_sub(rhs);
                }
                wrap(widen(lhs) - widen(rhs))
            }

            /// `x > y`.
            #[inline(never)]
            pub fn is_gt(x: $signed, y: $signed) -> bool {
                if cfg!(feature = "rt") {
                    return x > y;
                }
                widen(x).sgt(widen(y))
            }

            /// `x < y`.
            #[inline(never)]
            pub fn is_lt(x: $signed, y: $signed) -> bool {
                if cfg!(feature = "rt") {
                    return x < y;
                }
                widen(x).slt(widen(y))
            }

            #[doc = concat!("`x.wrapping_neg() as ", stringify!($unsigned), "`.")]
            #[inline(never)]
            pub fn neg_to_unsigned(x: $signed) -> $unsigned {
                if cfg!(feature = "rt") {
                    return x.wrapping_neg() as $unsigned;
                }
                <$unsigned>::from((-widen(x)).mask($bits))
            }

            #[doc = concat!("`x.max(0) as ", stringify!($unsigned), "`.")]
            #[inline(never)]
            pub fn clamp_pos(x: $signed) -> $unsigned {
                if cfg!(feature = "rt") {
                    return x.max(0) as $unsigned;
                }
                if is_positive(x) {
                    x as $unsigned
                } else {
                    0
                }
            }
        }

        impl NativeSignedMath for $signed {
            type Unsigned = $unsigned;

            #[inline(never)]
            fn n_unsigned_abs(self) -> $unsigned {
                $mod_name::unsigned_abs(self)
            }
            #[inline(never)]
            fn n_checked_abs(self) -> Option<Self> {
                $mod_name::checked_abs(self)
            }
            #[inline(never)]
            fn n_is_positive(self) -> bool {
                $mod_name::is_positive(self)
            }
            #[inline(never)]
            fn n_is_negative(self) -> bool {
                $mod_name::is_negative(self)
            }
            #[inline(never)]
            fn n_checked_mul(self, rhs: Self) -> Option<Self> {
                $mod_name::checked_mul(self, rhs)
            }
            #[inline(never)]
            fn n_checked_div(self, rhs: Self) -> Option<Self> {
                $mod_name::checked_div(self, rhs)
            }
            #[inline(never)]
            fn n_checked_add(self, rhs: Self) -> Option<Self> {
                $mod_name::checked_add(self, rhs)
            }
            #[inline(never)]
            fn n_checked_sub(self, rhs: Self) -> Option<Self> {
                $mod_name::checked_sub(self, rhs)
            }
            #[inline(never)]
            fn n_saturating_mul(self, rhs: Self) -> Self {
                $mod_name::saturating_mul(self, rhs)
            }
            #[inline(never)]
            fn n_saturating_add(self, rhs: Self) -> Self {
                $mod_name::saturating_add(self, rhs)
            }
            #[inline(never)]
            fn n_saturating_sub(self, rhs: Self) -> Self {
                $mod_name::saturating_sub(self, rhs)
            }
            #[inline(never)]
            fn n_saturating_neg(self) -> Self {
                $mod_name::saturating_neg(self)
            }
            #[inline(never)]
            fn n_saturating_abs(self) -> Self {
                $mod_name::saturating_abs(self)
            }
            #[inline(never)]
            fn n_saturating_div(self, rhs: Self) -> Self {
                $mod_name::saturating_div(self, rhs)
            }
            #[inline(never)]
            fn n_wrapping_sub(self, rhs: Self) -> Self {
                $mod_name::wrapping_sub(self, rhs)
            }
            #[inline(never)]
            fn n_is_gt(self, other: Self) -> bool {
                $mod_name::is_gt(self, other)
            }
            #[inline(never)]
            fn n_is_lt(self, other: Self) -> bool {
                $mod_name::is_lt(self, other)
            }
            #[inline(never)]
            fn n_neg_to_unsigned(self) -> $unsigned {
                $mod_name::neg_to_unsigned(self)
            }
            #[inline(never)]
            fn n_clamp_pos(self) -> $unsigned {
                $mod_name::clamp_pos(self)
            }
        }
    };
}

macro_rules! impl_native_unsigned_math {
    ($mod_name:ident, $unsigned:ident, $signed:ident, $u_max:expr) => {
        #[doc = concat!("[`NativeUnsignedMath`] for `", stringify!($unsigned), "`, as free functions.")]
        ///
        /// See the [module documentation](super).
        pub mod $mod_name {
            use crate::NativeInt;

            #[inline(never)]
            fn umax() -> NativeInt {
                $u_max
            }

            #[inline(never)]
            fn checked(r: NativeInt) -> Option<$unsigned> {
                if r > umax() {
                    None
                } else {
                    Some(<$unsigned>::from(r))
                }
            }

            #[inline(never)]
            fn saturated(r: NativeInt) -> $unsigned {
                if r > umax() {
                    $unsigned::MAX
                } else {
                    <$unsigned>::from(r)
                }
            }

            #[doc = concat!("As [`", stringify!($unsigned), "::checked_mul`].")]
            #[inline(never)]
            pub fn checked_mul(lhs: $unsigned, rhs: $unsigned) -> Option<$unsigned> {
                if cfg!(feature = "rt") {
                    return lhs.checked_mul(rhs);
                }
                checked(NativeInt::from(lhs) * NativeInt::from(rhs))
            }

            #[doc = concat!("As [`", stringify!($unsigned), "::checked_add`].")]
            #[inline(never)]
            pub fn checked_add(lhs: $unsigned, rhs: $unsigned) -> Option<$unsigned> {
                if cfg!(feature = "rt") {
                    return lhs.checked_add(rhs);
                }
                checked(NativeInt::from(lhs) + NativeInt::from(rhs))
            }

            #[doc = concat!("As [`", stringify!($unsigned), "::checked_sub`].")]
            #[inline(never)]
            pub fn checked_sub(lhs: $unsigned, rhs: $unsigned) -> Option<$unsigned> {
                if cfg!(feature = "rt") {
                    return lhs.checked_sub(rhs);
                }
                let (lhs, rhs) = (NativeInt::from(lhs), NativeInt::from(rhs));
                if lhs >= rhs {
                    Some(<$unsigned>::from(lhs - rhs))
                } else {
                    None
                }
            }

            #[doc = concat!("As [`", stringify!($unsigned), "::checked_div`].")]
            #[inline(never)]
            pub fn checked_div(lhs: $unsigned, rhs: $unsigned) -> Option<$unsigned> {
                if cfg!(feature = "rt") {
                    return lhs.checked_div(rhs);
                }
                if rhs == 0 {
                    None
                } else {
                    Some(<$unsigned>::from(NativeInt::from(lhs) / NativeInt::from(rhs)))
                }
            }

            #[doc = concat!("As [`", stringify!($unsigned), "::saturating_add`].")]
            #[inline(never)]
            pub fn saturating_add(lhs: $unsigned, rhs: $unsigned) -> $unsigned {
                if cfg!(feature = "rt") {
                    return lhs.saturating_add(rhs);
                }
                saturated(NativeInt::from(lhs) + NativeInt::from(rhs))
            }

            #[doc = concat!("As [`", stringify!($unsigned), "::saturating_sub`].")]
            #[inline(never)]
            pub fn saturating_sub(lhs: $unsigned, rhs: $unsigned) -> $unsigned {
                if cfg!(feature = "rt") {
                    return lhs.saturating_sub(rhs);
                }
                let (lhs, rhs) = (NativeInt::from(lhs), NativeInt::from(rhs));
                if lhs < rhs {
                    0
                } else {
                    <$unsigned>::from(lhs - rhs)
                }
            }

            #[doc = concat!("As [`", stringify!($unsigned), "::saturating_mul`].")]
            #[inline(never)]
            pub fn saturating_mul(lhs: $unsigned, rhs: $unsigned) -> $unsigned {
                if cfg!(feature = "rt") {
                    return lhs.saturating_mul(rhs);
                }
                saturated(NativeInt::from(lhs) * NativeInt::from(rhs))
            }

            #[doc = concat!("As [`", stringify!($unsigned), "::saturating_div`]: panics if `rhs` is zero.")]
            #[inline(never)]
            pub fn saturating_div(lhs: $unsigned, rhs: $unsigned) -> $unsigned {
                if cfg!(feature = "rt") {
                    return lhs.saturating_div(rhs);
                }
                if rhs == 0 {
                    panic!("attempt to divide by zero");
                }
                <$unsigned>::from(NativeInt::from(lhs) / NativeInt::from(rhs))
            }

            #[doc = concat!("`x.min(", stringify!($signed), "::MAX as ", stringify!($unsigned), ") as ", stringify!($signed), "`.")]
            #[inline(never)]
            pub fn to_signed_clamped(x: $unsigned) -> $signed {
                if cfg!(feature = "rt") {
                    return x.min($signed::MAX as $unsigned) as $signed;
                }
                if NativeInt::from(x) > umax() / 2u64 {
                    $signed::MAX
                } else {
                    x as $signed
                }
            }
        }

        impl NativeUnsignedMath for $unsigned {
            type Signed = $signed;

            #[inline(never)]
            fn n_checked_mul(self, rhs: Self) -> Option<Self> {
                $mod_name::checked_mul(self, rhs)
            }
            #[inline(never)]
            fn n_checked_add(self, rhs: Self) -> Option<Self> {
                $mod_name::checked_add(self, rhs)
            }
            #[inline(never)]
            fn n_checked_sub(self, rhs: Self) -> Option<Self> {
                $mod_name::checked_sub(self, rhs)
            }
            #[inline(never)]
            fn n_checked_div(self, rhs: Self) -> Option<Self> {
                $mod_name::checked_div(self, rhs)
            }
            #[inline(never)]
            fn n_saturating_add(self, rhs: Self) -> Self {
                $mod_name::saturating_add(self, rhs)
            }
            #[inline(never)]
            fn n_saturating_sub(self, rhs: Self) -> Self {
                $mod_name::saturating_sub(self, rhs)
            }
            #[inline(never)]
            fn n_saturating_mul(self, rhs: Self) -> Self {
                $mod_name::saturating_mul(self, rhs)
            }
            #[inline(never)]
            fn n_saturating_div(self, rhs: Self) -> Self {
                $mod_name::saturating_div(self, rhs)
            }
            #[inline(never)]
            fn n_to_signed_clamped(self) -> $signed {
                $mod_name::to_signed_clamped(self)
            }
        }
    };
}

impl_native_signed_math!(i64_ops, i64, u64, 64, crate::NativeInt::u64_max());
impl_native_signed_math!(i128_ops, i128, u128, 128, crate::NativeInt::u128_max());
impl_native_unsigned_math!(u64_ops, u64, i64, crate::NativeInt::u64_max());
impl_native_unsigned_math!(u128_ops, u128, i128, crate::NativeInt::u128_max());
