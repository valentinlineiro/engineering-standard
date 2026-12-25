# Performance rules

Part of the [engineering constitution](rules.md); its conventions apply here.

- A journey is **served** when its requests arrive while the product runs, and can arrive together. A runtime adapter states what this means for a queue or a scheduler.
- The **declared load** of a journey is what its latency target must be met under: the rate of requests, or for a journey that is not served the largest input of one run; the data already stored; and for how long.
- A **latency target** is a percentile and a limit on the time from a request to its result.

Each journey's latency target and declared load go under `Quality Requirements` in `docs/product.md`, because the figures are intent. A latency objective declared for the journey under OPS-1 counts as its target, so it is written once. A surface adapter names the indicators a target takes for its kind.

## Performance
| id | class | phase | measure | limit |
|---|---|---|---|---|
| PERF-1 | A | pr | a journey under `Critical Journeys` with no latency target and no declared load | 0 |
| PERF-2 | A | rc | a journey that misses its latency target when the release candidate runs under its declared load | 0 |
| PERF-3 | A | rc | for a served journey, at twice the declared rate for the declared time: accepted requests that miss the target, or a request neither served nor rejected with an error | 0 |
| PERF-4 | A | pr | an operation with no test, with one item and with many, that its outbound calls do not grow by one per item, whether the items come in the input or from a store | 0 |

PERF-2 and PERF-3 run the artifact in an environment deployed as in production (E2E-1), with stand-ins for the contracts listed in `externals`.

Only PERF-4 accepts an exception, when the other process offers no way to ask for several items at once: the subject is the operation and the process it calls. The other rules accept none, because the owner changes the figure instead.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Google SRE book](https://sre.google/sre-book/testing-reliability/), Testing for Reliability | performance tests against gradual slowing | PERF-1, PERF-2 |
| [Google SRE book](https://sre.google/sre-book/service-best-practices/), Production Services | capacity established by load testing | PERF-2 |
| [Google SRE book](https://sre.google/sre-book/handling-overload/), chapter 21 | serving the provisioned rate under overload | PERF-3 |
| [Core Web Vitals](https://web.dev/articles/vitals) | indicators of the web surface adapter | none |

PERF-4 is this constitution's own.
