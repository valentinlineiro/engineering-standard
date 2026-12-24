# Development

## Context and Scope

The repository is read by people and agents that build products. A product takes its rules from [constitution/rules.md](../constitution/rules.md) and its parts, on the main branch until a first release is cut. Besides text it holds the gate, in `gates/`, for some documentation rules and CTL-1; there are no adapters yet. Work items and progress live in a tracker; changes are proposed and approved in a forge.

## Deployment View

None, because nothing is built or deployed: the files are read from the repository.

## Cross-cutting Concepts

None, because the constitution and the [decision records](decisions/) hold them.

## Risks and Technical Debts

- DOC-4 and DOC-6 have no check, and only the documentation rules and CTL-1 have one.
- CTL-1 is not enforced against a builder that holds the owner's credentials: it can approve its own change.
- It is untested whether another workflow with a job named `ctl-1` satisfies the required check.
- The gate is code with no Rust adapter, so the code and test rules are not assessed on it.
- The judge has no calibration set.
- No end to end test exists for the critical journeys (E2E-2).

---

Structure derived from [arc42](https://arc42.org) 9.1.3 by Peter Hruschka and Gernot Starke, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), with sections cut and added; this document is under the same licence.
