---
status: accepted
date: 2026-12-25
---
# Hold each product to the performance figures it declares

## Context and Problem Statement

Time per call and sizes had limits, but nothing said how fast a product must be or how much load it must hold.

## Considered Options

- Fixed thresholds for every product: no published source gives them, and the right figure is the owner's intent.
- Fail a change that is slower than its base: shared runners are noisy, and a gate that fails at random gets ignored.
- Figures declared by the product and held by load tests, with only counts measured at `pr`.

## Decision Outcome

The third. A change that only makes a journey slower, and stays within its target, passes.
