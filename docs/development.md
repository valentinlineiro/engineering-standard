# Development

## Context and Scope

The repository is read by people and agents that build products. A product takes its rules from [constitution/rules.md](../constitution/rules.md) and its parts, on the main branch until a first release is cut. Besides text it holds the gate, in `gates/`, which reports every rule and checks some documentation rules and CTL-1; there are no adapters yet. Work items and progress live in a tracker; changes are proposed and approved in a forge.

## Deployment View

None, because nothing is built or deployed: the files are read from the repository.

## Cross-cutting Concepts

None, because the constitution and the [decision records](decisions/) hold them.

## Risks and Technical Debts

- Only CTL-1 and some documentation rules have a check. The rest are listed in `pending-rules`; after its date, each one still listed blocks every change of its phase.
- The gate reads the rules of the repository it runs in, so it cannot scan another repository (roadmap item 7) until it can take its rules from elsewhere.
- CTL-1 is not enforced against a builder that holds the owner's credentials: it can approve its own change.
- The required check `ctl-1` can be impersonated: a change that adds its own job with that name can be merged while the owner's approval is pending (tested on 2026-12-24). Until a code owner review with a separate builder identity replaces it, CTL-1 warns but does not block.
- OPS-4 and OPS-5 escalate, and an escalation does not change the exit status of the gate; the approval job has to cover them when they get a check.
- GitHub blocks `pull_request_target` in public repositories by default. The repository's Actions policy allows it for `control.yml`; that setting lives outside the repository, and without it `ctl-1` never reports.
- The gate is code with no Rust adapter, so the code and test rules are not assessed on it.
- The judge has no calibration set.
- No end to end test exists for the critical journeys (E2E-2).

---

Structure derived from [arc42](https://arc42.org) 9.1.3 by Peter Hruschka and Gernot Starke, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), with sections cut and added; this document is under the same licence.
