# SEC-1 check: design

## Intent
The gate stops a secret in the tree or in the history. Checked rules go from 32 to 33.

## Approaches
- **A. `gitleaks` 8.30.1.** Stable; feature complete, so its detection rules stop growing.
- **B. `betterleaks` 2.0.3 (chosen).** Same authors, maintained, MIT; a young major version, kept behind a contract.
- **C. `trufflehog`.** Verifies a secret by sending it to its provider; AGPL.

## Measured
On this repository, history of `HEAD` with merges and messages: no finding, under 1 s. On a throwaway repository, what a plain `betterleaks git` run misses or lets through:
- **Skipped paths:** the default configuration never reads lock files, `node_modules`, `go.sum`, images, SVG or some `vendor/` paths. A child configuration cannot remove that list.
- **Merge resolutions:** a secret added while resolving a merge is not scanned.
- **Allow comments:** `betterleaks:allow` and `gitleaks:allow` hide a finding.
- **Staged files, shallow clones:** staged content is not scanned; a shallow clone ends clean.
- **Exit code:** 1 both for findings and for a scan that could not run.

Ignore files and configuration in the scanned repository are not loaded.

## Design
- **What is scanned:** every commit reachable from `HEAD`, with merges, commit messages and tag messages; and the index content of each staged file.
- **Configuration:** the gate takes `betterleaks config show`, removes the global `prefilter` and passes the result. Nothing from the repository or from `BETTERLEAKS_*` variables reaches the tool; allow comments are off.
- **No network:** nothing is validated against a provider.
- **Judgement:** each finding outside the root `fixtures/` and `gates/fixtures/` is a violation. It names the rule of the tool, the path and the commit, never the value.
- **not-assessed:** the tool is missing or not the pinned version, the clone is shallow, the report does not say the scan is complete, or a blob was skipped for its size.
- **Exceptions:** `SEC-1`, then the SHA-256 of the secret, `-`, and the reason. One line covers that value everywhere. The hash is public, which is safe only because the rule accepts a revoked secret or a false positive.

## Where things live
A `Scanner` contract in the application, its `betterleaks` adapter in `infrastructure/out/`, the judgement in the domain. `adapters/secrets/` holds the pinned version and the checksum of the archive; CI installs it and compares both. The integration test builds its secret while it runs, so no fixture holds one. `SEC-1` leaves `pending-rules`.

## Non-goals
Validating or revoking secrets; rewriting history; secrets outside the repository (SEC-15); branches and stashes not reachable from `HEAD`.

## Gaps that stay
Detection is by known formats and entropy, so a password of low entropy passes. Git notes are not scanned. The release checksum is compared, not its sigstore signature.

## After review
The adversarial review reproduced committed secrets that passed. Scanning the patches is not enough, so the design changed:

- Every version of every file reachable from `HEAD`, and every staged one, is also scanned in full at its own path. This finds binary files, a secret moved out of `fixtures/` and one whose context arrived in an earlier commit.
- UTF-16 with a byte-order mark is rewritten as UTF-8 first.
- Every path is scanned as content. A path that holds a secret is reported as `(a path holding a secret)`, never written.
- The gate's own `git` calls ignore replace refs.
- The tool gets `PATH` and `HOME` and no other variable.

Gaps that remain:
- UTF-16 without a byte-order mark is not read.
- The copies of all versions are held in memory and written to a temporary folder: the cost grows with the history.
- A clone made with `--shared` or `--reference` is not-assessed.
- A secret in a tag message is labelled as a staged commit message.
- A tool failure shows its whole log.
- An exception with an uppercase hash is accepted and matches nothing.
- An interrupted run leaves its temporary folder, readable by its owner only.
