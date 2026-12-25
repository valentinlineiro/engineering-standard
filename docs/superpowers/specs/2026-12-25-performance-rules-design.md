# Performance rules: design

Status: approved. Once merged, `constitution/performance.md` is authoritative for the wording of each rule.

## Intent

The constitution limits time per call (RES-1) and sizes (RES-4), and nothing says how fast a product must be or how much load it must hold. Roadmap item 4, goal G-1, work item #6.

## Approaches

- Fixed thresholds for every product: no source gives them, and the right figure is the owner's intent.
- Fail a change that is slower than the base: shared runners are noisy, and a gate that fails at random gets ignored.
- **Chosen:** the product declares the figures, load tests hold it to them, and at `pr` only counts are measured.

## Words

The **declared load** of a journey is what its target must be met under: the rate of requests, or for a journey that is not served the largest input of one run; the data already stored; and for how long.

## Rules

A new part, `constitution/performance.md`. All class A, limit 0.

| id | phase | measure |
|---|---|---|
| PERF-1 | pr | a journey under `Critical Journeys` with no latency target (percentile and limit) and no declared load under `Quality Requirements` in `docs/product.md` |
| PERF-2 | rc | a journey that misses its latency target when the release candidate runs under its declared load |
| PERF-3 | rc | at twice the declared rate, accepted requests that miss the target, or a request neither served nor rejected with an error |
| PERF-4 | pr | an operation with no test, with one item and with many, that its outbound calls do not grow by one per item, whether the items come in the input or from a store |

PERF-2 and PERF-3 run the artifact in an environment deployed as in production (E2E-1), with stand-ins for what `externals` lists. PERF-3 does not apply to a journey that is not served: RES-4 already rejects an input over its maximum.

A latency objective declared for a journey under OPS-1 counts as its target, so it is written once.

## Exceptions

Only PERF-4 accepts one: the other process offers no way to ask for several items at once. PERF-1 to PERF-3 accept none, since the owner changes the figure instead.

## What an adapter fixes

- A language adapter names the load tool and how outbound calls are counted.
- A runtime adapter states what "served" means for a queue or a scheduler, and how its rate is produced.

## Standards

Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Google SRE book, Testing for Reliability](https://sre.google/sre-book/testing-reliability/) | performance tests against gradual slowing | PERF-1, PERF-2 |
| [Google SRE book, Production Services](https://sre.google/sre-book/service-best-practices/) | capacity established by load testing | PERF-2 |
| [Google SRE book, ch. 21](https://sre.google/sre-book/handling-overload/) | serving the provisioned rate under overload | PERF-3 |

PERF-4 is this constitution's own.

## Elsewhere

- `rules.md`: Parts lists `performance.md`.
- A decision record: figures declared by the product, no comparison between branches.
- `pending-rules`: PERF-1 to PERF-4, dated 2027-06-22.
- #6 keeps: versioning of the standard, evidence, cost, accessibility; exceptions partial.

## Not covered

Web frontend performance (pages are not a surface), shedding load by the importance of each request, limits on memory or processor use, and comparison between branches.

## Review

An adversarial review changed the wording: a journey needs both figures; rejected or failed requests no longer pass a load run; an acknowledgement is not the result; the load run is defined and must exist; PERF-4 is an integration test that also counts store access. `constitution/performance.md` wins.

## Settled with the owner

After the review:

- A journey may state why it has no latency target.
- Served means reaching the operator's process from senders whose pace it does not control; PERF-3 applies only where the sender can be rejected.
- A product that deploys nothing states the machine its targets are met on.
- Each external has a declared response time, which its stand-in takes.
- One run per release candidate digest decides.
- Served journeys are loaded all at once.
- Web frontend performance is left out.
- The PERF-4 exception covers items that must succeed or fail on their own.
- REL-2, in `tests.md`, asks for every `rc` rule green, not only e2e.

## Risks

- Four more rules with no check.
- No workflow runs `rc` (#16), so PERF-2 and PERF-3 do not run yet.
- A load test times wall clock and may fail by noise; E2E tests allow no retry.
- A target can be declared so loose that it never fails.
- PERF-4 counts calls, so a single call whose cost grows with the data passes until PERF-2 sees it.
