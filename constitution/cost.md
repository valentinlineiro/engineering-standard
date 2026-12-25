# Cost rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Words

- **Spend** is money charged, in the currency `docs/product.md` declares.
- The **production spend limit** is the most production may spend in a calendar month, UTC.
- The **change spend limit** is the most money and the most time that building and verifying one change may spend. It adds up over every attempt at the same request, abandoned ones included. Its time is the time the builder and its runs work, waiting for a human excluded. Its money is what is charged per use: a flat fee adds none, and then only time binds.
- A **paid contract** is a contract in `externals` that is charged per use.
- The **run time** of a run is the time from its trigger to its verdict, waiting for a machine included and waiting for a human excluded.

`Quality Requirements` in `docs/product.md` declares both limits, which contracts in `externals` are paid, and for each operation that calls one its quota per sender and its quota in total, each over a stated time window, because the figures are intent; where no contract is paid it states `No paid contract, because <reason>`. A quota is never below the declared load of [performance](performance.md). What identifies a sender is stated with the quota; a call that no sender starts has only the quota in total. A money limit of 0 means that any charge reaches it. These declarations are read from the main branch.

## Rules
| id | class | phase | measure | limit |
|---|---|---|---|---|
| COST-1 | A | pr | a declaration above that is missing, or a quota below the declared load | 0 |
| COST-2 | A | pr | a change while the month's production spend has reached its limit, or cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |
| COST-3 | A | ship | a deployment while the month's production spend has reached its limit, or cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |
| COST-4 | A | ship | deploying without an alert when the month's spend reaches the limit, and one when the forecast for the month is above it, each defined with its recipient under `slo/` | 0 |
| COST-5 | A | pr | an operation that calls a paid contract without both quotas, counted for every attempt at the contract and shared by all instances; or with no integration test, as [resilience](resilience.md) defines it, that with the production values a call over each is rejected before the contract is called | 0 |
| COST-6 | A | pr | a change whose building and verifying has reached the change spend limit in money or time, or whose spend cannot be read from a source the builder cannot write, or an environment that runs the builder and does not stop it at the limit, stops the run and escalates to the human; the builder cannot approve it | 0 |
| COST-7 | B | pr | the time the `hook` rules take within a `pr` run | 10 s |
| COST-8 | B | pr | the run time of a `pr` run | 10 min |

A bill whose source last reported more than 48 hours ago cannot be read, and the reading of a change's spend covers the change up to the moment it is judged. Before the first production deployment there is no production spend, and COST-2 and COST-3 pass. A repository that deploys nothing states `Deploys: nothing` under `Scope` in `docs/product.md`, declares only the change spend limit, and only COST-1 and COST-6 to COST-8 apply to it. COST-2 and COST-3 do not stop production from spending; the alerts of COST-4 and the quotas of COST-5 are what bound it between runs. A run stops when it reaches its run time limit and fails.

A run over a limit of COST-7 or COST-8 is a performance gap of the gate, not of the change being judged, and may be listed as a migration, as [rules](rules.md) describe, at any time it is found: the time measured and a date 180 days ahead, in the baselines, so the change that lists it escalates and is judged against what it lists. Until that date a run passes if it is not slower than the listed time, within the margin the adapter states, and stops there instead of at the limit. The listed time only falls and the date never moves later; from that date the limit blocks. One migration is open at a time. These rules accept no exception.

## Standards
| standard | rules |
|---|---|
| [DORA](https://dora.dev/capabilities/test-automation/): test automation, feedback within ten minutes | COST-8 |
| [OWASP Top 10 for LLM Applications](https://genai.owasp.org/llmrisk/llm102025-unbounded-consumption/) 2025: LLM10, quotas per source, applied to any paid contract | COST-5 |

Added, because none of these sets them: the spend limits, the quota in total, the 48 hours and the 10 s of COST-7.
