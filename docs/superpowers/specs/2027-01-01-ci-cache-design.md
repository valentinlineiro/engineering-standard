# Reuse the build of main in CI

## Intent

A pull request job takes 112 s and the target is under 60 s. Nothing is reused, so each run builds the dependencies three times: Clippy 14 s, the warm build of `target/gate` 23 s and the release build of the gate 25 s. The gate itself takes 41 s, 34 s of them TST-11.

## Approaches

- **A. Workflow only (chosen):** reuse the dependencies, drop the `fmt` step, and run Clippy in `target/gate` so that the warm build reuses it. Estimated 70 to 75 s.
- **B. A and cheaper tests:** about 65 s. The fixtures test and the secret scanner tests are more than a third of the test time.
- **C. B and TST-11 in parallel with the other rules:** about 60 s, and it puts the 10 s measurement of `hook` at risk.

A is first because B and C would be designed on estimates. Measure A in CI, then decide.

The dependencies travel as an artifact and not through `actions/cache`. A pull request run can write caches of its own, whatever its workflow says on a later commit. A first commit could save a forged gate, a second one revert the workflow, and the run of the second would pass with a clean diff that CTL-1 does not escalate. A run of a pull request cannot add an artifact to a run of `main`.

## Design

- A push to `main` builds from nothing and uploads `gates/target/release` and `gates/target/gate`, kept 30 days.
- A pull request downloads them from the last successful push to `main`, and builds from nothing when there are none.
- The `fmt` step goes: FMT-1 runs `rustfmt` over the product, in a pull request and on a push.
- Clippy with `-D warnings` stays, in `target/gate`.
- The tests a push runs stay in `target/debug`, not handed on: one of them fails when `CARGO_TARGET_DIR` is set. No pull request waits for them.

## Limits

- The pull request that adds this shows no gain: there is no artifact until `main` has run.
- The gain is unmeasured, and the download takes part of it.
- The gate's own crates are rebuilt in every run, because a checkout changes their timestamps. The registry is downloaded in every run.
- A new compiler on the runner, or 30 days without a push to `main`, leaves pull requests building from nothing.
- A hanging test listing still has no timeout. nextest's `global-timeout` does not cover it, so it needs its own change.
