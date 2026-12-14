# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->
## [Unreleased] - ReleaseDate

## [0.6.6] - 2026-12-14

### Fixed
  - The docs of `cvlr-mathint`'s `native_math` and `cvlr-fixed`'s `exact`
    said a `u128` result the Prover cannot place is left unconstrained. The
    Prover writes nothing then, so the slot keeps its previous value if the
    program wrote it before, which can make a false assertion verify.

## [0.6.5] - 2026-12-11

### Added
  - `cvlr-mathint`'s `native_math` module (also `cvlr::mathint::native_math`):
    the standard library's `checked_*`, `saturating_*` and `wrapping_sub`
    operations on `i64`, `i128`, `u64` and `u128`, plus `unsigned_abs`,
    `is_positive`, `is_negative` and a few clamping helpers, computed on
    native integers. Each returns exactly what the standard library's
    operation returns, overflow included, and `saturating_div` panics on a
    zero divisor as the standard library's does. Available as free functions
    (`i128_ops::checked_mul`) and as `n_`-prefixed methods of the
    `NativeSignedMath` and `NativeUnsignedMath` traits. Ported from the
    Prover's `MathEquivTest`, with its rules extended to every function.

## [0.6.4] - 2026-11-25

### Added
  - `cvlr-fixed`'s `exact` module, behind the `fixed` feature:
    `ExactFixedU128<Frac>`, a verification-only stand-in for a program's
    128-bit `fixed::FixedU128<Frac>` that computes exactly what the wide type
    computes. It wraps the wide type and delegates to it, except that
    fixed-point `*` and `/` in all their forms, rounding (`int`, `frac`,
    `floor`, `round_to_zero`, `ceil`, `round`), comparisons with primitive
    integers and `From` a primitive integer are computed on native integers,
    which the Prover models exactly, instead of through 256-bit intermediates.
    Its operators, `ceil` and `round` panic on overflow exactly when the
    program's `fixed` does.
  - `cvlr_fixed::exact_lit!`, a compile-time literal of such a type, the
    stand-in for `fixed_macro`'s literal macros.

### Changed
  - `cvlr`'s `rt` feature now enables `cvlr-fixed/rt`, so host builds through
    `cvlr` get `cvlr-fixed`'s host implementations.

## [0.6.3] - 2026-11-18

### Added
  - `cvlr-fixed`'s `narrow` module, behind a new `fixed` feature:
    `NarrowFixedU128<Frac, NFrac>`, a verification-only stand-in for a
    program's 128-bit `fixed::FixedU128<Frac>` that computes at 64 bits with
    `NFrac` fractional bits. It keeps the wide type's `u128` bit encoding, its
    overflow behavior and the parts of its API programs commonly use; every
    result is the wide result rounded down to the narrow grid. Results that
    fit only the wide type are assumed away, except by `saturating_*` and
    `from_bits`, which clamp to the narrow maximum. The operations the Prover
    would otherwise see as 128-bit shifts, products, divisions or sums are
    native integers, which it models exactly, with or without
    `-solanaTACSoundSignedMath`.
  - `cvlr_fixed::narrow_lit!`, a compile-time literal of such a type, the
    stand-in for `fixed_macro`'s literal macros.

## [0.6.2] - 2026-10-27

### Added
  - Documentation for every public item in the workspace, with corrections to
    existing docs where they disagreed with how the Prover models the item; CI
    now fails on undocumented public items.
  - `cvlr-nondet` exports `cvlr_nondet_u32` and `cvlr_nondet_u64`, for
    `cvlr-soroban`'s generated sanity rules.
  - `#[rule]` records each compiled rule's name in the `.cvlr_rules` section of
    the program.
  - `cvlr-rule-manifest` crate: the `.cvlr_rules` format, its anchor record, and
    the record static a rule macro emits, for reuse by other chains' `#[rule]`.

### Changed
  - On `wasm32-*-none` targets, the Prover intrinsics are imported from the
    `env` wasm module, as Soroban contracts link them.
  - `cvlr-spec` is `#![no_std]`, so `no_std` crates such as Soroban contracts
    on recent `soroban-sdk` can use it.

## [0.6.1] - 2026-03-28

# Changes
 - implementation of NativeInt into u128 conversion using new Prover intrinsic

## [0.6.0] - 2026-03-28

### Added
  - `cvlr-spec`: lemmas, predicates, formulas (including two-state), and macros to generate rules from specs
  - `cvlr-decimal` with CVLR logging for decimals
  - `cvlr_eval_that!` / `cvlr_eval_all!` to evaluate the assert-that DSL as boolean Rust code
  - Richer `cvlr_assert_that!` behavior (e.g. `if`/`else`) and scope logging around asserts and assumes

### Changed
  - `CvlrBoolExpr` renamed to `CvlrFormula`; `cvlr_impl!` renamed to `cvlr_implies!`
  - `cvlr` re-exports the new spec and decimal crates

### Fixed
  - Macro expansion issues in asserts, assumes, lemmas, and generated temporaries (ordering, scopes, empty lists, grouped expressions)

## [0.5.0] - 2025-12-19
### Fixed
  - Restored missing functionality in the `clog!` macro.

### Added
  - Introduced the `cvlr-derive` crate for custom derive macros
  - Implemented derives for the `CvlrLog` and `Nondet` traits
  - Added new assertion macros:
    - `cvlr_assert_if!` for guarded (conditional) assertions
    - `cvlr_assert_that!`, a macro supporting a simple DSL for assertions that produces detailed information in counterexamples
    - `cvlr_assert_all!` for asserting a list of expressions at once
    - `cvlr_assume_that!` and `cvlr_assume_all!` to mirror their assertion counterparts for making assumptions instead of assertions

## [0.4.2] 2025-12-19
### Fixed
  - `NativeFixed::to_bits` overly conservative assumption
### Added
  - `cvlr_log_impl!` macro to help implement `CvlrLog` trait
  - `cvlr_assume_XXX!` macros to match `cvlr_assert_XXX`
  - more local tests
### Changed
  - removed duplicate definitions in cvlr-asserts

## [0.4.1] - 2025-05-14

### Added
  - Allow extra comma at the end of clog! macro
  - cvlr-fixed library supports div and ceil
  - cvlr-fixed numbers are logged as decimals
  - Source location added for rule attribute
  - Support for scopes in cvlr-log
### Changed
  - NativeInt are passed by value internally
### Removed


## [0.4.0] - 2025-03-17

### Added
  - Logging of i128 and u128 integers
  - Release package on crates.io

### Changed

### Removed

## [0.3.2] - 2025-02-01

### Added
  - This is the first official release

### Fixed

### Changed

### Removed

<!-- next-url -->
[Unreleased]: https://github.com/Certora/cvlr/compare/cvlr-v0.6.6...HEAD
[0.6.6]: https://github.com/Certora/cvlr/compare/cvlr-v0.6.5...cvlr-v0.6.6
[0.6.5]: https://github.com/Certora/cvlr/compare/cvlr-v0.6.4...cvlr-v0.6.5
[0.6.4]: https://github.com/Certora/cvlr/compare/cvlr-v0.6.3...cvlr-v0.6.4
[0.6.3]: https://github.com/Certora/cvlr/compare/cvlr-v0.6.2...cvlr-v0.6.3
[0.6.2]: https://github.com/Certora/cvlr/compare/cvlr-v0.6.1...cvlr-v0.6.2
[0.6.1]: https://github.com/Certora/cvlr/compare/cvlr-v0.6.0...cvlr-v0.6.1
[0.6.0]: https://github.com/Certora/cvlr/compare/cvlr-v0.5.0...cvlr-v0.6.0
[0.5.0]: https://github.com/Certora/cvlr/compare/cvlr-v0.4.2...cvlr-v0.5.0
[0.4.2]: https://github.com/Certora/cvlr/compare/v0.4.1...cvlr-v0.4.2
[0.4.1]: https://github.com/Certora/cvlr/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/Certora/cvlr/compare/v0.3.2...v0.4.0
[0.3.2]: https://github.com/Certora/cvlr/releases/tag/v0.3.2