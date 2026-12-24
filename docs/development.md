# Development

## Context and Scope

The repository is read by people and agents that build products. A product takes its rules from [constitution/rules.md](../constitution/rules.md) on the main branch. It holds text only: no code, adapters or gates yet.

## Deployment View

None, because nothing is built or deployed: the files are read from the repository.

## Cross-cutting Concepts

- A published standard is referenced with its version; only additions and cuts are written.
- Nothing names a specific tool; bindings belong to adapters and gates.
- Intent lives in control paths; progress is read from the tracker.

## Risks and Technical Debts

- No rule is checked automatically, so by the constitution's own convention this repository is not assessed, and compliance is only what a reader verifies.
- The judge has no calibration set.
- No end to end test exists for the critical journeys (E2E-2).
- Roadmap items have no work item yet (DOC-2).

---

Structure derived from [arc42](https://arc42.org) 9.1.3, CC BY-SA 4.0; this document is under the same licence.
