# TST-11: a test of a product that fails

## Intent

No rule blocks a failing test that nothing cites. LOOP-2 judges the tests a change record cites and LOOP-6 the tests of the trace. This repository is covered by a `cargo test` step of its CI, which the standard does not ask of a product.

## Rule

In [tests.md](../../../constitution/tests.md), "Tests, all levels":

| id | class | phase | measure | limit |
|---|---|---|---|---|
| TST-11 | A | pr | a unit, integration or fuzz test of a product that fails | 0 |

Not assessed: the tests of a product do not build or cannot be run.

It accepts no exception. A test that fails once has failed: there is no retry. End to end tests stay with E2E-1, and a skipped test with TST-8.

NISTIR 8397 counts automated testing among the least a developer verifies. Neither it nor SSDF PW.8 was found to state that all tests pass before a change is merged, so the limit is this constitution's own.

## Gate

- The products are the folders with a `Cargo.toml` outside `src/`, the ones the other rules judge, whether or not the change touches them.
- The tests of each product run once, with the runner LOOP-2 already uses. TST-11 and LOOP-2 read the same outcomes.
- A product that cannot run leaves TST-11 not assessed. LOOP-2 still judges evidence in the other products.
- One violation for each failing test: its product and level, then its module and title.
- A product with no test target passes. TST-1 judges a missing test.
- A product the runner refuses (a `.cargo/config` or a toolchain file below the root) is not assessed.
- Fixtures `gates/fixtures/TST-11.pass` and `.fail`.

## CI of this repository

The `cargo test` step runs on push only, where the gate runs `hook` and so no test.

## Cost to apply

A product writes nothing. It pays the run time of its tests in `pr`, inside the limit of COST-8, which is to fall to 60 s. Here it adds no test run, since LOOP-2 already runs them, and removes one.

## Approaches

- **A new rule, picked.** Small, and it reuses the runner.
- Widen LOOP-6 to every test. One rule fewer, but it mixes "tests pass" with "what was proven stays", and needs the whole trace at once.
- Leave it to the CI of the product. Free, but the standard does not stop itself.

## Not in this change

LOOP-6 and the trace.
