---
status: accepted
date: 2026-12-25
---
# State resilience as tested behaviour, bound by adapters

## Context and Problem Statement

Nothing asked what a product does when a dependency fails, a request arrives twice or two changes meet. Queues and schedulers also run work again, and each does it its own way.

## Considered Options

- Prescribe patterns, such as circuit breaker or outbox: a pattern can be present and the failure still happen.
- Name queue and scheduler behaviour in the rules: the constitution would depend on technologies.
- Rules that state behaviour and prove it with tests, with each mechanism that runs work again bound by a runtime adapter.

## Decision Outcome

The third. Adapters gain a third axis beside languages and surface kinds. A mechanism with no adapter is not-assessed.
