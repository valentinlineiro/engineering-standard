---
status: accepted
date: 2026-12-24
---
# Date the rules that have no check

## Context and Problem Statement

Most rules have no check yet. The constitution says that what cannot be assessed stops the run, and its migration clause covers only code that violates a rule. A gate that reported green without saying so hid the gap.

## Considered Options

- Block every unassessed rule: faithful to the text, but nothing could be merged, not even new checks.
- Report without blocking: cheap, but it is a warning, and the constitution has none.
- List the unchecked rules with an expiry date: visible and mergeable, and it needs a new clause.

## Decision Outcome

The third. `pending-rules` is a control path, shrinks only, and each entry blocks after its date, 180 days from adoption.
