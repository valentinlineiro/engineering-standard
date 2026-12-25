# Agent security rules: design

Status: approved, 2026-12-25.

## Intent
The builder and the judge are agents. Instruction injection cannot be reliably detected, so the constitution bounds what an agent run can read, reach and do, outside the model.

## Approaches
- **A. Contain the environment.** Rules on what the environment allows. Deterministic. Chosen.
- **B. Adopt an AISVS level with an evidence file, as ASVS.** Little to write, but Appendix C requires human review of all generated code (AC.4.1), against human on the loop.
- **C. Require injection detection.** Not deterministic.

## Words
- An **agent environment** is a place where the builder or the judge runs: a harness, its configuration, its identity and its credentials.
- **Untrusted text** is content that someone other than the owner can write and that the owner has not accepted. Accepted means merged into main, or a copy taken when the owner asked for it. Web pages, other people's comments, tool results from outside and memory the agent wrote unapproved are untrusted.
- A **sensitive reach** is a secret or non-public data the run can read.
- An **outward action** changes state outside the run's own workspace, or sends data out.

## Declaration
The file `agents` at the root, a control path, lists each agent environment: model, tools, skills and tool servers with their versions, network destinations, secrets, and how it is stopped. An **agent adapter**, a sixth adapter axis, states for one harness how this is read from its configuration and how the harness enforces it. A harness it cannot read is not-assessed.

## Rules
A new part, `constitution/agents.md`. All class A, phase `pr`, limit 0, no exceptions. The text in the constitution, tightened in review, is the one that binds.

| id | measure |
|---|---|
| AGT-1 | an environment that allows or loads anything not listed in `agents` |
| AGT-2 | an environment whose runs can have untrusted text, a sensitive reach and an outward action together, unless every outward action waits for an approval the environment enforces |
| AGT-3 | instructions, skills, tool configuration or memory that an environment loads as trusted and that the builder can change without the owner's approval |
| AGT-4 | a model, skill, plugin or tool server not fixed to a version |
| AGT-5 | an environment with no stop that the owner can use from outside the run and that also revokes its credentials |
| AGT-6 | a credential an agent run can read that stays valid after the run ends |
| AGT-7 | an environment that lets a judge run use the context, memory or credentials of a builder run |
| AGT-8 | an environment found in the tree and missing from `agents` |

## Sources
| source | taken | rules |
|---|---|---|
| Meta, Agents Rule of Two (2025-10-31) | the three properties and approval as the way to hold all three | AGT-2 |
| Careful adoption of agentic AI services (Five Eyes, version of 2026-12-14) | allow list of tools and versions; integrity of memory and rules files; limits enforced by the harness; short-lived credentials | AGT-1, 3, 4, 6 |
| OWASP AISVS 1.0 (2026-06): 8.2.3, 9.3.3, 9.3.4, 9.5.3, 9.6.1, AC.8.4, AC.11.2 | enforced manifests, stop, separation | AGT-1, 3, 5, 7 |

## Cut, with the reason
- Human review of all generated code (AC.4.1): against the goal; the gate and CTL-1 replace it.
- Injection filters (AC.3.3, Five Eyes input management): not deterministic.
- An agent cannot approve its own work (AC.8.1): CTL-1 and EVD-1 have it.
- Spend and run limits (AISVS 9.1.2): COST-6.
- Record of what the agent did, and documented tools: the "Agent work" topic.

## Limits of these rules
- They judge declared environments. Nothing yet proves a change came from one.
- A configuration in the repository cannot show what a person's local session enforces. The adapter must read it from the running harness, or the rule is not-assessed.
- Untrusted text is a property of what a run can reach, so AGT-2 is strict: a run that can browse the web has it.

## Effect on this repository
The rules enter `pending-rules`. When checked, they would fail today: the local session has all three properties and a lasting admin credential (AGT-2, AGT-6), and the remote builder reads other people's comments while it can push and merge (AGT-2), with a model credential that outlives its run (AGT-6).

## Later
The adapter for the first harness and the checks, with the Rust gate.
