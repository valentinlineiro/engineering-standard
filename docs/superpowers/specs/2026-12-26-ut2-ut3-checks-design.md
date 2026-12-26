# UT-2 and UT-3 checks: design

## Intent
The gate stops a unit test that hides which case failed or that reaches the outside world. Checked rules go from 30 to 32.

## Approaches for UT-2
- **A. Any single expression.** 97 tests rewritten; a test over a list of inputs stays.
- **B. One call with nothing after it.** About 200 tests rewritten, and projections move to `test/kit/`.
- **C. One call and what reads its outcome, one case per test (chosen).**

## UT-2
Amended to:

> body shape: `expected`, then `result`, then one strict equality of both, and nothing else; `result` is one call of the code under test, or the test kit's standard error capture, followed only by what reads its outcome, so one case a test; `expected` depends on `result`; partial or asymmetric equality; any interaction assertion (that a call happened)

In Rust, for a test under `src/test/unit/`:

- The body is exactly `let expected`, `let result` and `assert_eq!` of the two names.
- The value of `result`, after taking off method calls, field reads, `?`, `.await`, indexing and `&`, is a call, a struct literal or a capitalised path (a unit struct).
- So a list, a tuple, a macro such as `vec!` or a local value at the root fails.

## UT-3
The measure stays. It is read as:

- **I/O:** a path listed in `adapters/rust/io-paths`: `std::fs`, `std::net`, `std::process::Command` and the clients of databases and containers.
- **Closure:** the unit that holds the test and every unit it names, by `use` or by a full path, and theirs in turn. A unit is a file.
- A path starts at the crate (`crate::`), at the package by its manifest name, or at `super::`. `crate::` in a test is `src/test/`.
- A unit test whose closure holds I/O fails, naming the unit that does it.

## What gates/ must change
- **Tests:** 97 of 279 unit tests have more statements than three. About 40 judge several cases and are split, each with its own title. Shared arrangement moves into functions of `test/kit/`.
- **I/O through the language adapter (138 tests):** `Language` becomes two contracts, `Parser` (facts) and `Formatter` (unformatted), with adapters `Rust` and `Rustfmt`.
- **I/O through git (10 tests):** what makes a read error leaves the unit that runs git.

## Where things live
`adapters/rust/` names the I/O paths and reads the test body and the paths a unit names; the domain judges. Both rules leave `pending-rules`, each with a fixture that fails and one that passes.

## Non-goals
Integration tests; LAY-3; a second language; following calls inside a unit.

## Gaps that stay
A function of `test/kit/` can loop over inputs behind one call. Paths are read as written, so an alias or a macro can hide I/O, and so can a `pub use` in a `mod.rs` whose child is not itself named.
