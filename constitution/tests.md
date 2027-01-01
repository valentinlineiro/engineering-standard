# Test and release rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Tests, all levels
| id | class | phase | measure | limit |
|---|---|---|---|---|
| TST-1 | A | hook | use case without a unit test; test without an assertion | 0 |
| TST-2 | A | hook | a test outside `src/test/unit`, `src/test/it`, `src/test/e2e`, `src/test/fuzz` (tests are recognised by the runner configuration); any test in `doubles/` or `kit/`; any non-test logic file in `unit/`, `it/`, `e2e/` or `fuzz/`; a unit, integration or fuzz test whose path does not mirror the module it tests; same test title at more than one level | 0 |
| TST-3 | A | hook | test title not camelCase `shouldXWhenY` (X the result, Y the input), pattern `^should[A-Z]\w*When[A-Z]\w*$`; parameterised titles included | 0 |
| TST-4 | A | hook | any mocking library or API (mocks, spies, stubs with behaviour, module replacement, fake timers); time is an application contract | 0 |
| TST-5 | A | hook | fixed waits (`sleep`, `setTimeout`, polling without a deadline) | 0 |
| TST-6 | A | hook | duration of a unit test above 50 ms; of an integration test above 1 s | 0 |
| TST-7 | B | main | mutation score of each changed domain and application file; nightly of each of them | ≥ 80 %, ratchet |
| TST-8 | A | hook | `skip`, `only`, `todo` or `fixme` in any test file of any level | 0 |
| TST-11 | A | pr | a unit or integration test of a product that fails or does not run | 0 |

A test that fails once has failed, and TST-11 accepts no exception. A test for a platform the gate does not run on does not run. It is not assessed when the tests of a product do not build or cannot be run.

## Fuzz tests
A **fuzz test** lives in `src/test/fuzz/`, mirrors an [inlet](security.md) and calls it with newly generated input for the whole of its time. It **fails** if it stops early or does not call its inlet, on a crash, on an outcome that is neither a success nor a declared error, or on an input not answered within 1 s. A declared error is a domain or application error, or one the interface description names; the error mapper's answer to an unknown error is not one. An input that made it fail is kept, as text in the test's file, and run first ever after. A change **reaches** an inlet when it touches the inlet, anything it depends on or its fuzz test.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| TST-9 | A | pr | an inlet with no fuzz test, or one that lost a kept input | 0 |
| TST-10 | A | nightly | a fuzz test failing within its own 10 minutes | 0 |
| TST-12 | A | main | a fuzz test of the inlets the change reaches failing or not running, which share 60 s, or longer where that is needed for at least 1 s each | 0 |

A tree on which TST-12 failed stays failed whatever a later run of it finds, and a later tree passes only with the failing input kept.

[NISTIR 8397](https://www.nist.gov/publications/guidelines-minimum-standards-developer-verification-software) counts fuzzing among the least a developer verifies; [ClusterFuzzLite](https://google.github.io/clusterfuzzlite/running-clusterfuzzlite/github-actions/) runs it on each change and on a schedule. The times are this constitution's own.

## Unit tests
| id | class | phase | measure | limit |
|---|---|---|---|---|
| UT-1 | A | hook | an application contract passed as an argument that is not an instance of a double from `src/test/doubles/` or of a class in a `fakes/` folder of `src/main/infrastructure/out/`; use case not called directly by the test | 0 |
| UT-2 | A | hook | body shape: `expected`, then `result`, then one strict equality of both, and nothing else; `result` is one call of the code under test, or the test kit's standard error capture, followed only by what reads its outcome, so one case a test; `expected` depends on `result`; partial or asymmetric equality; any interaction assertion (that a call happened) | exactly this shape |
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
| REL-14 | A | rc | an `-rc.N` of a commit whose tree has a `main` rule, not pending, that has not passed | 0 |
| REL-2 | A | release | final version whose digest is not an RC digest with a green record of its e2e and of every other `rc` rule | 0 |
| REL-3 | A | ship | production receiving a prerelease version or a digest without REL-2; deployment by any path other than the verifying tool | 0 |
| DRIFT-1 | A | nightly | scheduled unit, integration and e2e run on main fails | exit 0 |
