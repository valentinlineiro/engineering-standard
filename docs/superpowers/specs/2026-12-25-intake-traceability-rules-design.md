# Intake and traceability rules

Design approved on 2026-12-25. Extends the [work rules](../../../constitution/work.md).

## Intent

What a product was asked to do stays proven after the change that delivered it. Today a change record ties a request to its evidence on the day it is merged; a later change can delete that test and nothing says so. ISO/IEC/IEEE 29148:2018 is the reference for requirements; it was not read, so nothing is taken from it.

- Goals: every test taken as evidence keeps proving its criterion until a request retires it; a request against a non-goal does not get built.
- Non-goals: a requirements document; a priority formula; a binding to a tracker.
- Anti-goals: requirements kept twice; a trace that a rename silently breaks.

## Approaches

1. **The records are the requirements** (chosen): little to add, checked without a tool; no single text describes the product.
2. A living specification file with ids mapped to tests: readable, but repeats the tests and must be maintained.
3. Links held by the tracker: tool-binding and needs a new adapter.

## Design

The change record gains a field `replaces`: one line per earlier evidence test or fixture that this change moves or retires, as old and new, or old and nothing.

The **trace** is every test and fixture the records on main name, followed through the `replaces` lines after it. Records are still never edited.

| id | class | phase | requirement |
|---|---|---|---|
| LOOP-6 | A | pr | a test or fixture the trace holds is deleted, renamed or skipped only when the record names it in `replaces` |

`JDG-4` gains two questions:

- does each `replaces` line keep what the old test proved, or remove only behaviour the source asks to remove;
- does the request respect the non-goals of `product.md`. A change that does not is blocked; after the retries the human decides, and changing a non-goal is its own change (`DOC-8`).

## After review

The [work rules](../../../constitution/work.md) are the current text: `LOOP-6` now requires each traced test to exist, run and pass, and the judge also reads edits to them.

## Order of work

The human's, in the roadmap. No rule: the order in which work was taken is not visible in a change, and a failing rule already blocks everything else.

## Not covered

A request proven by a rule id or by a path that is not a test.

## Risks

- A record older than the rule names nothing; the trace starts when records do.
- The trace is read from every record, which grows with time.

## Left to the builder

The format of `replaces`, how skipped tests are recognised per language, and the fixtures.

## Also changes

`work.md`, `pending-rules`, the coverage documents and a decision record.
