---
status: accepted
date: 2026-12-25
---
# Answer the threats of each entry and fuzz it

## Context and Problem Statement

Nothing asked what an outsider can do to the system, no entry met input nobody had thought of, and neither binaries in the repository nor old secrets blocked.

## Considered Options

- Rules tied to the code, with the judge for the quality of the threats.
- Only binaries and secret age: nothing dynamic.
- A security review by the judge: an uncalibrated rubric that leaves nothing to run again.

## Decision Outcome

A line per threat of each entry, a fuzz test per entry, no unreviewable binary and no stored secret older than 90 days. The times of fuzzing are short, so that the gate stays fast; where a value in a test came from can only be judged.
