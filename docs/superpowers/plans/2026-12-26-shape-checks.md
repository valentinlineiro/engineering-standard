# Shape Checks Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The gate stops CLS-1, INT-1, PAR-1 and UT-4 (22 checked rules to 26).

**Architecture:** The Rust adapter captures declarations as tree-sitter queries (data); `infrastructure/out/language` turns them into facts, macro bodies included; `domain/product` judges them across the product.

**Tech Stack:** Rust 2024, tree-sitter 0.27, no new dependency.

**Spec:** `docs/superpowers/specs/2026-12-25-first-checks-design.md` (change 3); `constitution/code.md`, `constitution/tests.md`.

## Global Constraints

- Functions ≤20 lines, ≤1 parameter, no parameter mutation, no suppressions, units ≤200 lines.
- Each rule: a `gates/fixtures/<ID>.pass` and `.fail`, an integration test on each, and its id removed from `pending-rules`.
- What `gates/` violates is fixed in the same change; no behaviour change.
- Every finding names the path, the line and the offending text.

## Readings this plan fixes

**CLS-1**
- A class is a `struct`, `enum` or `union` with all its `impl` blocks.
- An `impl` counts for the type of that name in its own unit; else for the only one in the product; else on its own.
- Public methods: inherent `pub` of any reach, and every method of a trait `impl`.
- Lines: the declaration plus its `impl` blocks. Instance fields: of a struct, a union or one enum variant.

**INT-1**
- An interface is a `trait`; methods with a default body count, associated types and constants do not.

**PAR-1**
- Boolean: `bool`, also behind `&` or inside `Option`.
- Optional: a parameter of type `Option<..>`, also behind `&`. Variadic: `...`. Rust has no defaults.
- Sole inline object: the only parameter besides the receiver is a tuple, written out, behind an alias, or as a tuple struct of two or more fields. An object is a `struct` with named fields.
- Mutation: a parameter typed `&mut` or bound `mut`. The receiver (`self`) is not a parameter.
- Exempt: a method in an `impl` of a trait that the product does not declare.
- A closure is judged only on the types it writes.
- The layer of the named type is left to ARC-1, which checks dependency direction.

**UT-4**
- Judged under `src/test/unit`, the level the constitution puts it under.
- Control flow: `if`, `match`, `for`, `while`, `loop` and `let .. else` inside a test body. `?` and iterator calls are not.
- Mutable state: `static mut`, `thread_local!`, and a `static` of a cell, lock, once or atomic type.
- Rust has no test inheritance.

## Review Focus

- A declaration written inside a macro body: it is judged.
- Two types with one name in different modules: their `impl` blocks do not add up.
- `impl<Value> Trait for path::Type<Value>`: it counts for `Type`.
- A trait with a long path (`impl std::fmt::Display for X`): exempt as external.
- `if` in a closure inside a test body: it fails.

---

### Task 1: Types and interfaces (CLS-1, INT-1)

**Files:**
- Create: `adapters/rust/shapes.scm`, `infrastructure/out/language/shapes.rs`, `domain/product/shapes.rs`, `test/unit/checks/domain/product/shapes.rs`, `gates/fixtures/{CLS-1,INT-1}.{pass,fail}/`
- Modify: `domain/product/{facts,mod}.rs` and their readers, `application/{check_files,run_phase}.rs`, `domain/coverage/assess.rs`, `domain/exception/mod.rs`, `test/it/checks/application/run_phase.rs`, `pending-rules`

**Interfaces:**
- Produces: `Facts { declared: Declared, marks: Marks, shape: Shape, tests: Tests }`, four fields each at most: `Declared { names, parts, interfaces, parameters }`, `Marks { suppressions, skips, literals, logic }`, `Shape { declares_only, silences_formatter, broken, pulls }`, `Tests { titles, cases, aliased, documented }`.
- Produces: `Part { name: String, line: usize, declares: bool, weight: Weight }`, `Weight { fields, methods, lines: usize }`, `Interface { name: String, line: usize, methods: usize }`, `pub fn shapes(units: &[Unit]) -> Report`.

- [ ] Regroup `Facts` as above and split the other structs of `gates/` with more than 4 fields (`Sources`, both `Line`); `cargo test` stays green. Commit `gate: keep every type within four fields`.
- [ ] Failing tests: `shouldReportTypeWhenItHasFiveFields`, `shouldReportTypeWhenItsImplsAddSixPublicMethods`, `shouldReportTypeWhenItPassesAHundredLines`, `shouldPassTypeWhenANamesakeHoldsTheImpl`, `shouldReportInterfaceWhenItHasSixMethods`, and the four fixture tests. Run `cargo test`: they fail.
- [ ] Implement; fix `gates/`; run tests and gate: pass. Commit `gate: check types and interfaces`.

### Task 2: Parameters (PAR-1)

**Files:**
- Create: `adapters/rust/parameters.scm`, `infrastructure/out/language/parameters.rs`, `domain/product/parameters.rs`, its unit test, `gates/fixtures/PAR-1.{pass,fail}/`
- Modify: `application/check_files.rs`, the integration tests, `pending-rules`, and every signature in `gates/` with an inline tuple or an `Option` (over 80)

**Interfaces:**
- Consumes: `Declared::{parameters, interfaces}`.
- Produces: `Parameter { line: usize, text: String, fault: Fault, imposed: Option<String> }` (`imposed`: the trait of the enclosing `impl`), `enum Fault { Boolean, Optional, Variadic, Inline, Mutated }`, `pub fn parameters(units: &[Unit]) -> Report`; `Declared::aliases` is not needed: the adapter marks a tuple alias or tuple struct as a `Part` with `tuple: bool`, and `parameters` looks the parameter's type name up in the product.

- [ ] Failing tests: `shouldReportParameterWhenItIsBoolean`, `shouldReportParameterWhenItIsOptional`, `shouldReportParameterWhenItIsAnInlineTuple`, `shouldReportParameterWhenItIsAnAliasOfATuple`, `shouldReportParameterWhenItIsMutable`, `shouldPassReceiverWhenItIsMutable`, `shouldPassParameterWhenAnExternalTraitImposesIt`, and the fixture tests. Run: fail.
- [ ] Implement; make each tuple in `gates/` a `struct` with named fields beside its function; run tests and gate: pass. Commit `gate: check parameters`.

### Task 3: Unit test logic (UT-4)

**Files:**
- Create: `adapters/rust/logic.scm`, `infrastructure/out/language/logic.rs`, `gates/fixtures/UT-4.{pass,fail}/`
- Modify: `domain/product/marks.rs`, its unit test, the integration tests, `pending-rules`

**Interfaces:**
- Consumes: `Marks::logic: Vec<Mark>`, filled with control flow in test bodies and module-level mutable state.

- [ ] Failing tests: `shouldReportFlowWhenAUnitTestLoops`, `shouldReportStateWhenAUnitTestHoldsIt`, `shouldPassFlowWhenItIsAnIntegrationTest`, `shouldPassFlowWhenItIsOutsideATestBody`, and the fixture tests. Run: fail.
- [ ] Implement; fix `gates/`; run tests and gate: pass. Commit `gate: check unit test logic`.
