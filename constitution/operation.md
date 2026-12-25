# Observability and operation rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Observability
| id | class | phase | measure | limit |
|---|---|---|---|---|
| OBS-1 | A | pr | an entry through `infrastructure/in/` that emits no trace span, or a failed one whose span does not record the domain or generic error `code` | 0 |
| OBS-2 | A | pr | emitted telemetry that the telemetry registry does not declare, or that breaks the OpenTelemetry semantic conventions | 0 |
| OBS-3 | A | rc | ASVS 16.3.1 or 16.3.2 without a test in `asvs`, whatever the declared level | 0 |
| OBS-4 | A | hook | a log that is not a structured record with a declared event name; a log text, span name or status description built from data; an exception message recorded in telemetry; a logging or console call, as the adapter identifies them, outside `infrastructure/out/telemetry/`, other than a command writing its result to standard output in `infrastructure/in/` | 0 |
| OBS-5 | A | pr | an attribute listed in `sensitive`, or marked personal under `data/`, emitted unmasked; no `sensitive` file | 0 |

## Operation
| id | class | phase | measure | limit |
|---|---|---|---|---|
| OPS-1 | A | pr | a journey under `Critical Journeys` with no service level objective (journey id, indicator, target, window) under `Quality Requirements` in `docs/product.md` | 0 |
| OPS-2 | A | ship | deploying without, for each objective, the alerts of burn rate 14.4 over 1 h and 5 min, 6 over 6 h and 30 min, and 1 over 3 days and 6 h, on a 30-day window, defined under `slo/` | 0 |
| OPS-3 | A | ship | a burn rate 14.4 alert that starts firing within one hour after a deployment which is not reverted without a human; where there is no earlier version, or the data cannot be reverted, it escalates | 0 |
| OPS-4 | A | pr | a change while an error budget is spent, or cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |
| OPS-5 | A | ship | a deployment while an error budget is spent, or cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |

The policy OPS-4 and OPS-5 take from lets only fixes and security changes through; a gate cannot tell them apart, so the human does. Before the first production deployment there is no budget to spend, and OPS-4 and OPS-5 pass. A repository that deploys nothing states `Deploys: nothing` under `Scope` in `docs/product.md`, and the Operation rules do not apply to it.

The indicator and alert definitions live under `slo/`, a control path, because they decide what an objective means. Domain and application reach telemetry only through application contracts, as ARC-1 requires; `infrastructure/in/` records the entry span through the telemetry API, and the SDK is wired in `composition/shared/`. The telemetry registry is a directory `telemetry/` at the root; it is not a control path, because adding telemetry changes no intent. `sensitive` at the root lists the sensitive attribute names or patterns, one per line, and is a control path. These rules accept no exception.

## Incidents
An **incident** is a deployment reverted, a burn rate 14.4 alert that fired, data lost or exposed, production [changed other than by its description](infrastructure.md), or whatever else in production the human declares one. It is an incident whether or not it has an entry in the **incident register**: one with no entry is a register that cannot be read. The register is read from a source the builder cannot write; a step outside the run, or the human, enters, joins and closes its entries. Events of one cause, up to when their entry is answered, are one entry, dated by the first; a later event is a new one. An entry is **answered** when a change whose [source](work.md) is that entry has merged, or the human has closed it with a reason, such as a false alarm.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| OPS-6 | A | ship | a deployment while an incident that happened 7 days ago or more is not answered, or the register cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |

OPS-6 also runs at nightly, so that an incident is not found only when something is deployed. Returning to an earlier version is not a deployment under it, so a revert is never blocked. Before the first production deployment it passes. It does not apply where `docs/product.md` states `Deploys: nothing`.

## Standards
| standard | rules |
|---|---|
| [OpenTelemetry](https://opentelemetry.io/docs/specs/status/): traces, metrics and logs; semantic conventions 1.46.0 | OBS-1, OBS-2, OBS-4 |
| [OWASP ASVS](https://github.com/OWASP/ASVS) 5.0.0: 16.3.1 and 16.3.2 for OBS-3, 16.2.5 for OBS-5 | OBS-3, OBS-5 |
| [Google SRE Workbook](https://sre.google/workbook/alerting-on-slos/): alerting on SLOs | OPS-1 to OPS-3 |
| [Google SRE Workbook](https://sre.google/workbook/error-budget-policy/): error budget policy | OPS-4, OPS-5 |
| Google SRE Book: [postmortem culture](https://sre.google/sre-book/postmortem-culture/), [managing incidents](https://sre.google/sre-book/managing-incidents/); [NIST SP 800-61 Rev. 3](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-61r3.pdf), RS.AN-03 and RC.RP-06 | OPS-6 |

For OPS-6 the sources give that a rollback or a loss of data calls for a review, and that an incident leaves causes and lessons behind. The list of incidents, the register, the change as its answer and the 7 days are this constitution's own.
