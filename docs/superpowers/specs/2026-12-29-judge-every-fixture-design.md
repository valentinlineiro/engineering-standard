# Judge every fixture pair

## Intent
`rules.md` says every A and B check has `fixtures/<id>.pass` and `fixtures/<id>.fail`, and that the check accepts the first and rejects the second. Ten checked rules have no pair (`COM-1`, `COM-2`, `DEM-1`, `FUN-1`, `INH-1`, `NUL-1`, `OCP-1`, `SEC-1`, `TST-4`, `TST-5`), and nothing notices. A rule should not count as checked until both are proven.

## Goal
One integration test that fails when a checked A or B rule lacks a fixture or judges one wrongly, and says which.

Not goals: any change to the constitution or to what the gate run does; C rules; more than one pair per rule.

## Design
- **Which rules:** every A and B rule of this repository's constitution that `pending-rules` does not list, read with the gate's own rulebook reader. The test holds no list of ids.
- **How a pair is judged:** the fixture is copied into a scratch repository and committed. A fixture with `before/` and `after/` becomes two commits, the first one the base. The normal run then judges it with only that rule in the rulebook.
- **Expected:** `.pass` gives exactly `Pass`; `.fail` gives exactly `Fail`, or `Escalate` for `CTL-1`, the one rule that escalates instead. A missing folder is a failure.
- **Result:** the list of fixtures judged wrongly, expected to be empty.
- **Old tests:** per-fixture tests that only say pass or fail are removed. Tests that assert more stay: the `CTL-1` rename and hidden submodule, the exact rules of `EXC-2.fail`, the document templates, `PENDING`.
- **New fixtures:** the ten pairs, each as small as it can be. The `SEC-1` fail fixture holds a made-up credential that has never been valid. The gate already skips `gates/fixtures/`.
- **Scanner:** `SEC-1` uses the real pinned scanner, which CI installs before the tests.

## Approaches
- **Presence test:** require the two folders only. Smaller, but a folder nothing judges would satisfy it.
- **One test that judges every pair:** chosen. It enforces the whole sentence of `rules.md`.
- **Check in the gate run:** report `not-assessed` without fixtures. It would tie every adopting project to the checker's test files.

## Limits
- A pass fixture alone can be vacuous. The fail fixture is what shows the check sees anything.
- One pair proves one case. Edge cases stay in the unit tests.
- Old per-fixture tests of the document rules also showed a pass fixture breaks no other document rule. That is dropped.

## Left to the builder
The names and file split of the harness, what each new fixture holds, and whether the real scanner runs for other pairs too. The test suite should not grow by more than a few seconds.

A new pair that a check judges wrongly is a bug in that check, fixed in the same change.

## Changed while implementing
- **`INH-1` needs no fail fixture.** Rust has no class that extends a class, so the gate reports it as checked with nothing to find. The test names it as the one exception; it still needs its pass fixture. This is the only rule id the test holds besides `CTL-1` and `SEC-1`.
- **Scanner:** only `SEC-1` runs the real one. On every pair it made the test take 40 s.

## After review
- **`INH-1`:** a `.fail` folder for it is now reported; before, it was ignored. Its pass fixture proves nothing, because the check never finds anything. Whether `rules.md` should say so is the human's decision.
- **Near-misses:** the `NUL-1`, `TST-4`, `TST-5` and `SEC-1` pass fixtures now resemble their fail ones, so a check that flags too much is caught.
- **Exactly one line:** a `.fail` gives one `Fail` line, as approved, so a check that reports twice is caught. `OCP-1.fail` was changed to match.
- **Kept test:** `EXC-1.pass` still shows that a valid exception silences its finding.
- **Limit:** the rule list is read from the commit and the fixtures from the working tree, so a local run sees a rule leave `pending-rules` only after its commit. CI does not differ.
