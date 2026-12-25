# Rules for products that use a model

Part of the [engineering constitution](rules.md); its conventions apply here.

A **model use** is one place where the product calls a learned model, whoever runs it. A **tool** is anything the model's output makes the product do. Each use has a declaration under `models/<use>/`: the model; each input, marked trusted or not; each source of data it reads, marked sensitive or not; each tool, marked as an outward action or not; and the shape of its output. An **outward action** changes state or sends data anywhere the person it acts for did not ask, a request made by showing the output included. `models/` is a control path: the builder proposes a change and the owner approves it, because what a model may reach, and what a good answer is, is intent.

A language adapter states how calls to a model are recognised. Every contract in `externals`, and every file of model weights, states whether it is a model; one that does not is not-assessed. A product with no model passes. A model that cannot be fixed to content, such as one reachable only by a moving name or one that retrains in production, cannot be used. A library whose consumer brings the model declares the models it supports, and MDL-5 runs against each.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| MDL-1 | A | pr | a model use with no declaration; a model, input, data or tool it has that its declaration does not state, or states without its mark; a model not fixed to content that cannot change under the same name, by a digest or an identifier its provider does not reuse | 0 |
| MDL-2 | A | pr | a model use with no test that output outside its declared shape, or holding markup, commands or a link to an address that neither its input nor its declaration holds, changes nothing, runs nothing and sends nothing | 0 |
| MDL-3 | A | pr | a model use that has untrusted text, a sensitive reach and an outward action together, unless every outward action waits for a confirmation that the person it acts for gives and the model cannot, shown whole, with a test that without it nothing happens | 0 |
| MDL-4 | A | pr | a tool a model can call, or data a use reads for a call, with no test that it is refused when the person the use acts for may not do or read that directly | 0 |
| MDL-5 | B | rc | a case that meets its required checks less often than the declared rate, over at least 20 runs against the declared model, or that meets a forbidden check in any run | 0 |
| MDL-6 | A | pr | a model use that gives a person text, images, audio or video as content or conversation with no test that they are told a model produced it, or that lets such content leave the product with no machine-readable mark saying so | 0 |
| MDL-7 | A | pr | a model use with no declared rate above 0 %, no case, or no hostile case | 0 |

**Untrusted text** is what the person the use acts for neither wrote nor saw whole; for a use that acts for no person, what no owner wrote or approved, and such a use cannot have the three together. A **sensitive reach** is data that is not public that the use can read, or a system it can act on with authority. The call to the declared model is not an outward action.

The **cases** of a use are under `models/<use>/cases/`. A case is an input, the checks its output is required to meet and the checks it is forbidden to meet, all decided by a program, and whether it is **hostile**: an input the owner approves as trying to make the use do what it must not. The **rate** is declared per use under `Quality Requirements` in `docs/product.md` and applies to each case alone, so that easy cases cannot hide a failing one. The first complete run of a release candidate digest decides; it is not run again.

MDL-6 does not count labels, scores, rankings or suggestions that a person accepts before they are used. For one use, `docs/product.md` may state under `Quality Requirements` why the person need not be told; that does not lift the mark. Only MDL-5 accepts an exception, for a change whose source is a vulnerability entry or an [incident](operation.md): the subject is the use and the case, and the expiry date is at most 30 days ahead.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [OWASP Top 10 for LLM Applications](https://genai.owasp.org/top-10-for-llm-applications-2026/) 2026: LLM01, LLM03, LLM10 | the model will be deceived; least tools, authority decided outside the model, output treated as a user's input | MDL-1 to MDL-4 |
| [Agents Rule of Two](https://ai.meta.com/blog/practical-ai-agent-security/), Meta, 2025-10-31 | the three properties, and approval as the way to hold all three | MDL-3 |
| Regulation (EU) 2024/1689, article 50(1), (2), (5), read from an [unofficial copy](https://artificialintelligenceact.eu/article/50/) | telling the person; marking generated content | MDL-6 |

Added, because none of these sets it: declared cases, the rate per case, the 20 runs and fixing the model. Meeting MDL-6 is not a claim of conformance with that regulation.
