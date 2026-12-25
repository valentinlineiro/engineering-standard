# Release and end of life rules

Part of the [engineering constitution](rules.md); its conventions apply here. REL-1 to REL-3 are among the [test rules](tests.md).

## Versions and support
A **final version** is what REL-2 promotes. Its **assets** are what it gives users: artifacts, notes and bill of materials.

`docs/product.md` declares the **support**: either `latest`, where a version's support ends when a later one is final, or each supported line with the month it ends. A version is **supported** while its support has not ended. For [SEC-9](security.md), what users run includes every supported version: a vulnerability is answered when each one that holds it has the fix.

**Retiring** a product is setting a support end for every version, with the retirement date.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| REL-4 | A | release | a final version that is not a [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) number higher than every earlier one of its line | 0 |
| REL-5 | A | release | notes that do not name every change merged since the previous final version, marking those that fix a vulnerability or are incompatible | 0 |
| REL-6 | A | rc | an artifact with no bill of materials, in [CycloneDX](https://cyclonedx.org/) or [SPDX](https://spdx.dev/), of every dependency it holds | 0 |
| REL-7 | A | release | an asset users fetch with no signed provenance, or no instructions where users read for verifying the asset and who published it | 0 |
| REL-8 | A | nightly | an asset of a supported version that cannot be fetched or differs from its recorded digest | 0 |
| REL-9 | A | pr | a product whose `docs/product.md` declares no support | 0 |
| REL-10 | A | pr | a support end set or moved earlier to less than 180 days away, or a change from lines to `latest` while a line is supported | 0 |
| REL-11 | A | pr | a dependency or runtime whose maintainer ended its support, or declared it deprecated or abandoned, 180 days ago or more | 0 |
| REL-12 | A | nightly | a product past its retirement date with a resource still running, a secret or credential still valid, or a sensitive [access](access.md) other than the owners' | 0 |

A product that publishes no artifact passes REL-7 and REL-8. Stored data of a retired product is removed under DATA-10; before the date, DATA-8 lets people take theirs.

Only REL-11 accepts an exception: the subject is the dependency and its version, with an expiry date.

## Basis
| source | used for | rules |
|---|---|---|
| [OSPS Baseline](https://baseline.openssf.org/versions/2026-08-28) 2026.08.28: BR-02, BR-04, BR-06, DO-03 to DO-05, QA-02 | unique identifier, log of changes, signatures, verification, support, bill of materials | REL-4 to REL-10 |
| [Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/oj), (EU) 2024/2847, article 13 and annex I | a stated support end, fixes while supported, bill of materials | REL-6, REL-9 |
| [SSDF](https://csrc.nist.gov/pubs/sp/800/218/final) 1.1: PS.2, PS.3 | verify and archive each release | REL-7, REL-8 |

No minimum support is set: that is the owner's intent. A product sold in a regulated market answers for what its law asks.
