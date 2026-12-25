# Capacity rules

Part of the [engineering constitution](rules.md); its conventions apply here.

A **ceiling** is a limit of [production](data.md) that use consumes and beyond which the product fails or refuses work, such as storage, connections, a provider's quota or the range of an identifier. Money is [cost](cost.md). A bound a resource is meant to fill and empties by itself, such as a cache that evicts, is not a ceiling. The [infrastructure adapter](infrastructure.md) states the ceilings of each kind of resource, the store adapter those of each kind of store and stored form, and each contract in `externals` its quotas, or why it has none; the adapters state how use is read, over what window, and why any ceiling is left out.

A ceiling is **near** when more than 80 % of it is used, or the growth of the last 7 days, or of as many as there are beyond one, would fill it within 30. A quota that resets is near only when that growth would exhaust it before it does.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| CAP-1 | A | ship | deploying without, for every ceiling, an alert when it becomes near, defined with its recipient under `slo/` | 0 |
| CAP-2 | A | ship | a ceiling that is near, or cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |
| CAP-3 | A | ship | a certificate, domain name or credential production uses that expires within 14 days stops the run and escalates to the human; the builder cannot approve it | 0 |

What a process the description declares renews counts for CAP-3 only once its renewal is overdue, as the adapter states. CAP-2 and CAP-3 also run nightly. Neither stops a deployment whose description raises the limit of a ceiling that is near, or declares a replacement for what expires, nor one that answers an [incident](operation.md). Before the first production deployment, and for a product that states `Deploys: nothing`, all three pass. No rule accepts an exception.

No standard sets how much room a product must have. The figures 80 %, 7 days, 30 days and 14 days are this constitution's own.
