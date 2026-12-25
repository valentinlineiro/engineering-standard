# Rules for products that use a model: design

## Intent
A product that calls a model does no harm when the model is wrong or deceived, and behaves as well as its owner asked, shown before it ships.

## Approaches
- **A. Containment only.** Nothing checks that the model does its job.
- **B. Containment and declared cases (chosen).**
- **C. B plus a judge over live outputs:** another uncalibrated rubric, and no product runs yet.

## Design

A new part, `constitution/models.md`. A **model use** is one place where the product calls a learned model whose output its input does not determine. Each has a declaration under `models/`: the model, the inputs it receives, what data it can read, the tools it can call, the shape of its output. A language adapter states how calls to a model are recognised. A product with none passes.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| MDL-1 | A | pr | a model, input, data or tool a model use has that its declaration does not state; a model not fixed to content that cannot change under the same name | 0 |
| MDL-2 | A | pr | a model use with no test that output outside its declared shape, or holding markup or commands, changes nothing and runs nothing | 0 |
| MDL-3 | A | pr | a model use that can have untrusted text, a sensitive reach and an outward action together, unless every outward action waits for the confirmation of the person it acts for, shown whole | 0 |
| MDL-4 | A | pr | a tool a model can call with no test that it is refused when the person it acts for may not do that directly | 0 |
| MDL-5 | B | rc | a case that passes less often than the declared rate, over at least 20 runs against the declared model; a forbidden output in any run; a use with no case, or with no hostile case | 0 |
| MDL-6 | A | pr | a model use whose output reaches a person with no test that they are told a model produced it, or leaves the product as content without a machine-readable mark | 0 |

- MDL-3 takes the terms of the agent rules; here **untrusted text** is what the person it acts for neither wrote nor saw whole. With no person, the three cannot be together.
- **Cases** live under `models/<use>/cases/`, a control path: the builder proposes them and the owner approves, as with `journeys`, because what a good answer is, is intent. A case is an input and checks a program decides.
- The **rate** is declared per use under `Quality Requirements` in `docs/product.md`, and applies to each case alone, so easy cases cannot hide a failing one. The first complete run of a release candidate decides.
- MDL-6 does not apply where `docs/product.md` states why telling is not needed.
- No exceptions. ADR 0029, `control-paths`, `pending-rules`, coverage pages.

## Non-goals
Quality that only a person or judge can tell (truth, tone, bias); watching live outputs; training or fine-tuning; legal classification under the EU AI Act.

## Sources
OWASP Top 10 for LLM Applications 2026: LLM01, LLM03, LLM10; Meta, Agents Rule of Two; Regulation (EU) 2024/1689, article 50, read from an unofficial copy. The 20 runs and the per-case rate are this constitution's own.

## After review
Where this differs from the design above, `constitution/models.md` holds.

- The rules are MDL-1 to MDL-7: `MOD-` was taken.
- The whole `models/` folder is a control path the builder may propose changes to: declarations and cases, so that new reach is approved by the owner.
- Any learned model counts, deterministic or not; each external contract and weights file says whether it is one.
- Inputs, data and tools are marked. A use that acts for no person cannot hold the three together.
- MDL-4 covers data read for a call; MDL-2 covers links and requests made by showing the output.
- MDL-7 asks for a rate, a case and a hostile case at `pr`. MDL-5 has one exception, for vulnerability and incident changes.
- MDL-6 leaves out labels, rankings and accepted suggestions.
