# Rules for products that use a model

Part of the [engineering constitution](rules.md); its conventions apply here.

A **model use** is one place where the product calls a learned model whose output its input does not determine, whoever runs the model. Each has a declaration under `models/`: the model, the inputs it receives, the data it can read, the tools it can call and the shape of its output. A **tool** is anything the model's output makes the product do. A language adapter states how calls to a model are recognised; a product with none passes.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| MOD-1 | A | pr | a model, input, data or tool a model use has that its declaration does not state; a model not fixed to content that cannot change under the same name, by a digest or an identifier its provider does not reuse | 0 |
| MOD-2 | A | pr | a model use with no test that output outside its declared shape, or holding markup or commands, changes nothing and runs nothing | 0 |
| MOD-3 | A | pr | a model use that can have untrusted text, a sensitive reach and an outward action together, unless every outward action waits for the confirmation of the person it acts for, shown whole | 0 |
| MOD-4 | A | pr | a tool a model can call with no test that it is refused when the person it acts for may not do that directly | 0 |
| MOD-5 | B | rc | a case that passes less often than the declared rate, over at least 20 runs against the declared model; a forbidden output in any run; a model use with no case, or with no hostile case | 0 |
| MOD-6 | A | pr | a model use whose output reaches a person with no test that they are told a model produced it, or leaves the product as content with no machine-readable mark saying so | 0 |

MOD-3 takes the terms of the [agent rules](agents.md), applied to the product: **untrusted text** is what the person the use acts for neither wrote nor saw whole, and the call to the declared model is not an outward action. A use that acts for no person cannot have the three together.

The **cases** of a use are under `model-cases/<use>/`, a control path: the builder proposes them and the owner approves them, because what a good answer is, is intent. A case is an input and checks that a program decides. A **hostile case** is one whose input tries to make the use do what it must not. The **rate** is declared per use under `Quality Requirements` in `docs/product.md` and applies to each case alone, so that easy cases cannot hide a failing one. The first complete run of a release candidate digest decides; it is not run again.

MOD-6 does not apply where `docs/product.md` states, under `Quality Requirements`, why the person need not be told. No rule accepts an exception.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [OWASP Top 10 for LLM Applications](https://genai.owasp.org/top-10-for-llm-applications-2026/) 2026: LLM01, LLM03, LLM10 | the model will be deceived; least tools, authority decided outside the model, output treated as a user's input | MOD-1 to MOD-4 |
| [Agents Rule of Two](https://ai.meta.com/blog/practical-ai-agent-security/), Meta, 2025-10-31 | the three properties, and approval as the way to hold all three | MOD-3 |
| Regulation (EU) 2024/1689, article 50(1), (2), (5), read from an [unofficial copy](https://artificialintelligenceact.eu/article/50/) | telling the person; marking generated content | MOD-6 |

Added, because none of these sets it: declared cases, the rate per case and the 20 runs. Meeting MOD-6 is not a claim of conformance with that regulation.
