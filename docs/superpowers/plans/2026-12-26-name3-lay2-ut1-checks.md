# NAME-3, LAY-2 and UT-1 checks Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The gate judges NAME-3, LAY-2 and UT-1 on every product; checked rules go from 27 to 30.

**Architecture:** The Rust adapter returns, per unit, what it declares and passes around (`Wiring`); three domain checks judge it. NAME-3 needs only the names already returned.

**Tech Stack:** Rust 2024, tree-sitter 0.27, tree-sitter-rust 0.24. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-26-name3-lay2-ut1-checks-design.md`

## Global Constraints

- CC-1, CLS-1, PAR-1: functions ≤ 20 lines, complexity ≤ 10, nesting ≤ 2, ≤ 1 parameter, types ≤ 4 fields; units ≤ 200 lines.
- No suppression, no parameter mutation; test titles `shouldXWhenY`; body `expected`, `result`, one `assert_eq!`, no other `let`.
- Contracts and names are matched by name, within one product.
- Gate: `cd gates && cargo run -q -- run --phase pr --base main`, after `git add`.

## Review Focus

- A tag followed by digits (`p99`, `n2`): passes.
- A constant in capitals (`N_ROWS`): passes; tags are matched as written.
- A contract-only unit with a `struct` and an `enum` beside its trait: passes.
- A unit test of an adapter that builds and calls it (`Rust::new(root).facts(..)`): passes.
- A trait in `infrastructure/` without `pub`: passes; `pub(super)` fails.

---

### Task 1: NAME-3

**Files:**
- Create: `gates/src/main/checks/domain/product/encoding.rs`, `gates/src/test/unit/checks/domain/product/encoding.rs`, `gates/fixtures/NAME-3.{pass,fail}/{Cargo.toml,src/main/main.rs}`
- Modify: `domain/product/mod.rs`, `application/check_files.rs`, `constitution/code.md` (NAME-3 row), `pending-rules`, the two test `mod.rs`

**Interfaces:**
- Produces: `pub fn encoding(products: &Products) -> Report`, violations under `NAME-3`, message ``line {n}: `{name}` encodes its type``.

- [ ] **Step 1: Failing tests.** `shouldReportNameWhenItEncodesItsType`: each of `trait IRepository {}`, `fn set() { let m_count = 0; }`, `strName`, `bDone`, `n_rows`, `p_value` (as `let` bindings) gives one violation. `shouldPassNameWhenItEncodesNothing`: `trait Iterator {}`, `trait IOSource {}`, `struct IPhone;`, bindings `str`, `n`, `name_str`, `p99`, `number`, `const N_ROWS: u8 = 0;` give none.
- [ ] **Step 2:** `cargo test --test unit encoding` fails: no `encoding`.
- [ ] **Step 3: Implement.** Interfaces come from `declared.interfaces`: `I`, uppercase, lowercase. Every other name whose role is not `Grouping`: after leading `_`, `m_`, or one of `TAGS = [arr, b, bln, dw, lp, lpsz, n, p, str, sz]` followed by `_` and a letter, or by an uppercase letter. Add a `NAMES_ENCODED` group in `check_files`.
- [ ] **Step 4:** tests pass. Amend the rule row with the spec's text, drop `NAME-3` from `pending-rules`, add the fixtures.
- [ ] **Step 5: Commit** `gate: check NAME-3`.

### Task 2: the adapter reads the wiring

**Files:**
- Create: `adapters/rust/wiring.scm`, `infrastructure/out/language/wiring.rs`, `domain/product/wiring.rs`, `test/unit/checks/infrastructure/out/language/wiring.rs`
- Modify: `domain/product/facts.rs`, `shapes.rs` and `shapes` tests (the move), `language/syntax.rs`

**Interfaces:**
- Produces (CLS-1 caps fields, so `parts` and `interfaces` move together):

```rust
pub struct Declared { pub names: Vec<Name>, pub types: Types, pub parameters: Vec<Parameter>, pub wiring: Wiring }
pub struct Types { pub parts: Vec<Part>, pub interfaces: Vec<Interface> }
pub struct Wiring { pub offered: Offered, pub implementations: Vec<Implementation>, pub passed: Vec<Mark>, pub tests: Vec<Uses> }
pub struct Offered { pub contracts: Vec<Mark>, pub exports: Vec<String>, pub bodies: Vec<usize> }
pub struct Implementation { pub contract: String, pub adapter: String, pub line: usize }
pub struct Uses { pub title: String, pub named: Vec<String> }
```

`contracts`: line and name of each trait with `pub`, and of each `pub` struct, enum or alias with a `fn` or `dyn Fn*` type inside. `exports`: top-level types and functions. `bodies`: line of each `fn` with a body. `passed`: each identifier inside a call's arguments, and inside the value of a `let` whose name is then an argument. `tests`: the identifiers of each test function's body.

- [ ] **Step 1: Failing tests**, one per field, with a `pub` and a private trait, `pub(super) struct Held { judge: fn() }`, `impl a::Changes for X`, `use_case(Box::new(Git::new()))`, `let a = Git; use_case(a)`, and one `#[test]` body.
- [ ] **Step 2:** fail: `Wiring` unknown.
- [ ] **Step 3: Implement.** Query for the items; walk `arguments` nodes for `passed`, through the fragments so macros are read.
- [ ] **Step 4:** `cargo test` passes.
- [ ] **Step 5: Commit** `gate: read what a unit declares and passes`.

### Task 3: LAY-2

**Files:**
- Create: `domain/product/contracts.rs` and its test, `gates/fixtures/LAY-2.{pass,fail}`
- Modify: `domain/product/mod.rs`, `check_files.rs`, `pending-rules`

**Interfaces:**
- Consumes: `Wiring.offered`, `Wiring.implementations`, `Unit::name()`.
- Produces: `pub fn contracts(units: &[Unit]) -> Report` under `LAY-2`.

- [ ] **Step 1: Failing tests.** `shouldReportContractWhenItStandsOutsideTheCore` (`src/main/a/infrastructure/out/b/c.rs`, `src/main/composition/a/c.rs`, `src/main/shared/c.rs`); `shouldReportContractWhenInfrastructureImplementsIt` (declared under `domain/`); `shouldReportBodyWhenTheUnitHoldsAContract` (free function, method, default method under `application/`); `shouldPassContractWhenItIsPrivateOrInTheCore`.
- [ ] **Step 2:** fail: no `contracts`.
- [ ] **Step 3: Implement.** Only `src/main/` units. Core is `src/main/<module>/{domain,application}/`.
- [ ] **Step 4:** pass; fixtures, `pending-rules`.
- [ ] **Step 5: Commit** `gate: check LAY-2`.

### Task 4: UT-1

**Files:**
- Create: `domain/product/isolation.rs` and its test, `gates/fixtures/UT-1.{pass,fail}`
- Modify: `domain/product/mod.rs`, `check_files.rs`, `pending-rules`, `test/unit/checks/application/run_phase.rs`

**Interfaces:**
- Consumes: `Wiring`, `tests.titles`.
- Produces: `pub fn isolation(units: &[Unit]) -> Report` under `UT-1`.

- [ ] **Step 1: Failing tests.** `shouldReportAdapterWhenItIsAnArgumentOfAUnitTest` (directly and through a `let`); `shouldPassAdapterWhenItIsAFakeOrOnlyCalled`; `shouldReportDoubleWhenItIsImplementedOutsideDoubles`; `shouldReportTestWhenItDoesNotCallItsUseCase` (mirror of `application/a.rs` whose test calls only a local function).
- [ ] **Step 2:** fail: no `isolation`.
- [ ] **Step 3: Implement.** Application contracts: traits under `application/`. Adapters: their implementers in `src/main/` outside `fakes/`. A use-case unit is a mirrored unit under `application/` with no contract.
- [ ] **Step 4:** pass; fixtures, `pending-rules`.
- [ ] **Step 5:** run the gate; it reports the two `run_phase` tests. Make each build and call `RunPhase` itself, keeping the shared `Sources` in a function that returns the use case's argument. Gate passes.
- [ ] **Step 6: Commit** `gate: check UT-1`.
