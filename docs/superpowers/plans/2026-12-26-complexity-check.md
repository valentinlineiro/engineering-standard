# CC-1 check Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The gate fails the run on any break of CC-1, its own code included.

**Architecture:** The Rust adapter returns each unit's functions and tokens. Two domain checks judge them under `CC-1`: `complexity` and `duplication`.

**Tech Stack:** Rust, tree-sitter 0.27, no new dependency.

**Spec:** `docs/superpowers/specs/2026-12-26-complexity-check-design.md`

## Global Constraints

- Limits: 20 lines, complexity 10, nesting 2, 1 parameter, duplication at 100 tokens.
- `gates/` obeys them itself: functions 20 lines or less, 1 parameter at most (closures too), no parameter mutation, no suppressions, units 200 lines or less. An object with its own entity is a struct.
- No helpers, utils or units without one purpose.
- Test names `should..When..`; strict equality on `expected` and `result`.
- Commit messages end with the two attribution lines of the session.
- Gate: `cd gates && cargo run -q -- run --phase pr --base main`, after `git add`.

## Review Focus

- A closure or function inside a macro call inside another: counted once, against the innermost function.
- A closure given to a repo function that shares its name with a library method (`map`): judged, not exempt.
- Two copies that overlap (a long table of equal rows): reported once per pair of runs, never one finding per token.
- A source that does not parse: no panic; other checks already report it.
- `async`, `unsafe`, `const` and `extern` functions, and trait methods with no body: measured as any other.

---

### Task 1: Functions

**Files:**
- Create: `adapters/rust/measures.scm`, `gates/src/main/checks/domain/product/measured.rs`, `gates/src/main/checks/infrastructure/out/language/measures.rs`
- Modify: `domain/product/{facts.rs,mod.rs}`, `language/{mod.rs,syntax.rs}`
- Test: `gates/src/test/unit/checks/infrastructure/out/language/measures.rs`

**Interfaces:**
- Produces, in `measured.rs`:
  - `pub struct Measured { pub functions: Vec<Function>, pub tokens: Vec<Token> }`, field `Facts::measured`
  - `pub struct Function { pub line: usize, pub name: Option<String>, pub size: Size, pub imposer: Option<Imposer> }`
  - `pub struct Size { pub lines: usize, pub complexity: usize, pub nesting: usize, pub parameters: usize }`
  - `pub enum Imposer { Trait(String), Callee(String) }`
  - `pub struct Token { pub text: String, pub line: usize }`
- `measures.rs`: `pub(super) fn functions(fragments: &[Fragment]) -> Result<Vec<Function>, ReadError>`

**Rules of measure** (from the spec):
- Functions: `function_item`, `function_signature_item`, `closure_expression`. `name` is `None` for a closure.
- `lines` = last row - first row + 1.
- `complexity` = 1 + decisions whose innermost function is this one: `if_expression`, `while_expression`, `for_expression`, `loop_expression`, each `match_arm` after the first of its `match`, each match guard, a `let` with `else`, each `&&` and `||` (those of a `let_chain` too).
- `nesting` = greatest number of `if`, `match` and loop nodes around one another within the innermost *named* function; an `if` that is the child of an `else_clause` adds none. Closures report 0.
- `parameters`: `parameter` and `variadic_parameter` of a function, the typed receiver `self: ..` left out; for a closure, every parameter between the bars, `_` included.
- `imposer`: `Trait(name)` for a method of `impl name for ..`; `Callee(name)` for a closure that is a direct argument of a call, `name` being the last segment of what is called.
- Attribute a decision or a construct to a function by byte position (`Fragment::at.byte` + node offset), so what macro calls hold counts too.

- [ ] **Step 1: Write the failing tests.** A test helper `sizes(text) -> Vec<(usize, usize, usize, usize)>` (lines, complexity, nesting, parameters) through `Rust::facts`. Cases, one `shouldMeasure..When..` test each:
  - three-line `fn a(x: u8) {..}` with a comment line and a blank line in the body: lines count both
  - `if a && b {} else if c || d {}` → complexity 5, nesting 1
  - `match x { 1 => {}, 2 if y => {}, _ => {} }` → complexity 4
  - `for { if { match {} } }` → nesting 3
  - `let Some(x) = y else { return };` → complexity 2
  - `?` three times → complexity 1
  - `fn a() { let f = |x| if x { 1 } else { 2 }; }` → function complexity 1, closure complexity 2, function nesting 1
  - `&self, x` → parameters 1; `self: Box<Self>, x` → 1; `|a, _|` → 2
  - `vec![if a { 1 } else { 2 }]` inside a function → complexity 2
  - `impl Display for A { fn fmt(..) }` → `Trait("Display")`; `v.sort_by(|a, b| ..)` → `Callee("sort_by")`; `let f = |a, b| ..` → `None`
- [ ] **Step 2: Run** `cargo test -q --test unit measures`. Expected: compile failure, `Measured` not found.
- [ ] **Step 3: Implement** the types, the query and `functions`; fill `Facts::measured` in `syntax.rs`.
- [ ] **Step 4: Run** the same command. Expected: all pass.
- [ ] **Step 5: Commit** `gate: measure functions of Rust sources`.

### Task 2: The complexity check

**Files:**
- Create: `gates/src/main/checks/domain/product/complexity.rs`, `gates/src/test/unit/checks/domain/product/complexity.rs`
- Modify: `domain/product/mod.rs`

**Interfaces:**
- Produces: `pub fn complexity(units: &[Unit]) -> Report`; rule `CC-1`; messages `line N: <what>` with `is L lines`, `has complexity C`, `nests D deep`, `takes P parameters`, one finding per broken limit.

Exempt from the parameter limit only: `Trait(t)` when no unit of the same product declares an interface `t`; `Callee(c)` when no function of the same product is named `c`.

- [ ] **Step 1: Failing tests** with `product(..)`: a function of 20 lines passes and 21 fails; complexity 10/11; nesting 2/3; parameters 1/2; `sort_by(|a, b|)` passes; the same closure given to a repo `fn sort_by` fails; `fmt::Display` with two parameters passes; a repo trait's impl with two parameters fails; a function in `src/test` is judged.
- [ ] **Step 2: Run** `cargo test -q --test unit complexity`. Expected: compile failure, `complexity` not found.
- [ ] **Step 3: Implement**, limits as named constants.
- [ ] **Step 4: Run** again. Expected: all pass.
- [ ] **Step 5: Commit** `gate: judge function limits of CC-1`.

### Task 3: Duplication

**Files:**
- Create: `language/tokens.rs`, `domain/product/duplication.rs`, their unit tests
- Modify: `language/{mod.rs,syntax.rs}`, `domain/product/mod.rs`

**Interfaces:**
- `tokens.rs`: `pub(super) fn tokens(root: Source<'_>) -> Vec<Token>`: the leaves of the source's tree, comments left out; `string_literal`, `raw_string_literal`, `char_literal` are one token `"`; `integer_literal`, `float_literal` one token `0`.
- `duplication.rs`: `pub fn duplication(units: &[Unit]) -> Report`; message `line N: T tokens repeat <path> line M`, filed on the later copy.

Algorithm: walk units in path order, positions in order; index every window of 100 token texts by its first position. On a window seen before at a non-overlapping position, extend while equal and still not overlapping, report once, and resume after the run.

- [ ] **Step 1: Failing tests:** 99 equal tokens twice pass; 100 fail with one finding; the same with other string and number values fails; with other names passes; with other comments and layout fails; across two units names both places; a run of equal table rows 400 tokens long gives a bounded number of findings (at most 2).
- [ ] **Step 2: Run** `cargo test -q --test unit duplication`. Expected: compile failure.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** again. Expected: all pass.
- [ ] **Step 5: Commit** `gate: find duplicated code for CC-1`.

### Task 4: Wire CC-1 and make gates/ obey it

**Files:**
- Create: `gates/fixtures/CC-1.{pass,fail}/`
- Modify: `application/check_files.rs`, `src/test/it/checks/application/check_files.rs`, `pending-rules`, `constitution/code.md` (the CC-1 row, text from the spec, limit 0), and every file the check reports.

- [ ] **Step 1: Failing tests** `shouldPassCc1WhenFixtureIsCc1Pass` and `shouldFailCc1WhenFixtureIsCc1Fail`, fixtures as `PAR-1`'s.
- [ ] **Step 2: Run** `cargo test -q --test it Cc1`. Expected: FAIL, status is pending.
- [ ] **Step 3: Implement:** one group `rules: &["CC-1"]` whose judge joins `complexity` and `duplication`; drop `CC-1` from `pending-rules`; amend the rule row.
- [ ] **Step 4: Run** the gate and fix every finding by restructuring, never by loosening a limit or an exemption. Known: `domain/exception/mod.rs:39,59`, the test `checked` in `change/immutable.rs`, the fold closure in `it/.../persistence/mod.rs`, `placement.rs:117`, the media table in `contents/mod.rs`. A finding that looks wrong is a fault of the check: fix it with a test that fails first.
- [ ] **Step 5: Verify:** `cargo fmt --check && cargo clippy --locked -q -- -D warnings && cargo test --locked -q` pass; gate reports 0 fail, 0 not-assessed.
- [ ] **Step 6: Commit** `gate: check CC-1`.
