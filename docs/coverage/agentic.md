# Agentic work coverage

States are those of [coverage](../coverage.md). The builder is an agent; the human decides intent.

## OWASP Top 10 for Agentic Applications 2026

| risk | state | rules or what is missing |
|---|---|---|
| ASI01 goal hijack | gap | text of an issue or a page can redirect the builder; SEC-4 covers only job metadata |
| ASI02 tool misuse | gap | no limit on what the builder may run or call |
| ASI03 identity and privilege abuse | partial | EVD-1; CTL-1 needs a builder identity that cannot approve, which no rule asks for |
| ASI04 agentic supply chain | gap | models, skills, prompts and tool servers are not pinned |
| ASI05 unexpected code execution | gap | builder isolation; DOC-6 asks for a disposable environment for one case |
| ASI06 memory and context poisoning | gap | agent instruction and memory files are not control paths |
| ASI07 insecure communication between agents | gap | |
| ASI08 cascading failures | partial | 3 retries then escalate, COST-6 |
| ASI09 exploitation of human trust | partial | evidence is cited; an escalation need not state what it asks |
| ASI10 rogue agents | partial | CTL-1, COST-6; no way to stop a builder is required |

## NIST AI 600-1

For products that call a model.

| risks | state | rules or what is missing |
|---|---|---|
| confabulation, harmful bias, dangerous or obscene content, information integrity, information or capabilities of mass harm | gap | no evaluation of model output |
| data privacy | partial | DATA-6 to DATA-9, OBS-5; not what is sent to a model |
| information security | partial | security rules; no instruction injection |
| intellectual property | gap | licensing |
| value chain and integration | gap | the model is a dependency nothing pins |
| human and AI configuration | gap | what a person is told a model did |
| environmental impacts | out | no published limit to take |

## Harness and flow

From [Building effective agents](https://www.anthropic.com/engineering/building-effective-agents) and [Effective harnesses for long-running agents](https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents).

| practice | state | rules or what is missing |
|---|---|---|
| stopping conditions | covered | 3 retries, COST-6 |
| checkpoints for the human | covered | escalations, CTL-1 |
| isolated test environment with guardrails | gap | |
| one increment at a time, clean state at the end | partial | WF-2 bounds the scope |
| progress and state kept between sessions | gap | |
| features marked done only after end to end proof | partial | critical journeys only |
| a verifier distinct from the author | gap | nothing says the judge is not the builder |
| tools documented and tested | gap | |

The [agent loop design](../superpowers/specs/2026-12-24-agent-loop-design.md) proposes LOOP-1 to LOOP-4 and JDG-4. None is in the constitution, so here it counts as absent.
