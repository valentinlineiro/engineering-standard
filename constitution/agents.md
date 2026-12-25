# Agent rules

Part of the [engineering constitution](rules.md); its conventions apply here. The builder and the judge are agents. An instruction hidden in what an agent reads cannot be reliably detected, so these rules bound what a run can read, reach and do, outside the model.

## Words

- An **agent environment** is a place where the builder or the judge runs: a harness, its configuration, its identity and its credentials. A **run** is one context of it, from its start until it is discarded.
- **Untrusted text** is content that someone other than the human can write and that the human has not accepted. Accepted means merged into main, or a copy taken when the human asked for work on it. Web pages, other people's comments, tool results from outside the tree and memory an agent wrote without approval are untrusted.
- A **sensitive reach** is a secret or data that is not public, which a run can read.
- An **outward action** changes state outside the run's own workspace, or sends data out, a network request included.
- An **enforced approval** is the human's approval of one action, shown whole, that the environment requires before running it and that no agent can give.

The file `agents` at the root lists every agent environment: its models, tools, skills, plugins and tool servers with their versions, the network destinations and secrets it allows, and how the human stops it.

## Rules
| id | class | phase | measure | limit |
|---|---|---|---|---|
| AGT-1 | A | pr | an agent environment missing from `agents`, or one that allows a tool, a secret or a network destination not listed there | 0 |
| AGT-2 | A | pr | an agent environment whose runs can have untrusted text, a sensitive reach and an outward action together, unless every outward action waits for an enforced approval | 0 |
| AGT-3 | A | pr | instructions, skills, tool configuration or memory that an environment loads as trusted and that an agent can change without the human's approval | 0 |
| AGT-4 | A | pr | a model, skill, plugin or tool server not fixed to an exact version | 0 |
| AGT-5 | A | pr | an agent environment with no stop that the human can use from outside the run and that also revokes the run's credentials | 0 |
| AGT-6 | A | pr | a credential a run can read that stays valid after the run ends | 0 |
| AGT-7 | A | pr | a judge run that shares context, memory or credentials with a builder run of the change it judges | 0 |

A credential that the run uses through a broker, and cannot read, is outside AGT-6. None accepts an exception.

These rules judge the environments that are declared. Nothing here proves that a change came from one of them.

## Not assessed

- `agents` is missing or names no environment.
- No agent adapter reads an environment's harness, or what the running harness enforces cannot be read.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Agents Rule of Two](https://ai.meta.com/blog/practical-ai-agent-security/), Meta, 2025-10-31 | the three properties, and approval as the way to hold all three | AGT-2 |
| [Careful adoption of agentic AI services](https://www.ncsc.govt.nz/protect-your-organisation/careful-adoption-of-agentic-ai-services-2/), Five Eyes, 2026-12-14 | allow list of tools and versions, integrity of rules files and memory, short-lived credentials, limits the harness enforces | AGT-1, AGT-3, AGT-4, AGT-6 |
| [OWASP AISVS](https://github.com/OWASP/AISVS/tree/main/1.0) 1.0: 8.2.3, 9.3.3, 9.3.4, 9.5.3, 9.6.1, AC.8.4, AC.11.2 | declared and enforced permissions, kill switch, separate principals | AGT-1, AGT-3, AGT-5, AGT-7 |

Cut: human review of all generated code (AC.4.1), which the gate and CTL-1 replace; screening inputs for injection (AC.3.3), which is not deterministic.
