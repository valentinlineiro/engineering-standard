---
status: accepted
date: 2026-12-24
---
# Check telemetry and error budgets

## Context and Problem Statement

The constitution said nothing about what a running product emits or how it is operated, so nothing deployed could be verified.

## Considered Options

- Leave it to each product: nothing to check.
- Require the full SRE practice and every OpenTelemetry signal: much of it gives no limit that can block.
- A few rules a check can decide, referencing OpenTelemetry and the Google SRE Workbook.

## Decision Outcome

The third. The owner sets each objective in `product.md` and the system acts on it. A spent budget escalates instead of blocking, because a gate cannot tell a fix from a feature.
