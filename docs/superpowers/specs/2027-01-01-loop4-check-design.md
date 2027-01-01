# LOOP-4 check

## Intent
A fix of a defect must carry a test that sees the defect. LOOP-2 only asks that the cited test passes, so a test that would have passed before the fix is accepted today.

## Approaches
- **A (picked): the change's tree with the base's production code.** Tests, fixtures, `mod` declarations and manifests are already in place.
- B: the base's tree with only the cited tests on top. Unrelated tests could not break the build, but the gate would have to work out which `mod` lines and dependencies each cited test needs.

## What the check does
It applies to a change whose record says `source.defect: true` and that touches production code: a path under a product's `src/main/`, which is not inside its sources or fixtures.

1. In a clone of the committed tree, each touched product's `src/main/` is replaced by the one of the base commit.
2. The tests of the products the record cites run there, only at the levels it cites, with the gate's runner configuration.
3. The change passes when at least one test cited as evidence, by file or by file and title, fails an assertion or panics in production code. A cited rule id or other path does not count.

An assertion failure is a failed test whose failure has a line starting with `assertion `, as `assert!`, `assert_eq!` and `assert_ne!` panic without a message of their own. A panic counts when it names a relative path under `src/main/`, as the base code raises on the crash a fix removes. A build failure, a panic raised elsewhere or a test that did not run counts for neither.

## Outcomes
| case | outcome |
|---|---|
| a cited test fails an assertion, or panics in production code, on the base code | pass |
| every cited test passes on the base code | violation |
| the tests do not build on the base code | violation, saying so and that the test must use an interface the base already had |
| no test is cited | violation |
| the run cannot start or writes no report for another reason | not assessed |

## Proof by fixture
A fix proven by a fixture cites the test that judges the fixture pairs (`shouldMisjudgeNothingWhenEveryCheckedRuleHasFixtures`). With the base's production code it misjudges the new fixture and fails its assertion. The gate builds no older copy of itself.

## Constraints
- A tree with no change marked `defect` costs nothing more. A marked one costs one more build and run.
- The run without the fix builds in a target folder of its own: Cargo tells what to rebuild by the time of a file, and with a clock that steps back, as under WSL, it kept the fixed library.
- The rest of LOOP-4 is unchanged; `pending-rules` loses its line and the rule gets `gates/fixtures/LOOP-4.pass` and `.fail`.

## Known limits
- One test that does not build on the base code blocks every cited level of its product, not only itself.
- A fix of a hang is not seen: a test ended by the timeout tells of no panic.
- The manifest is the change's and the sources the base's: a fix that drops a dependency the base code used does not build there.
- A fix outside `src/main/`, as in `build.rs`, is not judged.
- A marked change run again on one machine reuses `gate-unfixed`; a clock that steps back between two such runs can keep the build of the first.
- A vulnerability in a dependency is exempt by the rule. A fix that only moves the dependency touches no production code and is not judged; one that also changes code is asked for a test, because the record cannot say which vulnerability it is.
- `assert!(condition, "own message")` is not seen as an assertion.
- Only Rust products, as LOOP-2.

## Left to the builder
How the runner takes the base commit, how an outcome says it failed an assertion, and where the defect mark is held.
