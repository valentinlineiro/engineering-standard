# The `main` phase: what does not fit `pr` runs after the merge

## Intent

A `pr` run has to stay short without holding back checks that take long. A check that does not fit runs unattended after the merge. Its failure blocks delivery and never the merge of another change.

## Approaches

| approach | trade-off |
|---|---|
| A. the `main` phase, today empty, runs them on each merge | the culprit is that merge; it costs compute on every merge |
| B. `rc` runs them | nothing new, but a fault shows late, among many changes |
| C. `nightly` runs them | cheap, but up to a day late, and a release can go out first |

Chosen: A. A merge queue that runs everything before the merge was dropped: it blocks the factory.

## Rules

- `main` runs on every commit that reaches main or an LTS branch. Its record is over the git tree, as for `pr`.
- Each rule judges what changed since the nearest ancestor on which it passed, everything where there is none. So a skipped run loses nothing, a pending rule starts from nothing, and a fault stays red until it is fixed.
- TST-7 scores each file, so later files cannot hide a weak one. A tree on which TST-12 failed stays failed, and a later one passes only with the failing input kept.
- A rule that fails there is already a source of a change ([work.md](../../../constitution/work.md)), so the fix needs nothing new.
- TST-7 moves from `pr` to `main`. Its `nightly` run on all files stays.
- TST-9 keeps what is static, at `pr`: an inlet with no fuzz test, or one that lost a kept input.
- New TST-12 (A, `main`): a fuzz test of the inlets the change reaches failing or not running, which share 60 s, or longer where that is needed for at least 1 s each.
- New REL-14 (A, `rc`): an `-rc.N` of a commit whose tree has a `main` rule, not pending, that has not passed.
- EVD-2 adds `main` to the rules of the tree that a release needs.
- TST-11 stays at `pr`, for unit and integration tests: a fuzz test is TST-12's. Moving slow integration tests is a later decision, taken only if `pr` stays above 60 s.

[rules.md](../../../constitution/rules.md) changes under Phases, and [evidence.md](../../../constitution/evidence.md) names `main` among the phases over a git tree.

## Gate

`main` is a phase the gate accepts. TST-7, TST-12 and REL-14 stay in `pending-rules`: no check and no workflow run is added until the first of them is implemented.

## Consequences

- A change with a low mutation score or a failing fuzz test can be merged. It cannot be delivered.
- While `main` is red, nothing is delivered, including an urgent fix of something else, until the fault is fixed.

## Not included

Finding the culprit among several merges and reverting it automatically, as [Google does](https://research.google/pubs/saferevert-when-can-breaking-changes-be-automatically-reverted/): with one run per merge the culprit is known. A time limit for a `main` run. This saves no time in today's `pr` runs: neither moved check is implemented yet.
