# TST-11: a written test that does not run

## Intent

TST-11 judges the tests the runner reports. A test that is written and never selected is reported by nobody, so the change passes with it: a file no `mod` declares, a file outside `src/test/<level>/`, a level with no test target, `harness = false`, a `cfg` or feature that is off, `#[ignore]`.

## Rule

In [tests.md](../../../constitution/tests.md), TST-11 becomes:

| id | class | phase | measure | limit |
|---|---|---|---|---|
| TST-11 | A | pr | a unit, integration or fuzz test of a product that fails or does not run | 0 |

No exception. A test for a platform the gate does not run on does not run, and blocks.

## Gate

- Written: each test the gate already reads in a file under `src/test/unit`, `it` or `fuzz` of a product.
- Ran: the outcomes of the run TST-11 and LOOP-2 already share.
- A written test ran when an outcome of the same product and level is under the module its file mirrors, and in no module of another test file, and its title is one of the parts after the module, so that a parameterised case and an inline module count. The runner names a test after its file: the module of its target's root is put in front.
- A test with no title, made by a macro, ran when any outcome of its file's module exists.
- One violation for each: the path of the file, and `<title> did not run`.
- Not assessed when TST-11 already is: a product that cannot run.
- Fixtures stay as they are: a `.fail` fixture gives one violation. `TST-11.pass` proves that the names of the real runner match, and the unit tests prove the comparison.

## Limits

False passes:

- Two tests of one title in one file, in different inline modules, one of them off: the other vouches for it.
- A test without a title among others of its module is not told apart.
- A `harness = false` target that prints a forged list is believed.

False blocks, each cleared by changing the code:

- A test file mounted under another name with `#[path]`.
- A test written only as data, inside `quote!` or `stringify!`.
- An `rstest_reuse` `#[template]`, which is not a test by itself.
- A `fuzz_target!` file: nextest does not run it. A fuzz test is a `#[test]` under `src/test/fuzz`.
- A target whose root is a file other than `main.rs` or `mod.rs` and that declares sibling modules.
- Locally, a test that is staged and not committed.

## Cost to apply

Nothing to write and no test run added. A repository with an unrun test has to run it or delete it; this one has none (1078 written, 1078 listed on 2027-01-01).

## Approaches

- **Compare written with ran** (chosen): one comparison of two lists the gate holds, whatever the cause.
- **Judge the structure** (manifest, `mod`, attributes): one rule per cause, and an unforeseen cause passes.
- Asking the runner for its list was dropped: it holds only what compiles, so an orphan file is absent from both.
