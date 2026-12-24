<!-- Status: working draft, core v3. Numeric limits derive from principle, never from the state of existing code. -->

# Engineering Constitution — hard core

Goal: human on the loop. The system must stop itself; the human supervises, not approves each step.

## Conventions

- **A** deterministic: pass or fail. **B** number against a limit or a ratchet baseline (may only improve). **C** judge rubric. Every A, B and C blocks.
- A rule is one check with one id. Every A/B check has `fixtures/<id>.pass` and `fixtures/<id>.fail`; the check must accept the first and reject the second.
- Anything that cannot be assessed stops the run and escalates. `not-assessed` is never clean and never a warning.
- There are no warnings. A limit either blocks or is not a rule.
- C (JDG-1, JDG-2, JDG-3) block only while the judge passes calibration on its labelled set, each rubric separately. If calibration fails, the rubric stops the run and escalates; it never degrades to advisory.
- This document is language-neutral. It states what is required. The language adapter (in `adapters/`) states how each concept is recognised in one language: file naming, how an element kind is identified (aggregate root, entity, value object, domain error, domain event, use case, contract, handler, mapper), how a dependency is resolved, which APIs are banned, which tools run. A rule whose concept the adapter cannot recognise mechanically is not-assessed, and that stops the run.
- A **contract** is any abstraction with behaviour: interface, protocol, trait, abstract type, function type. A **dependency** is any reference the language resolves to another element: import, type-only reference, re-export, dynamic loading, alias; one that cannot be resolved fails. A **nondeterministic source** is the clock, randomness, the environment, the process, the filesystem, the network, the console.
- If a published standard covers a need, it is referenced with its version; only what is cut or added is written, with the reason.
- This document depends on no forge, tracker, CI product or tool. It states the capability required; `gates/forge/` and the adapters bind it.
- Control files are read-only to the builder: the paths listed in Layout / Control paths. A diff touching one stops the run (CTL-1). In the factory they are also mounted read-only, because CTL-1 runs at `pr` and the hook is bypassable. `docs/product.md`, `docs/roadmap.md` and `journeys` are the exception to read-only: the builder proposes a change to them, in a change without production code (DOC-8), and CTL-1 escalates it.
- Limits come from principle (Clean Code, the constitution), never from the state of existing code. A rule applies to the whole tree. A repo adopting a rule that its code violates enters a migration: the violations are listed with an expiry date, set when the rule is adopted (180 days), the list may only shrink, and a violation past its date blocks. Nothing stays frozen forever.
- A rule that fails is retried by the builder at most 3 times, then the run escalates to the human with the failing rule and evidence.
- Each phase runs the test levels assigned to it: `hook` unit; `pr` unit and integration; `rc` end to end.
- Principles (no checks): minimal code, simplest implementation, patterns are tools, ties broken by fewer abstractions, fewer dependencies, clearer names, lowest test level that proves the behaviour. They are the tie-break text of JDG-1.

## Layout
Production code lives under `src/main/`, tests under `src/test/`; the two never mix. The layout is fixed, so nothing about it is declared per repo. The adapter maps each element kind to files; `<role>` is free but sits under `in/` or `out/`. The names `main`, `shared`, `composition`, `domain`, `application`, `infrastructure` are reserved and cannot be a module or an aggregate.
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
src/test/{unit,it,e2e,doubles,kit}/              unit and it mirror src/main by path; contract suites in it/contract/; doubles/ and kit/ hold no tests
```
Not checked by the layout: anything outside `src/`, type-declaration-only files, and generated code, which must be reproducible (the generator command is a control path, CI regenerates and diffs, and only `infrastructure/` may depend on it).

Control paths (CTL-1): this document, fixtures, limits, baselines, CI and hook configuration, the configuration of every check, formatter, type checker, test runner and mutation tool, the dependency manifest (all keys) and its lock, the registry configuration, the ownership file, the per-layer dependency allowlist, the test kit, `externals`, `journeys`, `e2e.lock`, the generator list, the DOC-6 long-running declarations, `docs/product.md`, `docs/roadmap.md`, the document templates, the adapter and the checker themselves. The adapter lists the concrete paths for its language.

## Architecture and domain
| id | class | phase | measure | limit |
|---|---|---|---|---|
| ARC-1 | A | hook | dependency graph by fixed path: `domain` depends only on the language's standard core and itself, without nondeterministic sources (time, randomness and the environment come through application contracts); `application` depends on `domain` and `shared`, without nondeterministic sources; `infrastructure` depends on `application`, `domain` and `shared`; `in/` never depends on `out/` and `out/` never on `in/`; `composition` depends on `src/main` except `fakes/`; only `main` depends on `composition`; `main` depends only on `composition`; modules see each other only as MOD-1 says; external dependencies in domain and application only from the per-layer allowlist; production never depends on `src/test/` | 0 violations |
| LAY-1 | A | hook | a source unit under `src/` outside the layout paths | 0 |
| LAY-2 | A | hook | a contract (any type with callable members, including function-typed properties) declared in `src/main` outside `domain/` and `application/`, unless private to its unit; a contract declared in `domain/` and implemented by `infrastructure/`; logic in a unit of `application/` meant to hold only contracts | 0 |
| LAY-3 | A | hook | a public class in `infrastructure/out/` that implements no application contract (mappers and helpers are private); the public entry of an aggregate exposing anything but the root, value objects, errors and events; an entity used outside its aggregate; a value object with mutable state or an external dependency | 0 |
| SUP-1 | A | hook | a suppression: any comment or annotation that disables, ignores or relaxes a lint, type, format, coverage or mutation check, or an unchecked cast that silences the type checker | 0 |
| CTL-1 | A | pr | a diff touching a control path, counting both sides of a rename or move, stops the run and escalates to the human; the builder cannot approve it. Fixture: a diff that edits a check's own configuration | 0 |
| MOD-1 | A | hook | a dependency on another module other than its public entry (allowed only from `infrastructure/` and `composition`); a dependency on `src/main/shared/` that is not a value object or domain error; a cycle between modules | 0 |
| NAME-1 | A | hook | a single-letter name other than `i`, `j`, `k` as a loop index or as the parameter of a one-expression lambda | 0 |
| DEM-1 | A | hook | in domain and application, a chain of 4 or more member accesses (external payloads are converted to own types at the boundary, where this does not apply) | 0 |
| NUL-1 | A | hook | in domain and application, a null value returned, accepted or stored; absence is the one absence value or type the adapter fixes; null lives only in boundary adapters | 0 |
| CLS-1 | A | hook | a class with more than 5 public methods, more than 100 lines or more than 4 instance fields | 0 |
| DOM-1 | A | hook | the aggregate root without a non-public constructor and a public factory (creation and rehydration); an entity created outside its aggregate; an exported function that creates one | 0 |
| DOM-2 | A | hook | a domain event that no use case takes as its input; value objects wrapping one primitive with no validation or behaviour | 0 |
| UC-1 | A | hook | a unit of `application/` that holds other than one use case, or a use case with more than one public entry point; a use case that depends on another use case; new names Manager, Helper, Utility, generic Service, Coordinator, Facade, Workflow, Saga | 0 |
| OCP-1 | A | hook | in domain and application, a runtime type test, or a branch chain on a type discriminant (a property of a value whose type is a closed set of variants, or an own enumeration); an exhaustive branch over an external input is allowed only in a mapper in `infrastructure/` | 0 |
| INT-1 | A | hook | an interface with more than 5 methods | 0 |
| INH-1 | A | hook | a production class that extends a concrete class (composition over inheritance); exempt the language's base error type and the one domain error base | 0 |
| CMP-1 | A | hook | creation of an `infrastructure/` class outside `src/main/composition/` and `src/test/` (including by reflection or factory); in `composition/` any control flow: branch, loop, conditional or short-circuit expression, error handling, callback, collection iteration; reading the environment outside `infrastructure/out/config/` | 0 |
| DLV-1 | A | hook | an element of `infrastructure/in/` other than a mapper with cyclomatic complexity above 3, or calling more than one use case; a mapper that calls a use case or `out/` | 0 |

## Errors
| id | class | phase | measure | limit |
|---|---|---|---|---|
| ERR-1 | A | hook | domain error without a literal stable `code`; raising a generic untyped error, or a domain error without the stable `code`, in domain or application | 0 |
| ERR-2 | A | pr | contract suite throws every domain error and an unknown error through every `infrastructure/in/` role: response carries `code` and `message`, an explicit status where the transport has one, a generic fallback, no stack, no class name | 0 failures |
| ERR-3 | A | hook | catch-and-format of errors outside the error mapper in `infrastructure/in/`; error handling in `infrastructure/out/` that does anything but raise a domain or application error; an empty handler or a swallowed error anywhere | 0 |

## Code
| id | class | phase | measure | limit |
|---|---|---|---|---|
| CC-1 | A | hook | one check configuration over the whole tree: function length above 20 lines; cyclomatic complexity above 10; nesting depth above 2; more than 1 parameter; duplicated code | 0 |
| PAR-1 | A | hook | boolean parameter; variadic, optional or default parameter; a sole object parameter typed inline instead of by a named type from the same layer or a lower one; a function that mutates its parameter; exempt only a signature imposed by a type declared outside the repo (library callbacks). Constructors count: dependencies travel in one named type | 0 |
| MIN-1 | A | pr | a single-implementation contract, except an application contract that a use case uses and a non-fake `infrastructure/out/` class implements; an application contract with no use-case user or no non-fake `out/` implementation; pass-through wrappers, unread config keys, unused exports or variables | 0 new |
| COM-1 | A | hook | commented-out code; a comment restating the next symbol | 0 |
| COM-2 | A | hook | journal, attribution, closing-brace and banner comments (`// ----`); `TODO`, `FIXME`, `HACK` without an issue reference | 0 |
| FUN-1 | A | hook | a function containing error handling in which the handling is not its only statement | 0 |
| NAME-2 | A | hook | the names `temp`, `tmp`, `obj`, `thing`, `stuff`, `foo`, `bar`; the suffixes `Info`, `Data`, `Impl`; numbered series (`a1`, `a2`) | 0 |
| NAME-3 | A | hook | encodings: an `I` prefix on interfaces, `m_`, Hungarian notation | 0 |
| MAG-1 | A | hook | in production code, a numeric literal other than -1, 0 or 1 outside a named constant | 0 |
| FMT-1 | A | hook | the formatter check fails, or a unit exceeds 200 lines | 0 |
| WF-1 | A | pr | production change in domain or application without a test change in the same diff | 0 |
| WF-2 | A | pr | files changed outside the scope declared by the definer | 0 |
| DEP-1 | A | pr | dependency added without a justification in the spec | 0 |

## Documentation
The human approves changes of intent, not routine steps: intent is written in control paths, progress is read from the tracker and never written. These checks are language-neutral and live in `gates/`.

| file | standard | cut or added |
|---|---|---|
| `README.md` | Standard Readme, `spec.md` at bef4320 | cut: matching the forge's description (tool binding); example code linted as project code (not language-neutral); external links move to DOC-4; requirements about meaning move to JDG-3 |
| `docs/development.md` | arc42 9.1.3: `Context and Scope`, `Deployment View`, `Cross-cutting Concepts`, `Risks and Technical Debts` | cut: what product.md, this document, the tests or the decision records already hold |
| `docs/decisions/NNNN-*.md` | MADR 4.0.0 | added: an accepted record is superseded, never edited, to keep the history of why |
| `docs/product.md` | req42 2.0.2: `Business Goals`, `Stakeholder`, `Scope`, `Quality Requirements`, `Constraints`, `Domain Terminology`, `Risks & Assumptions` | cut: backlog (tracker), supporting models, assets, teams (nothing checks them). Added: `Non-goals` as a subsection of `Scope`, so the builder knows what to refuse; a `Critical Journeys` section, for E2E-2 |
| `docs/roadmap.md` | req42 2.0.2: `Roadmap` | cut: dates, replaced by order, since an expired date forces an approval that changes no intent. Added: each item names its goal and its work item; a finished item is not removed for being finished |

Goals carry ids `G-<n>` and critical journeys ids `J-<n>`. A section with nothing to say reads `None, because <reason>`. Templates derived from arc42 and req42 keep their attribution and CC BY-SA 4.0 licence.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| DOC-1 | A | hook | `README.md` lacks a section its standard requires, has sections out of order or mistitled, lacks the table of contents the standard requires, has a short description of 120 characters or more, or a `License` section without an SPDX identifier, `UNLICENSED` or `SEE LICENSE IN <filename>`, plus an owner, or not last | 0 |
| DOC-2 | A | hook | `development.md`, `product.md`, `roadmap.md` or a decision record lacks a heading named above (decision record: `Context and Problem Statement`, `Considered Options`, `Decision Outcome`, and a `status`), has an empty section or template text; a roadmap item without an existing goal id and a work item; `product.md` without a goal id or a journey id | 0 |
| DOC-3 | A | hook | a relative link target that does not resolve, outside accepted, deprecated and superseded decision records | 0 |
| DOC-4 | A | nightly | an external link answering 404 or 410, outside the records DOC-3 skips; any other failure to reach it is not-assessed | 0 |
| DOC-5 | A | pr | a decision record that is accepted on the base branch is deleted, renamed or edited, other than `status` to `deprecated` or `superseded by ADR-NNNN` and its `date` | 0 |
| DOC-6 | A | pr | README `Install` or `Usage` without a shell block; a fenced block there with no language; a shell block that, run in a disposable environment without secrets, does not exit 0, or, if declared long-running, does not pass its declared readiness check within its declared time; a discarded exit status | 0 |
| DOC-7 | A | hook | journey ids in `docs/product.md` differ from those in `journeys` | 0 differences |
| DOC-8 | A | pr | one diff touches `docs/product.md` or `docs/roadmap.md` together with anything under `src/` | 0 |

## Tests, all levels
| id | class | phase | measure | limit |
|---|---|---|---|---|
| TST-1 | A | hook | use case without a unit test; test without an assertion | 0 |
| TST-2 | A | hook | a test outside `src/test/unit`, `src/test/it`, `src/test/e2e` (tests are recognised by the runner configuration); any test in `doubles/` or `kit/`; any non-test logic file in `unit/`, `it/` or `e2e/`; a unit or integration test whose path does not mirror the module it tests; same test title at more than one level | 0 |
| TST-3 | A | hook | test title not camelCase `shouldXWhenY` (X the result, Y the input), pattern `^should[A-Z]\w*When[A-Z]\w*$`; parameterised titles included | 0 |
| TST-4 | A | hook | any mocking library or API (mocks, spies, stubs with behaviour, module replacement, fake timers); time is an application contract | 0 |
| TST-5 | A | hook | fixed waits (`sleep`, `setTimeout`, polling without a deadline) | 0 |
| TST-6 | A | hook | duration of a unit test above 50 ms; of an integration test above 1 s | 0 |
| TST-7 | B | pr | mutation score on changed domain and application files; nightly on all of them | ≥ 80 %, ratchet |
| TST-8 | A | hook | `skip`, `only`, `todo` or `fixme` in any test file of any level | 0 |

## Unit tests
| id | class | phase | measure | limit |
|---|---|---|---|---|
| UT-1 | A | hook | an application contract passed as an argument that is not an instance of a double from `src/test/doubles/` or of a class in a `fakes/` folder of `src/main/infrastructure/out/`; use case not called directly by the test | 0 |
| UT-2 | A | hook | body shape: `expected`, then `result` (a direct call, or the test kit's standard error capture), then exactly one strict equality of both; `expected` depends on `result`; partial or asymmetric equality; any interaction assertion (that a call happened) | exactly this shape |
| UT-3 | A | hook | I/O in the dependency closure of a unit test (network, filesystem, subprocess, database driver, containers) | 0 |
| UT-4 | A | hook | control flow in a test body; test inheritance; module-level mutable state | 0 |

## Test doubles
| id | class | phase | measure | limit |
|---|---|---|---|---|
| DBL-1 | A | hook | a double (fakes excepted, see DBL-2) with control flow, callbacks, or calls outside the allowlist (get, put, contains, remove on an in-memory map; append to a list; field access; simple arithmetic) | 0 |
| DBL-2 | A | hook | a double that needs logic outside a `fakes/` folder; a fake, or any application contract with more than one implementation, without a contract suite shared by all of them; fakes are source code and obey every rule | 100 % |

## Integration tests
| id | class | phase | measure | limit |
|---|---|---|---|---|
| IT-1 | A | pr | for every application contract in the slice, a double or a non-production adapter instead of the production adapter on its real engine, unless the contract is listed in `externals`; state seeded outside the test (setup shared across tests, module scope, shared fixture); contract suites in `it/contract/` are exempt, they exist to run both implementations | 0 |
| IT-2 | A | nightly | result differs when the suite runs shuffled twice or each test runs alone | 0 differences |

## End to end, release and ship
| id | class | phase | measure | limit |
|---|---|---|---|---|
| E2E-1 | A | rc | an e2e that depends on `src/main`; retries above 0; a surface without a declared driver (web: a driver of a real browser; CLI: terminal driver on the real binary, API: a client against the deployed RC); environment not deployed as in production; other repos not pinned in `e2e.lock` to RC or final versions | 0 |
| E2E-2 | A | rc | declared critical journeys without at least one e2e | 0 |
| REL-1 | A | rc | e2e run against anything but an immutable `-rc.N` artifact with a recorded digest; RC that does not build and start | 0 |
| REL-2 | A | release | final version whose digest is not an RC digest with a green e2e record | 0 |
| REL-3 | A | ship | production receiving a prerelease version or a digest without REL-2; deployment by any path other than the verifying tool | 0 |
| DRIFT-1 | A | nightly | scheduled unit, integration and e2e run on main fails | exit 0 |

## Judge
| id | class | phase | measure | limit |
|---|---|---|---|---|
| JDG-1 | C | pr | design rubric, five anchored questions scored 0/1/2 with cited evidence: could this be smaller with the same clarity; is each DDD building block required by the spec; is each behaviour proven at the lowest level that can prove it; is each business rule owned in one place; is each parameter object a cohesive domain concept and not a bag of unrelated values | any 0 blocks |
| JDG-2 | C | pr | readability rubric, four anchored questions scored 0/1/2 with cited evidence: do comments explain why, not what; does each test name's X and Y match its body; do names reveal intent (what it is, not how it is stored), one word per concept, consistent; does each function do one thing at one level of abstraction and either change state or answer a question, never both | any 0 blocks |
| JDG-3 | C | pr | documentation rubric, four anchored questions scored 0/1/2 with cited evidence: is each fact stated in one place; does the text explain what the code cannot, including what its standard asks to be described; are the decision records with status `accepted` consistent with product.md; is every statement in README.md and docs/development.md consistent with the code and configuration | any 0 blocks |

## Phases
`hook` (pre-push, ≤ 10 s): unit tests and static checks. A convenience: skipping the hook is possible, so it is not a gate.
`pr`: the hook set, integration tests, mutation on changed files, judge. In the factory this is the verification before the PR is merged.
`main`: nothing is re-run, valid only if the PR was tested against the merge result (branch up to date or merge queue) and direct pushes to main are impossible.
`rc`: an `-rc.N` artifact is cut from main on demand; smoke and all e2e run on it.
`release`: the same artifact (same digest) is promoted to a final version; nothing is rebuilt.
`ship`: deploy to production; only final versions.
`nightly`: full mutation, IT-2, drift, external links.

## Open
gates (the runner that executes the checks per phase and decides; contract with the adapters); adapter specification (per language: element kinds, dependency resolution, banned APIs, tools; lives in `adapters/`); profiles for libraries, frontends and other projects that are not services (the layout fits services only; none until a real need); e2e across repositories (scenario lives in the integration repo); JDG-1, JDG-2 and JDG-3 calibration sets; the builder's retry budget.
