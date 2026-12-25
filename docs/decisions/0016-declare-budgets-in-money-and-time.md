---
status: accepted
date: 2026-12-25
---
# Declare budgets in money and time

## Context and Problem Statement

Nothing bounded what production spends, what a sender can make it spend, what building a change spends or how long a run takes.

## Considered Options

- Budgets as intent, enforced like error budgets: the owner sets the figures and the system acts on them.
- The same plus a ratchet on cost per journey: it moves with prices while the code does not change.
- Only quotas and a limit on building: the owner still watches the bill.

## Decision Outcome

The first. Time counts as cost, because a slow gate lowers how many changes get through. Run time limits are fixed by the standard; spend limits are the owner's.
