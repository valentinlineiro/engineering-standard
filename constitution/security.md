# Security rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Security
| id | class | phase | measure | limit |
|---|---|---|---|---|
| SEC-1 | A | hook | a secret in the tree or in the history | 0 |
| SEC-2 | A | pr | a dependency, direct or transitive, with a published vulnerability or published as malicious | 0 |
| SEC-3 | A | pr | a static security analysis finding | 0 |
| SEC-4 | A | pr | an automation job whose permissions are not declared, or that declares a write permission or a secret without its reason; untrusted metadata, such as a branch name or a title, used unsanitised in a job; a change not yet accepted running where it can read a secret, the forge settings being part of the evidence | 0 |
| SEC-5 | A | ship | deploying an artifact whose build provenance is missing, or does not verify as signed by the expected hosted build platform, for this repository, from a commit on main, for the deployed digest | 0 |
| SEC-6 | A | rc | no ASVS level of at least 1 declared under `Quality Requirements` in `docs/product.md`, or a requirement of that level or below with neither evidence in `asvs` nor an exception | 0 |
| SEC-7 | A | nightly | a dependency of main, direct or transitive, with a published vulnerability or published as malicious | 0 |

A rule whose tool cannot run is not-assessed. The adapter states the vulnerability source and how fresh it must be. The checks skip the files under the root `fixtures/` and `gates/fixtures/`, which hold deliberate violations.

## Standards
| standard | rules |
|---|---|
| [OSPS Baseline](https://baseline.openssf.org/versions/2026-08-28) v2026.08.28: BR-07.01 | SEC-1 |
| OSPS Baseline: VM-05.03, without its written policy, since the limit is the policy | SEC-2, SEC-7 |
| OSPS Baseline: VM-06.02 | SEC-3 |
| OSPS Baseline: AC-04, BR-01.01, BR-01.03 | SEC-4 |
| [SLSA](https://slsa.dev/spec/v1.2/) 1.2, Build L2 | SEC-5 |
| [OWASP ASVS](https://github.com/OWASP/ASVS) 5.0.0 | SEC-6 |

## Exceptions
Recorded in `exceptions`, as the [conventions](rules.md) say. The subject identifies one occurrence, never a path alone: the fingerprint of a secret; advisory, package and version; analysis rule and fingerprint of the code.

- SEC-1: a false positive, or a secret already revoked, since history may not be rewritable. No expiry.
- SEC-2 and SEC-3: a false positive, or a finding that cannot be exploited, with no expiry; a real finding that is accepted, for at most 180 days. A line for SEC-2 also covers SEC-7.
- SEC-6: one requirement, or one whole chapter, that does not apply. No expiry.
- SEC-4 and SEC-5 accept none.

## ASVS coverage
The file `asvs` at the root holds one line per covered requirement: requirement id and evidence. The evidence is a test under `src/test/`, named by file and title, that runs and passes in `pr` or `rc`; for a requirement that asks for documentation, it is a heading of a document. It is not a control path, because adding coverage changes no intent. SEC-6 confirms that the evidence exists and passes, not that it proves the requirement.
