---
status: accepted
date: 2026-12-25
---
# Describe production and stop on differences

## Context and Problem Statement

Nothing required production to be described anywhere, and a change made by hand went unnoticed.

## Considered Options

- Production is described, only the deployment applies it, and a difference stops.
- An agent also reverts differences: it imposes a tool and can undo an emergency repair.
- The description alone, with no observation.

## Decision Outcome

Described and watched. A change by hand is allowed in an emergency and counts as an incident, so a change has to answer it. What to do about a difference stays with the human.
