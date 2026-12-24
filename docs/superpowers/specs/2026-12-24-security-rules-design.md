# Security rules: design

Status: the six rules and the ASVS level 1 floor are approved by the owner. Everything marked **(proposed)** is not yet.

## Intent

The security axis has no rule, so the system stops nothing on it. Add few rules that a check can decide, each pointing at a published standard instead of copying it. Roadmap item 4, goal G-1, work item #6.

## Approaches

- Copy ASVS into the constitution: complete, but some 345 requirements, most with no mechanical check, would stop every run as not-assessed.
- Adopt OSPS Baseline whole: checkable, but written for open-source projects (it requires a free licence) and says little about application behaviour.
- **Chosen:** a few own rules referencing both, with ASVS reached through the product's own tests.

## Rules

A new part, `constitution/security.md`, listed under Parts.

| id | class | phase | measure | limit | reference |
|---|---|---|---|---|---|
| SEC-1 | A | hook | a secret in the tree or in the history | 0 | OSPS Baseline v2026.08.28, BR-07.01 |
| SEC-2 | A | pr | a dependency, direct or transitive, with a published vulnerability; nightly over main too | 0 | OSPS Baseline v2026.08.28 |
| SEC-3 | A | pr | a static security analysis finding | 0 | OSPS Baseline v2026.08.28 |
| SEC-4 | A | pr | automation where a change not yet accepted can read a secret, or a job holds more permission than it uses | 0 | OSPS Baseline v2026.08.28, BR-01 |
| SEC-5 | A | ship | deploying an artifact whose build provenance is missing or does not verify | 0 | SLSA 1.2, Build L2 |
| SEC-6 | A | rc | no ASVS level of at least 1 declared under `Quality Requirements` in `docs/product.md`, or a requirement of that level with neither a test nor an approved exclusion | 0 | OWASP ASVS 5.0.0 |

The constitution names no scanner: the adapter or `gates/forge/` binds each rule to a tool. A rule whose tool cannot run is not-assessed.

The six enter `pending-rules` in the same change, dated 2027-06-22. SEC-2 and SEC-3 are the cheapest to check and SEC-6 the most valuable.

## Exceptions (proposed)

SUP-1 stays: no suppression in code. A false positive or a vulnerability with no fix is recorded outside the code, in a root file `exceptions`, a control path, so only the owner accepts it. One per line: rule, subject, expiry, reason.

| rule | what may be excepted | expiry |
|---|---|---|
| SEC-1 | a false positive, or a secret already revoked (history may not be rewritable) | none |
| SEC-2, SEC-3 | one finding | at most 180 days |
| SEC-6 | one requirement or one whole chapter that does not apply | none |
| SEC-4, SEC-5 | nothing | |

An expired or unused line fails. This settles the exceptions topic for security only.

## SEC-6 mapping (proposed)

A root file `asvs`, one line per covered requirement: requirement id and test path. It is not a control path: adding coverage changes no intent. The check confirms that the level's requirements are all mapped or excepted and that each test exists.

## Risks

- SEC-6 proves that a test is named, not that it tests the requirement. A judge question could cover that once JDG-1 to JDG-3 are calibrated.
- No workflow runs rc or ship (#16), so SEC-5 and SEC-6 stop nothing until one does.
- ASVS is written for web applications. A command-line tool like `gates/` excludes whole chapters.

## Not here

Risks of the agent itself (OWASP Top 10 for Agentic Applications 2026) belong to the agent loop (#18). Checks for the six rules belong to the adapter and the gates.
