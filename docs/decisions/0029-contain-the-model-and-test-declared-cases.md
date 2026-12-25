---
status: accepted
date: 2026-12-25
---
# Contain the model and test declared cases

## Context and Problem Statement

Nothing bounded what a product's model could read or do, or showed before shipping that it behaved as wanted.

## Considered Options

- Containment only.
- Containment and cases the owner approves, run against the declared model.
- The same plus a judge over live outputs.

## Decision Outcome

Containment and declared cases. A deceived model cannot be prevented, so its reach is bounded outside it, and what a good answer is stays the owner's intent. A judge over live outputs would add an uncalibrated rubric with no product to watch.
