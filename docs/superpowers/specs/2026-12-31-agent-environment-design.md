# The agent environment: AGT-4 and AGT-8

Fourth batch of roadmap item 5 (#63).

## Intent

An agent environment that the tree shows is declared, and what it is built from is fixed, or the gate stops the change.

## Non-goals

- AGT-1: see the local session below.
- AGT-2, AGT-3, AGT-5, AGT-6, AGT-7: they need what the running harness and its identity enforce. They stay pending.
- Proving that a change came from a listed environment.

## Approaches

- **A (chosen).** Read `agents` and the committed configuration. No network, no credentials, works on any repository. It sees nothing a user's own settings add.
- B. Read what the running harness reports at start. The evidence comes from the environment being judged, and omits permissions and sandbox.
- C. Managed settings committed to the repository. Covers all eight rules; needs the isolated builder, which is put off.

## Design

**`agents`.** One JSON object with `environments`. Each has `name`, `harness` (name and version), `models`, `tools`, `skills`, `plugins`, `servers`, `network`, `secrets`, `stop` and `defined`, the tree paths that configure it. Unknown or repeated keys are faults, as in the change record. An environment that the tree does not define may carry only `name`, `harness`, `models` and `defined`. It is read from the base branch.

**Claude Code adapter** (`adapters/claude-code/`). It recognises an environment by:
- `.claude/settings.json`, `.claude/settings.local.json`, `.mcp.json`;
- `.claude/skills/`, `.claude/agents/`, `.claude/commands/`;
- a workflow that uses `anthropics/claude-code-action`.

Instruction files alone (`CLAUDE.md`, `AGENTS.md`) do not: AGT-3 judges them, and several harnesses read `AGENTS.md`. Files of harnesses with no adapter (`.cursor/`, `.codex/`, `.gemini/`) are found, so AGT-8 judges them.

**AGT-8.** Fails for each such file that no environment names in `defined`.

**AGT-4.** Fails for each harness, model, skill, plugin or server, listed or committed, whose identifier can change under the same name:
- a harness action or plugin needs a full commit SHA;
- a package needs an exact version, an image a digest;
- a model needs a full model id, not an alias;
- a hosted server with no version fails;
- a skill committed in the tree is fixed by the commit.

**Delivery.** Two changes, because `agents` is read from the base:
1. add `agents`, and fix the model in `builder.yml`, which names none today;
2. the adapter and both checks.

**Verified.** The pinned `claude-code-action` commit installs Claude Code 2.1.345 and Bun 1.4.4. With the builder's allowed tools it starts no tool server. The 5.6 models need 2.1.354, which no released tag installs, so the builder names `claude-opus-5-5`, and `claude-haiku-5-5` for background work. `models` is therefore a list. The builder installs the harness itself, checked by digest, because the action pipes an install script that runs the latest binary; `--tools` leaves it six built-in tools, so it starts no subagent, skill or web request. What the binary bundles is fixed by its version and is not listed. `network` lists the destinations used; nothing restricts the others, which AGT-2 will judge.

**What AGT-4 does not see.** A pinned marketplace can list plugins whose own source floats; plugin manifests, the variables of a tool server, and a harness a script starts are not read; the harness path of a workflow is not checked against a digest. Where a base already holds a loose file that `agents` does not list, the repair takes two changes: list it and delete it, then add it fixed.

## The local session

The local session that builds this repository is an agent environment that the tree does not show. `agents` should list every environment.

- **AGT-1** ("allows or loads what `agents` does not list") cannot be judged for it: the user's own settings add to the committed ones.
- Listing it publishes that user's plugins and connected services in a public repository.

Decided: list it with its harness and models only, and leave AGT-1 pending until every listed environment is defined by the tree. AGT-1 is not checked, so no green claims the rest is complete. Nothing verifies this entry: the harness updates itself and the user can change the model.

## Constraints

Each change under 1000 lines.

## Left to the builder

Type names, module layout, fixture file format.
