# Size and time: FLOW-1, COST-7, COST-8

First batch of roadmap item 5 (#63).

## Intent

The gate stops a change that is too large and a run that is too slow, with no human reading either number.

## Non-goals

- Listing a time migration in the baselines: the gate has no baselines yet. If COST-7 still fails in CI after the speed fix, that is a separate design.
- Reading the forge from the gate.

## Approaches

- **A (chosen).** The run's environment gives the gate the time the run was triggered. The CI job also stops at 10 minutes.
- B. A forge adapter reads the run's times. More exact; needs an adapter that does not exist.
- C. Leave COST-8 to the forge batch. Two rules instead of three.

## Design

**FLOW-1.** Size is added plus removed lines from the merge base, with rename detection: a deleted file is 1, a moved file its edited lines or 1. Not counted: the change record (the one file the change adds under `changes/`), `pending-rules`, `exceptions`, and the locks and generated files the adapter lists (today `gates/Cargo.lock`). Binary files have no lines. Over 1000 fails. No exception applies to it.

**COST-7.** The gate times the checks whose rules are in `hook` while running `pr`. Over 10 s fails.

**COST-8.** `gate run --phase pr` takes `--triggered <seconds since the epoch>` next to `--base`. The run time is from then to the verdict. Without it COST-8 is not assessed, which stops the run, so a local run passes it as `--triggered $(date +%s)`. Over 10 minutes fails. In CI the value is the run attempt's start time, read by the workflow with the job's own token (`actions: read`), and the gate job gets `timeout-minutes: 10`. The gate step stays last. The workflow is a control path, so CTL-1 guards both.

**Speed fix.** One formatter process per file, as many at once as the machine runs. One process for all files would follow `mod` declarations into other files and could change the findings.

**Fixtures.** Each rule's pair states the measured values (the per-file line counts, a duration) instead of building them: a real 1001-line fixture would itself break FLOW-1.

**Tool independence.** The rules and the gate's domain take numbers; only the workflow knows the forge.

## Constraints

This change stays under 1000 lines, and so does every later one.

## Left to the builder

Type names, module layout, fixture file format.
