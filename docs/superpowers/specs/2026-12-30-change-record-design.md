# The change record: LOOP-1, LOOP-3, LOOP-5, WF-2

Second batch of roadmap item 5 (#63).

## Intent

A change says what was asked, what will show it is done and what it may touch, and the gate stops it when that is missing or it strays.

## Non-goals

- FLOW-4: one of its two triggers, 3 failed retries, has to be read from a source the builder cannot write. It goes with the forge batch.
- LOOP-2, LOOP-4, LOOP-6: they need a test runner.
- Judging whether the record is true or the source is the human's: that is JDG-4.

## Approaches

The record's format. The rules fix its fields, not its syntax.

- **A (chosen).** JSON. The parser is already a dependency.
- B. TOML. Easier to write by hand; a new dependency.
- C. YAML, as reno uses. The usual Rust crate is no longer maintained.

## Design

**Format.** One JSON object. `constitution/work.md` gains that sentence and the shape, so that an adopting repository can write one.

```json
{
  "source": { "ref": "#63", "defect": false },
  "asked": "Check the form of the change record",
  "done": [{ "criterion": "A change without a record fails", "evidence": "src/test/record failsWhenThereIsNoRecord" }],
  "scope": ["gates/", "pending-rules"],
  "dependencies": [],
  "replaces": [],
  "lesson": "",
  "decision": "Records are JSON"
}
```

`source`, `asked`, `done` and `scope` are required; the rest may be left out. A field not listed, a value of another kind or a key written twice is an error, so nothing is silently absent or overridden. A file that is not a readable regular file is a fault of LOOP-1 alone. `evidence` may be left out here: LOOP-2 judges it.

**LOOP-1.** Fails when the change does not add exactly one non-`.md` file under `changes/`, when that file is not the object above, or when `source.ref`, `asked`, `done` (each with its `criterion`) or `scope` is empty.

**LOOP-3.** Fails when CTL-1 finds a control path changed and there is no record with a non-empty `decision`.

**WF-2.** Fails for each changed path that `scope` does not cover: a path covers itself, and one ending in `/` covers everything under it, as in `control-paths`. The record is always covered. With no readable record WF-2 is not assessed.

**LOOP-5.** Fails for each non-`.md` file under `changes/` that the base holds and the change edits, renames or deletes.

**Exceptions to LOOP-5.** A line of `exceptions` names the record's path, with `-` as date. The record must still be there with the same `evidence` and `replaces`. EXC-3 judges the line only in the change that adds it, so it does not fail every later change.

**This change** adds the first record. Records already merged do not exist, so no migration is needed.

## Constraints

Under 1000 lines. If it does not fit, LOOP-5 and its exception follow in a second change.

## Left to the builder

Type names, module layout, fixture file format.
