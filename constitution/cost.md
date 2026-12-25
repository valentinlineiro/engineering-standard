# Cost rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Words

- **Spend** is money charged, in the currency `docs/product.md` declares.
- The **production spend limit** is the most production may spend in a calendar month, UTC.
- The **change spend limit** is the most money and the most time that building and verifying one change may spend.
- A **paid contract** is a contract in `externals` that is charged per use.
- The **run time** of a run is the time from its trigger to its verdict, waiting for a machine included and waiting for a human excluded.

`Quality Requirements` in `docs/product.md` declares both limits, which contracts in `externals` are paid, and for each operation that calls one its quota per sender and its quota in total, each over a stated time window, because the figures are intent. A money limit of 0 means that any charge reaches it.

## Rules
| id | class | phase | measure | limit |
|---|---|---|---|---|
| COST-1 | A | pr | a declaration above that is missing | 0 |
| COST-2 | A | pr | a change while the month's production spend has reached its limit, or cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |
| COST-3 | A | ship | a deployment while the month's production spend has reached its limit, or cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |
| COST-4 | A | ship | deploying without an alert to the owner when the month's spend reaches the limit, and one when the forecast for the month is above it | 0 |
| COST-5 | A | pr | an operation that calls a paid contract without both quotas, or with no integration test, as [resilience](resilience.md) defines it, that a call over each is rejected before the contract is called | 0 |
| COST-6 | A | pr | a change whose building and verifying has reached the change spend limit in money or time, or whose spend cannot be read from a source the builder cannot write, stops the run and escalates to the human; the builder cannot approve it | 0 |
| COST-7 | B | hook | the run time of a `hook` run | 10 s |
| COST-8 | B | pr | the run time of a `pr` run | 10 min |

Billing data older than 48 hours cannot be read. Before the first production deployment there is no production spend, and COST-2 and COST-3 pass. A repository that deploys nothing states `Deploys: nothing` under `Scope` in `docs/product.md`, declares only the change spend limit, and only COST-1 and COST-6 to COST-8 apply to it. The builder stops as soon as the change spend limit is reached, without waiting for `pr`. A run stops when it reaches its run time limit and fails. These rules accept no exception.

## Standards
| standard | rules |
|---|---|
| [DORA](https://dora.dev/capabilities/test-automation/): test automation, feedback within ten minutes | COST-8 |
| [OWASP Top 10 for LLM Applications](https://genai.owasp.org/llmrisk/llm102025-unbounded-consumption/) 2025: LLM10, quotas per source, applied to any paid contract | COST-5 |

Added, because none of these sets them: the spend limits, the quota in total, the 48 hours and the 10 s of COST-7.
