# Name and Mark Checks Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The gate stops SUP-1, TST-3, TST-8, NAME-1, NAME-2, NAME-4 and MAG-1 (15 checked rules to 22).

**Architecture:** The Rust adapter states what to capture as tree-sitter queries (data); `infrastructure/out/language` runs them into `Facts`; `domain/product` judges the facts. CLS-1, INT-1, PAR-1 and UT-4 follow in a second plan.

**Tech Stack:** Rust 2024, tree-sitter 0.27 (`Query`, `QueryCursor`, `StreamingIterator`), no new dependency.

**Spec:** `docs/superpowers/specs/2026-12-25-first-checks-design.md` (change 3); `constitution/code.md`, `constitution/tests.md`.

## Global Constraints

- Functions ≤20 lines, ≤1 parameter, no parameter mutation, no suppressions, units ≤200 lines.
- Each rule: a `gates/fixtures/<ID>.pass` and `.fail`, an integration test on each, and its id removed from `pending-rules`.
- What `gates/` violates is fixed in the same change; renames only, no behaviour change.
- Every finding names the path, the line and the offending text.

## Readings this plan fixes

- NAME-2: a suffix needs a word before it (`user_data` fails, `data` does not). A numbered series is two consecutive numbers on one stem in a unit (`a1`, `a2`; not `utf8`, `utf16`).
- NAME-4: judged on unit paths, declared modules and types, and the package name. Rust imposes no exempt name.
- MAG-1: production is `src/main`; `const`, `static`, enum discriminants and attributes are named; `x.0` is not a literal.
- TST-8: in Rust, `#[ignore]`, `todo!` and the words `todo` or `fixme` in a comment. `Iterator::skip` is not a test skip.
- SUP-1: `allow`, `expect` (also under `cfg_attr`), `rustfmt::skip`, `mutants::skip`, `coverage(off)`, `transmute`, and comments that silence a scanner.
- TST-3: a test a macro makes without a name has no title to judge.
- NAME-1: every declared name, lifetimes and type parameters included (the constitution names no exemption).

## Review Focus

- A name hidden in a macro body or a nested pattern (`let (a, (b, _)) = ..`): it is judged.
- A suppression written through `cfg_attr` or across lines: it fails.
- A number in an array type (`[u8; 32]`) or a range pattern: it fails outside a constant.
- A raw identifier (`r#tmp`): judged as `tmp`.
- A unit that does not parse: FMT-1 already fails it; these rules do not crash.

---

### Task 1: Names (NAME-1, NAME-2, NAME-4)

**Files:**
- Create: `adapters/rust/names.scm`, `gates/src/main/checks/infrastructure/out/language/names.rs`, `gates/src/main/checks/domain/product/naming.rs`, `gates/src/test/unit/checks/domain/product/naming.rs`, `gates/fixtures/NAME-{1,2,4}.{pass,fail}/`
- Modify: `domain/product/{facts,mod}.rs`, `infrastructure/out/language/syntax.rs`, `application/check_files.rs`, `test/it/checks/application/run_phase.rs`, `pending-rules`

**Interfaces:**
- Produces: `pub struct Name { pub text: String, pub line: usize, pub short: bool }` (`short`: a loop index or a parameter of a one-expression closure), `Facts::names: Vec<Name>`, `pub fn naming(units: &[Unit]) -> Report`.

- [ ] Failing tests: `shouldReportLetterWhenItIsBound`, `shouldPassIndexWhenItIsALoopOrShortLambda`, `shouldReportLetterWhenItIsALifetime`, `shouldReportNameWhenItIsBannedOrSuffixed`, `shouldReportSeriesWhenNumbersFollow`, `shouldReportUnitWhenItsPathHoldsUtil`, `shouldPassCommonStockWhenCommonDoesNotEndIt`, and the six fixture tests. Run `cargo test`: they fail.
- [ ] Implement the query, `Facts::names` and `naming`; fix `gates/`; run `cargo test` and the gate: pass.
- [ ] Commit `gate: check names`.

### Task 2: Marks and numbers (SUP-1, TST-8, MAG-1)

**Files:**
- Create: `adapters/rust/marks.scm`, `infrastructure/out/language/marks.rs`, `domain/product/marks.rs`, their unit test, `gates/fixtures/{SUP-1,TST-8,MAG-1}.{pass,fail}/`
- Modify: as task 1

**Interfaces:**
- Produces: `pub struct Mark { pub line: usize, pub text: String }`, `Facts::{suppressions, skips, literals}: Vec<Mark>`, `pub fn marks(units: &[Unit]) -> Report`.

- [ ] Failing tests: `shouldReportAllowWhenItIsUnderCfgAttr`, `shouldReportCastWhenItTransmutes`, `shouldReportSkipWhenATestIsIgnored`, `shouldPassSkipWhenItIsAnIteratorMethod`, `shouldReportNumberWhenItIsOutsideAConstant`, `shouldPassNumberWhenItIsATupleIndexOrZero`, and the fixture tests. Run: fail.
- [ ] Implement; fix `gates/`; run tests and gate: pass.
- [ ] Commit `gate: check suppressions, skips and literals`.

### Task 3: Titles (TST-3)

**Files:**
- Create: `domain/product/titles.rs`, its unit test, `gates/fixtures/TST-3.{pass,fail}/`
- Modify: as task 1

**Interfaces:**
- Consumes: `Facts::tests.titles`.
- Produces: `pub fn titles(units: &[Unit]) -> Report`.

- [ ] Failing tests: `shouldPassTitleWhenItIsShouldXWhenY`, `shouldReportTitleWhenItIsSnakeCase`, `shouldReportTitleWhenItLacksWhen`, `shouldPassTestWhenItHasNoName`, and the fixture tests. Run: fail.
- [ ] Implement; run tests and gate: pass.
- [ ] Commit `gate: check test titles`.
