# Agentic work coverage

States are those of [coverage](../coverage.md). The builder is an agent; the human decides intent.

## OWASP Top 10 for Agentic Applications 2026

| risk | state | rules or what is missing |
|---|---|---|
| ASI01 goal hijack | partial | AGT-2 bounds what a redirected run can do; a run can still be redirected |
| ASI02 tool misuse | partial | AGT-1; an allowed tool can still be misused |
| ASI03 identity and privilege abuse | covered | EVD-1, AGT-6, AGT-7, ACC-1, ACC-4, ACC-5 |
| ASI04 agentic supply chain | partial | AGT-4 pins versions; origin and vulnerabilities of these components are not checked |
| ASI05 unexpected code execution | partial | AGT-1, AGT-2; the workspace is not isolated from its machine |
| ASI06 memory and context poisoning | partial | AGT-2, AGT-3; poisoned content in main is not detected |
| ASI07 insecure communication between agents | gap | |
| ASI08 cascading failures | partial | 3 retries then escalate, COST-6 |
| ASI09 exploitation of human trust | partial | retry escalations carry rule and evidence, LOOP-3; what an approval shows is bounded only by AGT-2 |
| ASI10 rogue agents | partial | CTL-1, AGT-5; misbehaviour is not detected |

## NIST AI 600-1

For products that call a model.

| risks | state | rules or what is missing |
|---|---|---|
| confabulation; harmful bias; dangerous, violent or hateful content; obscene, degrading or abusive content; information integrity; CBRN information or capabilities | partial | MDL-5 tests what the owner declares as cases; nothing else judges output |
| data privacy | partial | DATA-6 to DATA-9, OBS-5; MDL-1 declares what a model receives |
| information security | partial | security rules; MDL-2 to MDL-4 bound instruction injection |
| intellectual property | partial | LIC-2 for dependencies; code a model reproduces is not detected |
| value chain and integration | partial | AGT-4, MDL-1 pin versions; origin of models is not checked |
| human and AI configuration | partial | MDL-6 tells the person a model produced it |
| environmental impacts | out | no published limit to take |

## Harness and flow

From [Building effective agents](https://www.anthropic.com/engineering/building-effective-agents) and [Effective harnesses for long-running agents](https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents).

| practice | state | rules or what is missing |
|---|---|---|
| stopping conditions | covered | 3 retries, COST-6 |
| checkpoints for the human | covered | escalations, CTL-1, LOOP-3 |
| isolated test environment with guardrails | partial | DATA-9, DOC-6, SEC-4, AGT-1; the builder's workspace is not isolated |
| one increment at a time, clean state at the end | partial | WF-2 bounds the scope |
| progress and state kept between sessions | partial | change record; nothing checks that it is saved as the run goes |
| features marked done only after end to end proof | partial | LOOP-2 needs evidence; end to end only for critical journeys |
| a verifier distinct from the author | covered | EVD-1, AGT-7 |
| tools documented and tested | gap | |

The loop of the [agent loop design](../superpowers/specs/2026-12-24-agent-loop-design.md) is in the [work rules](../../constitution/work.md), with its lessons in the [flow rules](../../constitution/flow.md).
