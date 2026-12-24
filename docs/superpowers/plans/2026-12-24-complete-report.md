# Complete gate report Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `gate run` reports every rule of a phase, and dated pending rules do not block.

**Architecture:** One use case, `RunPhase`, reads the rules and the pending list from git, runs the existing checks, and a pure domain function turns both into one status per rule. The CLI prints it and picks the exit code.

**Tech Stack:** Rust 2024, `git`, `time` (new, infrastructure only: today's date and date arithmetic, which std lacks).

**Spec:** [agent loop and complete gate report](../specs/2026-12-24-agent-loop-design.md), section "Complete gate report".

## Global Constraints

- The code meets `constitution/code.md` and `tests.md` by hand: one parameter (tuple or named struct), functions of 20 lines, files of 200, no branching on own enums in domain or application, test names `shouldXWhenY`, test bodies `expected`, `result`, one `assert_eq!`.
- Statuses: `pass`, `fail`, `not-assessed`, `pending`, `escalate`. Exit 1 if any `fail`, else 2 if any `not-assessed`, else 0.
- Phases: `hook`, `pr`, `rc`, `release`, `ship`, `nightly`; only `pr` includes `hook`.
- Line: `<status> <rule> <class> <phase> <detail>`. Last line: `N pass, N fail, N escalate, N pending, N not-assessed`.
- `pending-rules` line: `<ID> <YYYY-MM-DD>`; `#` comments. An entry expires the day after its date. New dates are at most 180 days ahead.
- Tests run with `cargo test --manifest-path gates/Cargo.toml --locked`.

## Review Focus

- A repository with no rule tables: `not-assessed`, never a clean run (Task 2).
- A malformed or repeated `pending-rules` line: exit 2 (Task 2).
- A change that moves a rule to a later phase: still reported in `pr` (Task 3).
- A change that deletes a rule: `escalate`, not silence (Task 3).
- An entry dated today is `pending`; dated yesterday it is `fail` (Task 3).

---

### Task 1: Rename module `docs` to `checks`

The module will hold every rule, not only documentation.

**Files:** `gates/src/{main,test}/**/docs/` to `checks/`, and their `use` paths.

- [ ] **Step 1:** `git mv` the `docs` folders under `main`, `test/unit`, `test/it` and `composition` to `checks`; replace `docs::` and `mod docs` accordingly. Leave the CLI word `docs` and document paths as they are.
- [ ] **Step 2:** Run the tests. Expected: all pass, same count as before.
- [ ] **Step 3:** Commit `gates: rename the docs module to checks`.

### Task 2: Read the rules and the pending list

**Files** (under `gates/src/`):
- Create: `main/checks/domain/coverage/mod.rs`, `main/checks/application/rulebook.rs`, `main/checks/infrastructure/out/persistence/standard.rs`, `.../persistence/tables.rs`
- Test: `test/unit/checks/infrastructure/tables.rs`, `test/it/checks/infrastructure/out/persistence/standard.rs`

**Interfaces, produced:**

```rust
pub struct Rule { pub id: String, pub class: String, pub phase: String }
pub struct Entry { pub id: String, pub until: String }
pub struct Book { pub rules: Vec<Rule>, pub base_rules: Vec<Rule>,
    pub pending: Vec<Entry>, pub base_pending: Option<Vec<Entry>> }
pub struct Asked { pub phase: String, pub base: Option<String> }
pub trait Rulebook { fn book(&self, asked: &Asked) -> Result<Book, ReadError>; }

pub fn rules(text: &str) -> Result<Vec<Rule>, ReadError>;   // tables.rs
pub fn entries(text: &str) -> Result<Vec<Entry>, ReadError>; // tables.rs
pub struct GitStandard; // new(root: PathBuf), implements Rulebook
```

`rules` reads each table whose header starts `id | class | phase`. `GitStandard` reads every `constitution/*.md` and `pending-rules` at `HEAD`, and at the merge base when `base` is given.

- [ ] **Step 1: Write the failing tests**
  - `shouldReadThreeColumnsWhenTableListsRules`: one row `| ARC-1 | A | hook | m | 0 |` gives one `Rule`.
  - `shouldIgnoreTableWhenHeaderHasNoPhase`: header `| file | standard |` gives an empty list.
  - `shouldFailWhenPhaseIsUnknown`, `shouldFailWhenDateIsMalformed` (`DOC-4 2027-6-1`), `shouldFailWhenEntryIsRepeated`: each gives `Err`.
  - `shouldFailWhenRepositoryHasNoRules` (it): a history without rule tables gives `Err`.
  - `shouldReadBaseAndHeadWhenBaseIsGiven` (it): new fixture `gates/fixtures/PENDING.pass/{before,after}` with two rules and a list that loses one entry.
- [ ] **Step 2:** Run the tests. Expected: FAIL, unresolved names.
- [ ] **Step 3:** Implement the signatures above; a repeated rule id is also an `Err`. Reuse `Git` and `normalized` from `git.rs`; refuse a base starting with `-`.
- [ ] **Step 4:** Run the tests. Expected: PASS.
- [ ] **Step 5:** Commit `gates: read the rules and the pending list`.

### Task 3: One status per rule

**Files:** Create `main/checks/domain/coverage/assess.rs` and `pending.rs`; Test `test/unit/checks/domain/coverage/`.

**Interfaces, consumes** Task 2. **Produces:**

```rust
pub struct Window { pub today: String, pub latest: String }
pub struct Ran { pub rules: &'static [&'static str],
    pub outcome: Result<Report, ReadError> }
pub struct Evidence { pub phase: String, pub book: Book,
    pub ran: Vec<Ran>, pub window: Window }
pub enum Status { Pass, Fail, Escalate, Pending, NotAssessed }
pub struct Line { pub status: Status, pub rule: String,
    pub class: String, pub phase: String, pub detail: String }
pub fn assess(evidence: Evidence) -> Vec<Line>;
```

A rule is selected when its phase, on the change or on the base, is covered. A rule has a check when its id is in any `Ran`, failed or not.

| condition | status and detail |
|---|---|
| deleted by the change | `escalate`, `removed by this change` |
| checked, violated | `fail`, path and message, one line each |
| CTL-1 violated | `escalate`, the path |
| check returned `Err` | `not-assessed`, the message |
| checked, clean | `pass` |
| unchecked, listed, date >= today | `pending`, `until <date>` |
| unchecked, listed, date passed | `fail`, `pending date passed` |
| unchecked, not listed | `not-assessed`, `no check` |

List faults are `fail` lines in every phase:

| fault | detail |
|---|---|
| listed rule has a check | `has a check, remove it from pending-rules` |
| listed rule not in the change's constitution | `listed rule does not exist` |
| base has a list, entry is new for a rule the base knows | `added to pending-rules` |
| date later than on the base | `date moved later` |
| entry absent from the base, date after `latest` | `more than 180 days ahead` |

- [ ] **Step 1: Write one failing test per row of both tables**, plus `shouldReportRuleWhenChangeMovesItToNightly`, `shouldStayPendingWhenDateIsToday`, `shouldAcceptEntryWhenRuleIsNewInTheChange` and `shouldAcceptListWhenBaseHasNone`. Build `Evidence` from literals; `today` is `2027-01-01`.
- [ ] **Step 2:** Run the tests. Expected: FAIL.
- [ ] **Step 3:** Implement `assess`; dates compare as strings.
- [ ] **Step 4:** Run the tests. Expected: PASS.
- [ ] **Step 5:** Commit `gates: give every rule a status`.

### Task 4: `gate run`

**Files:**
- Create: `application/clock.rs`, `application/run_phase.rs`, `infrastructure/out/clock/mod.rs`, `infrastructure/in/cli/assessment.rs` (under `main/checks/`), `test/doubles/{clock,rulebook}.rs`
- Modify: `infrastructure/in/cli/{mod,mapper}.rs`, `composition/checks/mod.rs`, `gates/Cargo.toml`, `gates/Cargo.lock`

**Interfaces, produced:**

```rust
pub trait Clock { fn window(&self) -> Window; }
pub struct Sources { /* Box<dyn> Repository, Changes, Rulebook, Clock */ }
pub struct RunPhase; // new(Sources); run(&Asked) -> Result<Vec<Line>, ReadError>
pub fn window_from(day: time::Date) -> Window;               // out/clock
pub fn printed(run: Result<Vec<Line>, ReadError>) -> Outcome; // assessment.rs
```

`RunPhase` calls the contracts directly, never another use case. Its three `Ran` groups are `DOC-1,2,3,7,9`, `DOC-5,8` and `CTL-1`; without `base`, the last two are `Err("no base given")`.

- [ ] **Step 1: Write the failing tests**
  - `shouldReachOneHundredEightyDaysAheadWhenGivenADate`: 2026-12-24 gives `latest` `2027-06-22`.
  - `shouldNotAssessBaseRulesWhenNoBaseIsGiven`.
  - `shouldFailWithReadErrorWhenRulebookIsUnreadable`.
  - `shouldExitOneWhenALineFails`, `shouldExitTwoWhenARuleIsNotAssessed`, `shouldExitZeroWhenRestArePendingOrEscalated`.
- [ ] **Step 2:** Run the tests. Expected: FAIL.
- [ ] **Step 3:** Implement; accept `run --phase <phase> [--base <rev>]`, any other phase prints usage with exit 2; add `run` to `USAGE`. Add `time = "0.3"` (std only) and update the lock.
- [ ] **Step 4:** Run the tests and `cargo clippy --manifest-path gates/Cargo.toml --locked -- -D warnings`. Expected: PASS, no warnings.
- [ ] **Step 5:** Commit `gates: add gate run`.

### Task 5: Adopt it here

**Files:** Create `pending-rules`, `docs/decisions/0006-date-the-unchecked-rules.md`; Modify `constitution/rules.md`, `control-paths`, `.github/workflows/gates.yml`, `docs/development.md`.

- [ ] **Step 1:** Add to Conventions in `rules.md`, and add `pending-rules` to its Control paths and to `control-paths`:

> A repository whose gate does not yet check every rule lists the others in `pending-rules`, one id and date each, at most 180 days ahead. A listed rule is reported `pending` and does not block until its date has passed. The list may only shrink and no date may move later, except for a rule introduced by the same change. A rule neither checked nor listed is not-assessed.

- [ ] **Step 2:** Write the decision record from `templates/`, with the three options of the spec.
- [ ] **Step 3:** Generate `pending-rules` from the tables: every id except CTL-1 and DOC-1, 2, 3, 5, 7, 8, 9, dated `date -u -d '+180 days' +%F`. Expected: 61 entries.
- [ ] **Step 4:** In `gates.yml`, replace the `docs` and `change` steps with `run --phase pr --base "origin/$BASE_REF"` on pull requests and `run --phase hook` on push.
- [ ] **Step 5:** In `development.md`, add the risks: pending rules block on their date; the gate reads the rules of the repository it runs in, so a product cannot use it until the pilot (#15).
- [ ] **Step 6:** Commit `gates: report every rule and date the unchecked ones`, then run `gate run --phase pr --base main`. Expected: exit 0, `7 pass, 0 fail, 1 escalate, 53 pending, 0 not-assessed` (CTL-1 escalates this change).
