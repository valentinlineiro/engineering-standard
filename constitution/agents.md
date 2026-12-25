# Agent rules

Part of the [engineering constitution](rules.md); its conventions apply here. Where the builder or the judge is an agent, an instruction hidden in what an agent reads cannot be reliably detected, so these rules bound what a run can read, reach and do, outside the model.

## Words

- An **agent environment** is a place where the builder or the judge runs as an agent: a harness, its configuration, its identity and its credentials. A **run** is one context of it, from its start until it is discarded.
- **Untrusted text** is content that the human neither wrote nor approved as written and that main does not hold. Web pages, other people's comments and tool results from outside the tree are untrusted, and asking for a task does not approve what the run fetches for it. So is memory or an unmerged change that another run wrote. What a run itself writes is not.
- A **sensitive reach** is a secret or data that is not public that the run can read, or a system it can act on with authority, whether or not it can read the credential.
- An **outward action** changes state outside the run's own workspace, or sends data out, a network request included. The call to the model that `agents` lists for the run is not one. Publishing its change is neither an outward action nor a sensitive reach, when all hold: a step outside the run does it and nothing else; it only adds commits, to the one unmerged branch the environment fixed for the run, which holds no other change; nothing the push triggers runs content of that branch with a secret or authority, or merges or deploys it before the gate and the judge pass it.
- An **enforced approval** is the human's approval of one action, shown whole, that the environment requires before running it and that no agent can give.

The file `agents` at the root lists every agent environment: its harness, models, tools, skills, plugins and tool servers with their versions, the network destinations and secrets it allows, and how the human stops it. It is read from the main branch.

## Rules
| id | class | phase | measure | limit |
|---|---|---|---|---|
| AGT-1 | A | pr | an agent environment that allows or loads a model, tool, skill, plugin, tool server, secret or network destination that `agents` does not list for it; a wildcard lists nothing | 0 |
| AGT-2 | A | pr | an agent environment whose runs can have untrusted text, a sensitive reach and an outward action together, unless every outward action waits for an enforced approval | 0 |
| AGT-3 | A | pr | instructions, skills, tool configuration or memory that a run loads as trusted from anywhere but the main branch or a place no agent can write without the human's approval | 0 |
| AGT-4 | A | pr | a harness, model, skill, plugin or tool server not fixed to content that cannot change under the same name, by a digest or an identifier its provider does not reuse | 0 |
| AGT-5 | A | pr | an agent environment with no stop that the human can use from outside the run, after which nothing the run started can act with any credential | 0 |
| AGT-6 | A | pr | an agent environment that gives a run a credential it can read that stays valid after the run ends, or more than 1 hour after it is issued | 0 |
| AGT-7 | A | pr | an agent environment that lets a judge run read or resume the context or memory, or use the credentials, of a builder run | 0 |
| AGT-8 | A | pr | an agent environment found in the tree that `agents` does not list | 0 |

None accepts an exception. A credential that the run uses through a broker and cannot read is outside AGT-6, not outside AGT-2.

A hosted tool server that offers no such version cannot be used. The agent adapter states how environments are found in the tree and what it accepts as evidence of what a running harness enforces.

These rules judge environments that `agents` lists or the tree shows. Nothing here proves that a change came from one of them, and text that reached main unnoticed is read as trusted.

## Not assessed

- `agents` is missing or names no environment.
- No agent adapter reads an environment's harness, or what the running harness enforces cannot be read.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Agents Rule of Two](https://ai.meta.com/blog/practical-ai-agent-security/), Meta, 2025-10-31 | the three properties, and approval as the way to hold all three | AGT-2 |
| [Careful adoption of agentic AI services](https://www.ncsc.govt.nz/protect-your-organisation/careful-adoption-of-agentic-ai-services-2/), Five Eyes, 2026-12-14 | allow list of tools and versions, integrity of rules files and memory, short-lived credentials, limits the harness enforces | AGT-1, AGT-3, AGT-4, AGT-6, AGT-8 |
| [OWASP AISVS](https://github.com/OWASP/AISVS/tree/main/1.0) 1.0: 8.2.3, 9.3.3, 9.3.4, 9.5.3, 9.6.1, AC.8.4, AC.11.2 | declared and enforced permissions, kill switch, separate principals | AGT-1, AGT-3, AGT-5, AGT-7 |

Cut: human review of all generated code (AC.4.1), which the gate and CTL-1 replace; screening inputs for injection (AC.3.3), which is not deterministic.
