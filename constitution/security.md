# Security rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Security
| id | class | phase | measure | limit |
|---|---|---|---|---|
| SEC-1 | A | hook | a secret in the tree or in the history | 0 |
| SEC-2 | A | pr | a dependency, direct or transitive, with a published vulnerability; nightly over main too | 0 |
| SEC-3 | A | pr | a static security analysis finding | 0 |
| SEC-4 | A | pr | automation where a change not yet accepted can read a secret, or a job holds more permission than it uses | 0 |
| SEC-5 | A | ship | deploying an artifact whose build provenance is missing or does not verify | 0 |
| SEC-6 | A | rc | no ASVS level of at least 1 declared under `Quality Requirements` in `docs/product.md`, or a requirement of that level with neither a test nor an exception | 0 |

A rule whose tool cannot run is not-assessed.

## Standards
| standard | rules |
|---|---|
| [OSPS Baseline](https://baseline.openssf.org/) v2026.08.28: BR-07.01 for SEC-1, BR-01 for SEC-4 | SEC-1 to SEC-4 |
| [SLSA](https://slsa.dev/spec/v1.2/) 1.2, Build L2 | SEC-5 |
| [OWASP ASVS](https://github.com/OWASP/ASVS) 5.0.0 | SEC-6 |

## Exceptions
Recorded in `exceptions`, as the [conventions](rules.md) say.

- SEC-1: a false positive, or a secret already revoked, since history may not be rewritable. No expiry.
- SEC-2 and SEC-3: one finding, for at most 180 days.
- SEC-6: one requirement, or one whole chapter, that does not apply. No expiry.
- SEC-4 and SEC-5 accept none.

## ASVS coverage
The file `asvs` at the root holds one line per covered requirement: requirement id and test path. It is not a control path, because adding coverage changes no intent. SEC-6 confirms that every requirement of the declared level is mapped there or excepted, and that each test exists.
