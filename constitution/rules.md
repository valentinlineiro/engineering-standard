<!-- Status: working draft, core v3. Numeric limits derive from principle, never from the state of existing code. -->

# Engineering Constitution — hard core

Goal: human on the loop. The system must stop itself; the human supervises, not approves each step.

## Conventions

- **A** deterministic: pass or fail. **B** number against a limit or a ratchet baseline (may only improve). **C** judge rubric. Every A, B and C blocks.
- A rule is one check with one id. Every A/B check has `fixtures/<id>.pass` and `fixtures/<id>.fail`; the check must accept the first and reject the second.
- Anything that cannot be assessed stops the run and escalates. `not-assessed` is never clean and never a warning.
- There are no warnings. A limit either blocks or is not a rule.
- C rules block only while the judge passes calibration on its labelled set, each rubric separately. If calibration fails, the rubric stops the run and escalates; it never degrades to advisory.
- The constitution is this file and the files it lists under Parts. It is language-neutral. It states what is required. Adapters (in `adapters/`) bind it on eight axes. A language adapter states how each concept is recognised in one language: file naming, how an element kind is identified (aggregate root, entity, value object, domain error, domain event, use case, contract, handler, mapper), how a dependency is resolved, which APIs are banned, which tools run. A surface adapter states, for one kind of [surface](interfaces.md), how its surfaces are found in the tree, the description format, the tools that validate and compare it, how deprecation is signalled and how use is measured. A runtime adapter states, for one mechanism that runs work again, such as a queue or a scheduler, how it is found in the tree and how [resilience](resilience.md) applies to it. A store adapter states, for one kind of store, how a [store and its stored forms](data.md) are found in the tree, the description format, how data is converted, how a copy is made, protected and restored, and which values count as synthetic. A user interface adapter states, for one kind of user interface, what [accessibility](accessibility.md) requires of it. An agent adapter states, for one agent harness, how what [agent rules](agents.md) require is read from its configuration and how the harness enforces it. An access adapter states, for one platform, how [access](access.md) is observed. A rule whose concept an adapter cannot recognise mechanically is not-assessed, and that stops the run.
- A **contract** is any abstraction with behaviour: interface, protocol, trait, abstract type, function type. A **dependency** is any reference the language resolves to another element: import, type-only reference, re-export, dynamic loading, alias; one that cannot be resolved fails. A **nondeterministic source** is the clock, randomness, the environment, the process, the filesystem, the network, the console.
- If a published standard covers a need, it is referenced with its version; only what is cut or added is written, with the reason.
- The constitution depends on no forge, tracker, CI product or tool. It states the capability required; `gates/forge/` and the adapters bind it.
- Control files are read-only to the builder: the paths listed in Layout / Control paths. A diff touching one stops the run (CTL-1). In the factory they are also mounted read-only, because CTL-1 runs at `pr` and the hook is bypassable. `docs/product.md`, `docs/roadmap.md` and `journeys` are the exception to read-only: the builder proposes a change to them, in a change without production code (DOC-8), and CTL-1 escalates it.
- Limits come from principle (Clean Code, the constitution), never from the state of existing code. A rule applies to the whole tree. A repo adopting a rule that its code violates enters a migration: the violations are listed with an expiry date, set when the rule is adopted (180 days), the list may only shrink, except as [versioning](versioning.md) allows when a release is taken, and a violation past its date blocks. Where meeting a rule needs a new major of a released [surface](interfaces.md), the violation in the old major expires instead when API-4 allows its removal and API-7 finds it unused, provided that by the migration date a newer major meets the rule and a final release marks the old one deprecated.
- A repository whose gate does not yet check every rule lists the others in `pending-rules`, one id and date each, at most 180 days ahead. A listed rule is reported `pending` and does not block until its date has passed. The list may only shrink and no date may move later, except for a rule introduced by the same change. A rule neither checked nor listed is not-assessed.
- A finding that cannot be fixed is never suppressed in code. It is recorded in the file `exceptions` at the root, a control path, one per line: rule, subject, expiry date or `-`, reason. Only a rule that says what may be excepted accepts one. An expired or unused line fails.
- A change a person makes is judged as the builder's: every rule applies to it.
- A rule that fails is retried by the builder at most 3 times, then the run escalates to the human with the failing rule and evidence.
- Each phase runs the test levels assigned to it: `hook` unit; `pr` unit, integration and fuzz; `rc` end to end.
- Principles (no checks): minimal code, simplest implementation, patterns are tools, ties broken by fewer abstractions, fewer dependencies, clearer names, lowest test level that proves the behaviour. They are the tie-break text of JDG-1.

## Parts
The standard repository is judged by its latest final release, never the change under review; its first release is cut by hand.

- [code.md](code.md): architecture and domain, errors, code.
- [tests.md](tests.md): tests at every level, doubles, end to end, release and ship.
- [documentation.md](documentation.md): the documents and their rules.
- [security.md](security.md): secrets, dependencies, analysis, automation, provenance and ASVS.
- [licensing.md](licensing.md): licences and contributions.
- [operation.md](operation.md): telemetry, logs, service level objectives and error budgets.
- [infrastructure.md](infrastructure.md): production.
- [access.md](access.md): who holds which access.
- [interfaces.md](interfaces.md): descriptions, compatibility and retirement of what the product accepts and publishes.
- [resilience.md](resilience.md): failing dependencies, retries, limits and consistency.
- [data.md](data.md): stored forms, recovery and personal data.
- [performance.md](performance.md): latency targets, load and overload.
- [accessibility.md](accessibility.md): use by people with disabilities.
- [versioning.md](versioning.md): releases of the standard and how a product takes them.
- [evidence.md](evidence.md): the signed record each run leaves.
- [cost.md](cost.md): money and time budgets of production and of building a change.
- [agents.md](agents.md): what a run of the builder or the judge can read, reach and do.
- [work.md](work.md): what each change records and proves.
- [flow.md](flow.md): flow of work and goals.

## Layout
Production code lives under `src/main/`, tests under `src/test/`. The layout is fixed: no repo declares it. The adapter maps each element kind to files; `<role>` is free but sits under `in/` or `out/`. The names `main`, `shared`, `composition`, `domain`, `application`, `infrastructure` are reserved and cannot be a module or an aggregate.
```
src/main/main                                    process entry; the only element that depends on composition
src/main/composition/<module>/                   composition root per module; composition/shared/ for cross-cutting wiring (server, pool, logger)
src/main/shared/                                 cross-module kernel: value objects and domain errors only
src/main/<module>/                               one public entry listing use cases and exported domain types
src/main/<module>/domain/<aggregate>/            aggregate root, entities, value objects, errors, events; one public entry
src/main/<module>/domain/shared/                 value objects and errors used by more than one aggregate
src/main/<module>/application/                   use cases (event subscribers are use cases); the contracts they depend on, in units holding only contracts
src/main/<module>/infrastructure/in/<role>/      http, cli, message...: handlers, mappers, one error mapper
src/main/<module>/infrastructure/out/<role>/     persistence, message, clock, config...: implement application contracts; fakes/ inside the role
src/test/{unit,it,e2e,fuzz,doubles,kit}/         unit, it and fuzz mirror src/main by path; contract suites in it/contract/; doubles/ and kit/ hold no tests
```
Not checked by the layout: anything outside `src/`, type-declaration-only files, and generated code, which must be reproducible (the generator command is a control path, CI regenerates and diffs, and only `infrastructure/` may depend on it).

Control paths (CTL-1): `constitution/`, fixtures, limits, baselines, CI and hook configuration, the configuration of every check, formatter, type checker, test runner and mutation tool, the dependency manifest (all keys) and its lock, the registry configuration, the ownership file, the per-layer dependency allowlist, the test kit, `externals`, `journeys`, `SECURITY.md`, `LICENSE`, `licenses`, `access`, `e2e.lock`, the generator list, the DOC-6 long-running declarations, `docs/product.md`, `docs/roadmap.md`, the document templates, `pending-rules`, `exceptions`, `sensitive`, `slo/`, `standard-version`, `verifiers`, `agents`, what an agent environment loads as trusted, the adapter and the checker themselves. The adapter lists the concrete paths for its language. The file `control-paths` at the root holds them, one per line, a trailing `/` covering a folder; the check reads it from the base branch.

## Judge
| id | class | phase | measure | limit |
|---|---|---|---|---|
| JDG-1 | C | pr | design rubric, five anchored questions scored 0/1/2 with cited evidence: could this be smaller with the same clarity; is each DDD building block required by the spec; is each behaviour proven at the lowest level that can prove it; is each business rule owned in one place; is each parameter object a cohesive domain concept and not a bag of unrelated values | any 0 blocks |
| JDG-2 | C | pr | readability rubric, four anchored questions scored 0/1/2 with cited evidence: do comments explain why, not what; does each test name's X and Y match its body; do names reveal intent (what it is, not how it is stored), one word per concept, consistent; does each function do one thing at one level of abstraction and either change state or answer a question, never both | any 0 blocks |
| JDG-3 | C | pr | documentation rubric, four anchored questions scored 0/1/2 with cited evidence: is each fact stated in one place; does the text explain what the code cannot, including what its standard asks to be described; are the decision records with status `accepted` consistent with product.md; is every statement in README.md and docs/development.md consistent with the code and configuration | any 0 blocks |

## Phases
`hook` (pre-push, ≤ 10 s, which [COST-7](cost.md) checks at `pr`): unit tests and static checks. It can be skipped, so no gate.
`pr`: the hook set, integration tests, mutation on changed files, judge. In the factory this verifies a PR before merge.
`main`: nothing is re-run, valid only if the PR was tested against the merge result (branch up to date or merge queue) and direct pushes to main are impossible.
`rc`: an `-rc.N` artifact is cut from main on demand; smoke and all e2e run on it.
`release`: the same artifact (same digest) is promoted to a final version; nothing is rebuilt.
`ship`: deploy to production; only final versions. Going back to a version that already passed `ship` is not a run of this phase: it has its own path, which no rule of `ship` stops.
`nightly`: full mutation, full fuzz, IT-2, drift, external links, dependency vulnerabilities on main.

## Open
gates (the runner that executes the checks per phase and decides; contract with the adapters); adapter specification (per language, surface kind, runtime mechanism, store kind, user interface kind, agent harness, infrastructure and access; lives in `adapters/`); profiles for libraries, frontends and other projects that are not services (the layout fits services only; none until a real need); e2e across repositories (scenario lives in the integration repo); JDG-1, JDG-2, JDG-3, JDG-4, A11Y-3, VER-5 and SEC-13 calibration sets.
