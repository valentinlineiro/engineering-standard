# Observability and operation rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Observability
| id | class | phase | measure | limit |
|---|---|---|---|---|
| OBS-1 | A | pr | an entry through `infrastructure/in/` that emits no trace span, or a failed one whose span does not record the domain or generic error `code` | 0 |
| OBS-2 | A | pr | emitted telemetry that the telemetry registry does not declare, or that breaks the OpenTelemetry semantic conventions | 0 |
| OBS-3 | A | rc | an authentication attempt or a failed authorisation that emits no log record, whatever the ASVS level | 0 |
| OBS-4 | A | hook | a log that is not a structured record with a declared event name, or whose text is built from data; production code that writes to console or file outside `infrastructure/out/telemetry/`, other than the output of a command-line handler in `infrastructure/in/` or of a persistence role in `infrastructure/out/` | 0 |
| OBS-5 | A | pr | an attribute listed in `sensitive` emitted unmasked | 0 |

## Operation
| id | class | phase | measure | limit |
|---|---|---|---|---|
| OPS-1 | A | pr | a journey under `Critical Journeys` with no service level objective (journey id, indicator, target, window) under `Quality Requirements` in `docs/product.md` | 0 |
| OPS-2 | A | ship | deploying without an alert on multiple windows and burn rates for each objective, defined in the repository | 0 |
| OPS-3 | A | ship | a deployment that fires the alert with the shortest window within one hour and is not reverted without a human | 0 |
| OPS-4 | A | pr | a change while an error budget is spent, or cannot be read, stops the run and escalates to the human, who merges only fixes and security changes | 0 |

Domain and application reach telemetry only through application contracts, as ARC-1 requires. The telemetry registry is a directory `telemetry/` at the root; it is not a control path, because adding telemetry changes no intent. `sensitive` at the root lists the sensitive attribute names or patterns, one per line, and is a control path. These rules accept no exception.

## Standards
| standard | rules |
|---|---|
| [OpenTelemetry](https://opentelemetry.io/docs/specs/status/): traces, metrics and logs; semantic conventions 1.46.0 | OBS-1, OBS-2, OBS-4 |
| [OWASP ASVS](https://github.com/OWASP/ASVS) 5.0.0: 16.3.1 and 16.3.2 for OBS-3, 16.2.5 for OBS-5 | OBS-3, OBS-5 |
| [Google SRE Workbook](https://sre.google/workbook/alerting-on-slos/): alerting on SLOs | OPS-1 to OPS-3 |
| [Google SRE Workbook](https://sre.google/workbook/error-budget-policy/): error budget policy | OPS-4 |
