# Exception checks (EXC-1 to EXC-3 with SEC-14) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `gate run` checks SEC-14, applies the `exceptions` file to findings and fails malformed, expired and unused lines.

**Architecture:** A finding gains a subject. After every group of checks has run, a pure domain step parses the lines of `exceptions`, removes the excepted findings and appends the EXC groups to what ran. SEC-14 comes first among excepted rules so the path works end to end.

**Tech Stack:** Rust 2024, git, the existing crates. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-25-first-checks-design.md`; rules in `constitution/exceptions.md` and `constitution/security.md`.

## Global Constraints

- The engineering constitution applies to the new code: layers, functions of at most 20 lines, one parameter, no comments that restate, files of at most 200 lines, no suppressions.
- Test titles match `shouldXWhenY`; unit test bodies are `expected`, `result`, one equality.
- A line is four tab separated fields: rule, subject, date `YYYY-MM-DD` or `-`, reason.
- A date is at most 180 days ahead (`Window::latest`); it has passed when lower than `Window::today`.
- The SEC-14 subject is `<path> <git blob id>`, one space, and its date is `-`.
- Verify with `cargo fmt --check`, `cargo clippy --locked -- -D warnings`, `cargo test --locked`, all from `gates/`.

## Review Focus

1. A line naming a rule that has no check yet: not-assessed, never pass.
2. No `exceptions` file, or an empty one: every EXC rule passes.
3. Windows line endings and a trailing newline in `exceptions`: read as the same lines.
4. An empty tracked file and a tracked symlink: not reported by SEC-14.
5. Two identical lines: the second is unused (EXC-3).

---

### Task 1: SEC-14 reports files that are not text

**Files:**
- Modify: `gates/src/main/checks/domain/shared/report.rs`
- Create: `gates/src/main/checks/domain/contents/mod.rs`
- Modify: `gates/src/main/checks/domain/mod.rs`, `application/repository.rs`, `application/run_phase.rs`, `infrastructure/out/persistence/mod.rs`
- Test: `gates/src/test/unit/checks/domain/contents.rs`, `gates/src/test/doubles/repository.rs`

**Interfaces:**
- Produces: `Violation { rule, path, message, subject: String }` (`Finding::under` sets it empty); `struct Tracked { path: String, blob: String, bytes: Vec<u8> }`; `fn binaries(files: &[Tracked]) -> Report` with violations of `"SEC-14"`, message `not text`, subject `"<path> <blob>"`; `Repository::tracked(&self) -> Result<Vec<Tracked>, ReadError>`.

- [ ] **Step 1: Write failing tests** in `contents.rs`: `shouldReportFileWhenItHoldsANulByte`, `shouldReportFileWhenItIsNotUtf8`, `shouldReportNothingWhenFileIsEmpty`, `shouldReportNothingWhenFileIsAPng` (bytes `\x89PNG\r\n\x1a\n` then a NUL), `shouldReportNothingWhenPathIsAFixture`, `shouldNameTheBlobWhenFileIsReported` (expected subject `"a.bin 0123"`).
- [ ] **Step 2:** Run `cargo test --locked` — FAIL, `binaries` not found.
- [ ] **Step 3: Implement.** Text is valid UTF-8 without NUL. Media is told by magic bytes: PNG, JPEG, GIF, WEBP, ICO, TTF, OTF, WOFF, WOFF2, OGG, FLAC, MP3, WAV, MP4. Magic values are named constants. `GitRepository::tracked` lists `git ls-files -s -z`, skips modes `120000` and `160000`, reads each file's bytes. `RunPhase::ran` adds `Ran { rules: &["SEC-14"], .. }`.
- [ ] **Step 4:** Run the three verification commands — PASS.
- [ ] **Step 5:** Commit `feat(gate): check SEC-14, no binary files`.

### Task 2: Lines of `exceptions` and EXC-1, EXC-2

**Files:**
- Create: `gates/src/main/checks/domain/exception/mod.rs` (lines and their faults), `domain/exception/policy.rs`
- Test: `gates/src/test/unit/checks/domain/exception.rs`

**Interfaces:**
- Consumes: `Window`, `is_date`, `Violation`.
- Produces: `struct Line<'a> { number: usize, rule: &'a str, subject: &'a str, date: &'a str }`; `enum Policy { NoDate }`; `fn policy(rule: &str) -> Option<Policy>` returning `NoDate` for `SEC-14` only; `struct Register { lines: Vec<String>, checked: Vec<&'static str> }`; `fn malformed(register, window) -> Report` (EXC-1), `fn expired(register, window) -> Report` (EXC-2), `fn unassessed(register) -> Option<ReadError>`.

Violations use path `exceptions` and message `line <n>: <what>`.

- [ ] **Step 1: Write failing tests**, one per message: `not four fields`, `no reason`, `the date is not YYYY-MM-DD or -`, `more than 180 days ahead`, `accepts no exception` (a checked rule with no policy, `CTL-1`), `takes no date` (SEC-14 with a date), `has passed` (EXC-2, date `2026-12-31` against `FixedClock`); plus `shouldReportNothingWhenDateIsToday`, `shouldReportNothingWhenFileIsEmpty`, and `shouldNotAssessWhenRuleOfLineHasNoCheck` expecting `line 1: CAP-1 has no check yet`.
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3: Implement** the signatures above. Blank lines are skipped, a trailing `\r` trimmed.
- [ ] **Step 4:** Verify — PASS.
- [ ] **Step 5:** Commit `feat(gate): judge the lines of exceptions`.

### Task 3: Apply exceptions and EXC-3

**Files:**
- Create: `gates/src/main/checks/domain/exception/apply.rs`
- Modify: `application/repository.rs`, `application/run_phase.rs`, `infrastructure/out/persistence/mod.rs`
- Test: `gates/src/test/unit/checks/domain/exception.rs`, `checks/application/run_phase.rs`

**Interfaces:**
- Consumes: Task 2's `Register`, `malformed`, `expired`, `unassessed`.
- Produces: `Repository::exceptions(&self) -> Result<Vec<String>, ReadError>` (empty when the file is not tracked); `fn applied(register: Register, ran: Vec<Ran>, window: &Window) -> Vec<Ran>`, grouped into one argument as the code already does with tuples.

- [ ] **Step 1: Write failing tests:** `shouldDropFindingWhenLineNamesItsRuleAndSubject`, `shouldKeepFindingWhenLineIsExpired`, `shouldKeepFindingWhenSubjectDiffers`, `shouldReportUnusedLineWhenNoFindingMatches`, `shouldReportSecondLineWhenTwoAreIdentical`, `shouldNotReportUnusedWhenItsRuleCouldNotRun`, `shouldFailExc1WhenLineIsMalformed`.
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3: Implement.** A line excepts a finding when rule and subject are equal and it is neither malformed nor expired. EXC-3 (`excepts nothing`) covers only well formed, unexpired lines whose rule ran. An unreadable `exceptions` makes EXC-1, EXC-2 and EXC-3 not-assessed. `RunPhase::run` calls `applied` between `ran` and `assess`.
- [ ] **Step 4:** Verify — PASS.
- [ ] **Step 5:** Commit `feat(gate): apply exceptions and fail unused lines`.

### Task 4: Fixtures and the pending list

**Files:**
- Create: `gates/fixtures/{SEC-14,EXC-1,EXC-2,EXC-3}.{pass,fail}/`
- Modify: `gates/src/test/it/checks/infrastructure/out/persistence.rs`, `pending-rules`, the spec

**Interfaces:**
- Consumes: `GitRepository::{tracked, exceptions}`, `binaries`, `applied`, `FixedClock`.

- [ ] **Step 1: Write failing tests** `shouldFail<Rule>WhenFixtureIs<Rule>Fail` and `shouldFailNoRuleWhenFixtureIs<Rule>Pass`, building the same `Ran` list from a fixture root.
- [ ] **Step 2:** Run — FAIL, fixtures missing.
- [ ] **Step 3:** Create the fixtures. `SEC-14.fail` holds `a.bin` (bytes `00 01`); `SEC-14.pass` holds a PNG header and text. `EXC-2.fail` dates a line `2000-01-01`. `EXC-1.pass` and `EXC-3.pass` except `a.bin` with the id `git hash-object` prints.
- [ ] **Step 4:** Remove `EXC-1`, `EXC-2`, `EXC-3` and `SEC-14` from `pending-rules`.
- [ ] **Step 5:** Add to the spec that the first change holds SEC-14, and that EXC-2 and EXC-3 also stop repairs until the gate can read change records.
- [ ] **Step 6:** Verify, commit, then `cargo run -q -- run --phase pr --base main` — exit 0, `pass` for the four rules.
