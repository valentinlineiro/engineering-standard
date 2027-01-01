# Evidence that passed

Check LOOP-2: a done criterion that names no evidence, or evidence that does not exist or
did not pass. The gate runs the tests itself, so the result is of the tree it judges.

## Approaches

1. The gate runs the tests on that tree, through an adapter. Chosen.
2. CI runs the tests and hands the gate a report. Simpler, but the gate would believe a
   file that the builder can write.
3. The gate only looks for the test. Almost free, but nothing is proved to have passed.

## Evidence

The evidence of a criterion is one of these. Anything else does not exist.

| Written as | Stands when |
|---|---|
| `<test file> <title>` | that test ran and passed |
| `<test file>` | the file holds a test, and all of them passed |
| `<rule id>` | the rule passed in this run; not a LOOP or JDG rule |
| `<path>` | the change touches it, and touches nothing under `src/` |

The change record is never evidence.

**New:** where a change touches anything under `src/`, each criterion cites a test or a
rule. A document cannot show that code does what is asked. `constitution/work.md` says so.

## Design

- Judged at `pr`, on the record the change adds. A test that is skipped did not pass.
- A test file of `<product>/src/test/<level>/<path>.rs` is the module `<path>` of the test
  target `<level>`, with `mod` dropped from its end. TST-2 already requires the mirror, so
  the adapter reads no source to match a file with a result.
- The Rust adapter runs `cargo nextest`, pinned and checksummed like the secret scanner,
  on the staged copy Clippy already uses, with the gate's own configuration: no retries,
  and a JUnit report. The gate reads JUnit, which most test runners can write.
- LOOP-2 is not assessed, and so blocks, where the tool is missing, the tests do not
  build, or the report cannot be read.
- `pr` only. The `hook` run does not run tests.

## Not checked

- Whether a test proves its criterion: JDG-4 judges that.
- COST-8 cannot be cited: it is judged after LOOP-2.
- A cited test file counts the tests of its child modules, and an ignored test is not
  reported, so TST-8 is what blocks it.
- A rule is cited as it stood before the exceptions were applied, so an excepted rule and
  the EXC rules do not count.
- An end to end test runs at `rc`. At `pr` its file is accepted if the change touches it.
- A failing test that nothing cites. No rule blocks on it: LOOP-6 covers the trace, and a
  new test joins the trace only after the merge. The `cargo test` step therefore stays in
  CI, and the tests run twice until LOOP-6 is checked and the gap is closed.

## Cost to apply

One build and run of the tests in each `pr` run. Here about 11 s warm on a developer's
machine and about 20 s on the runner, against the 10 minutes of COST-8; CI warms the
gate's build as it does for Clippy. A product installs one more pinned tool. The new
requirement asks for a test or a rule where a document was enough.

## Delivery

One change: the check and its adapter, the fixtures, the rule text, the tool in CI, and
LOOP-2 out of `pending-rules`.
