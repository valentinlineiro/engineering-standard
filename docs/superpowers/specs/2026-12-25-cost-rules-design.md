# Design: cost

Date: 2026-12-25. Status: approach approved by the owner; this text awaits approval. Topic of #6.

## Intent

The owner sets how much may be spent, in money and in time, and the system enforces it. The owner does not watch the bill. A slow gate is a cost too: it lowers how many changes the system gets through.

Non-goals: carbon, choosing a provider, a cost per journey.

## Today

RES-1, RES-2 and RES-4 bound time, retries, sizes and concurrency. Nothing bounds what production spends in a month, what senders can make it spend on a paid service, or what building a change spends. `rules.md` gives `hook` 10 s in prose with no rule, and `pr` has no limit.

## State of the art

- FinOps and AWS Well-Architected: spend has an owner, a budget and is attributed.
- FOCUS 1.4: a common format for billing data.
- OWASP LLM10:2025: quotas per source and monitoring of consumption.
- Infracost: a cost threshold that stops a change.
- ISO/IEC 21031: measures carbon, not money; left out.
- [DORA, test automation](https://dora.dev/capabilities/test-automation/): feedback from automated tests within ten minutes, locally and on the server. The ten-minute build of Extreme Programming gives the same figure.

The FinOps capability definitions could not be read and no rule rests on them.

## Approaches

- A, chosen: the budget is intent, as objectives are for error budgets.
- B: A plus a ratchet on cost per journey. It moves with prices while the code does not change.
- C: only quotas and a limit on building. The owner still watches the bill.

## Words

- Spend: money charged, in the currency `docs/product.md` declares.
- Production spend limit: the most production may spend in a calendar month, UTC.
- Change spend limit: the most money and the most time that building and verifying one change may spend.
- Run time: from the trigger of a run to its verdict, waiting for a machine included, waiting for a human excluded.
- Paid contract: a contract in `externals` that is charged per use.

Under `Quality Requirements` in `docs/product.md`: both limits, which contracts in `externals` are paid, and for each operation that calls one, its quota per sender and in total per time window. A money limit of 0 means that any charge reaches it. A repository with `Deploys: nothing` declares only the change limit, and only COST-1 and COST-6 to COST-8 apply to it.

## Rules (new part `constitution/cost.md`)

| id | class | phase | measure |
|---|---|---|---|
| COST-1 | A | pr | a missing declaration among those above |
| COST-2 | A | pr | a change while the month's production spend has reached the limit, or cannot be read; escalates, the builder cannot approve it |
| COST-3 | A | ship | a deployment in the same state; escalates the same way |
| COST-4 | A | ship | deploying without an alert for spend that reaches the limit and one for a forecast of the month above it |
| COST-5 | A | pr | an operation that calls a paid contract without its quotas, or without a test that a call over each is rejected before the contract is called |
| COST-6 | A | pr | a change whose building and verifying has reached the change spend limit in money or time, or cannot be read from a source the builder cannot write; escalates, the builder cannot approve it |
| COST-7 | B | hook | a `hook` run whose run time is over 10 s |
| COST-8 | B | pr | a `pr` run whose run time is over 10 min |

- COST-7 and COST-8 have limits of this standard, not of each product: 10 s is already in `rules.md` and 10 min is DORA's. A run stops at its limit and fails. The judge and mutation count.
- `rc`, `release`, `ship` and `nightly` get no time limit: no source read gives one.
- COST-2 and COST-3 are two rules because a rule has one phase.
- COST-4 is what tells the owner when no change and no deployment is happening.
- Before the first production deployment there is no production spend; COST-2 and COST-3 pass.
- Billing data older than 48 hours cannot be read. The figure is this standard's own.
- The builder also stops as soon as the change limit is reached, without waiting for `pr`.
- No exceptions.

## Binding

The constitution names no platform, provider, format or tool. Adapters read the bill, convert currency, forecast, and enforce quotas. What building a change spends is read by the gate's binding to the environment that runs it, so no sixth adapter axis is needed.

## Limits

- Billing data arrives late, so spend can pass the limit before anything reads it.
- A total quota protects the money at the price of the service: whoever uses it up leaves others without the operation.
- Production spend that no quota covers, such as storage, is only seen by the limit and the alerts.
- Run time varies with the machine, so a run near the limit may fail once and pass the next time.
- All eight enter `pending-rules`; none is checked yet.

## Review

An adversarial review found 5 critical, 7 important and 4 minor points. Fixed in the rules, which win over this text: a human approval counts in the run record, COST-7 measured at `pr`, the change limit adding up over attempts and enforced by the environment that runs the builder, declarations read from the main branch, quotas counted per attempt and not below the declared load, defined reading of time and bills, and alerts under `slo/`.

Owner decisions after the review: going back to a version that already passed `ship` has its own path, so COST-3 and OPS-5 do not stop it; a person's change is judged as the builder's, COST-6 included.
A slow gate is its own performance gap: it enters a migration with an expiry date, during which it may only get faster.
