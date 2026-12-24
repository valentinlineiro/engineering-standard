---
status: accepted
date: 2026-12-24
---
# Escalate only intent in documentation

## Context and Problem Statement

A human on the loop cannot approve every documentation change, but must decide what the product is for.

## Considered Options

- Intent in the tracker: the control-path rule only sees diffs, so it would pass unnoticed.
- Intent and progress both in files: every progress update would need approval.
- Intent in files that are control paths, progress read from the tracker.

## Decision Outcome

The third. Changing product, roadmap or journeys goes in a change without production code; work that does not depend on it continues. Other control paths escalate as CTL-1 says.
