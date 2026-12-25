# Performance rules

Part of the [engineering constitution](rules.md); its conventions apply here.

- A journey is **served** when its requests reach a process the product's operator runs, from senders whose pace it does not control. A runtime adapter states what this means for a queue or a scheduler.
- The **declared load** of a journey is what its latency target must be met under: for a served journey, the rate of requests and for how long; for one that is not, the input maximum RES-4 declares; and in both, the data already stored.
- A **latency target** is a percentile and a limit on the time from a request until what it asked for is done and whoever asked can observe it. An acknowledgement of receipt is not the result.
- A **load run** issues the declared load at its rate whether or not earlier requests have finished, with the declared data stored, inputs that differ, and enough requests for the percentile. A request that fails counts as over the limit. The served journeys are loaded all at once. A stand-in answers after the response time declared for its external. A journey with no load run, or a run that did not reach its rate or duration, is not-assessed. The first complete run of a release candidate digest decides: it is not run again.
- An operation **handles a collection** when its input holds a list, or it reads from a store a set that can grow. A language adapter states how both are recognised.

Each journey's target and declared load go under `Quality Requirements` in `docs/product.md`, because the figures are intent: journey id, percentile, limit, rate and duration if served, and stored data. A journey that cannot have a target states `No latency target, because <reason>` there instead, and PERF-2 and PERF-3 do not apply to it. Each contract in `externals` has its response time there, and a product that deploys nothing states the machine its targets are met on. A latency objective declared for the journey under OPS-1 counts as its target, its share of requests being the percentile; the declared load is still required.

## Performance
| id | class | phase | measure | limit |
|---|---|---|---|---|
| PERF-1 | A | pr | a journey under `Critical Journeys` without both a latency target and a declared load, and without the reason it has none | 0 |
| PERF-2 | A | rc | a journey that misses its latency target in a load run of the release candidate | 0 |
| PERF-3 | A | rc | for a served journey whose sender can receive a rejection, a load run at twice the declared rates in which the accepted requests miss the target at its percentile, successful results come at less than the declared rate, or a request that does not succeed is not rejected, within the limit, with an error whose `code` names the overload | 0 |
| PERF-4 | A | pr | an operation that handles a collection with no integration test, as [resilience](resilience.md) defines it, that its calls to another process and its reads and writes of a store are as many for one item as for many, or grow only once per batch of a declared size; many is at least 100 and more than one batch | 0 |

PERF-2 and PERF-3 run the artifact in an environment deployed as in production (E2E-1), or for a product that deploys nothing on the stated machine, with stand-ins for the contracts listed in `externals`.

Only PERF-4 accepts an exception, when the other process offers no way to ask for several items at once, or the items must succeed or fail on their own: the subject is the operation and the process or store it calls, with no expiry. The other rules accept none, because the owner changes the figure instead.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Google SRE book](https://sre.google/sre-book/testing-reliability/), Testing for Reliability | performance tests against gradual slowing | PERF-1, PERF-2 |
| [Google SRE book](https://sre.google/sre-book/service-best-practices/), Production Services | capacity established by load testing | PERF-2 |
| [Google SRE book](https://sre.google/sre-book/handling-overload/), chapter 21 | serving the provisioned rate under overload | PERF-3 |

PERF-4 is this constitution's own.
