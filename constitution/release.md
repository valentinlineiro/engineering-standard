# Release and end of life rules

Part of the [engineering constitution](rules.md); its conventions apply here. REL-1 to REL-3 and REL-14 are among the [test rules](tests.md).

## Versions and support
A **final version** is what REL-2 promotes, and its **line** is its major number. Its **assets** are what it gives users: artifacts, notes and bill of materials. The run record of `release` names each by digest.

`docs/product.md` declares the **support** under `Quality Requirements`, as read from main: `Support: latest`, a line `LTS <major> until <YYYY-MM>` for each long-term line, at most 2, and `Retired: <YYYY-MM-DD>` once the owner retires the product. An end month counts to its last day. A version is **supported** when it is the latest final one, the latest of a long-term line whose end has not passed, or runs in production; a retired product supports none after its date. For [SEC-9](security.md), what users run includes every supported version: a vulnerability is answered when each one that holds it has the fix.

A long-term line that main has moved past is released from its own branch, the **LTS branch**, protected as ACC-3 says and judged by the same gate. It takes fixes, not functions, and a fault is fixed on main first. A new long-term line past the second waits until one ends.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| REL-4 | A | release | a final version that is not a [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) number higher than every earlier one of its line | 0 |
| REL-5 | A | release | notes that do not name every change record in its commit and not in that of the highest final version below it (the first one names all), marking those whose source is a vulnerability entry and those that break a description | 0 |
| REL-6 | A | rc | an artifact with no bill of materials, in [CycloneDX](https://cyclonedx.org/) or [SPDX](https://spdx.dev/), of each package of the lock it includes and each base image and system package it holds | 0 |
| REL-7 | A | release | an artifact or bill of materials users fetch with no provenance that verifies as SEC-5 says, or no instructions in `README.md` for verifying it and who published it | 0 |
| REL-8 | A | nightly | an asset of a supported version that cannot be fetched or differs from its recorded digest | 0 |
| REL-9 | A | pr | no support declared in `docs/product.md`, more than 2 long-term lines, or a `README.md` that does not say what is supported and until when | 0 |
| REL-10 | A | pr | an end of support or a retirement set or moved earlier to less than 180 days away, or a long-term line removed before its end | 0 |
| REL-11 | A | pr | a package of the lock, a base image or a runtime that the sources the adapter names have reported for 180 days as unsupported, deprecated or abandoned in the version held | 0 |
| REL-12 | A | nightly | a product past its retirement date with production still running, a store it holds still existing, a secret or credential of production still valid, or a sensitive [access](access.md) to production other than the owners' | 0 |
| REL-13 | A | pr | a change to an LTS branch whose source is not a vulnerability entry, a defect or a rule that fails, or a vulnerability or defect that no change on main has answered | 0 |

A product that publishes no artifact passes REL-6 to REL-8 for what it does not publish. A version released before the product took these rules has no record and passes REL-8. Before the first final version REL-10 passes. REL-11 also runs at `nightly`; a report with no date counts from the first time it is read, what its sources say nothing about passes, and it does not stop a change whose source is an incident or a vulnerability entry, or one that removes or replaces what it names. Removing the stored data of a retired product stays under DATA-10; before the date, DATA-8 lets people take theirs.

REL-8, REL-10, REL-11 and REL-13 accept an exception: a withdrawn or lost asset, the subject being version and asset; a forced end, the subject being the line; a dependency and its version, with an expiry date; and a fault main does not hold, the subject being the source.

## Basis
| source | used for | rules |
|---|---|---|
| [OSPS Baseline](https://baseline.openssf.org/versions/2026-08-28) 2026.08.28: BR-02, BR-04, BR-06, DO-03 to DO-05, QA-02 | unique identifier, log of changes, signatures, verification, support, bill of materials | REL-4 to REL-10 |
| [Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/oj), (EU) 2024/2847, article 13 and annex I | a stated support end, fixes while supported, bill of materials | REL-6, REL-9 |
| [SSDF](https://csrc.nist.gov/pubs/sp/800/218/final) 1.1: PS.2, PS.3 | verify and archive each release | REL-7, REL-8 |

No minimum support is set: that is the owner's intent. A product sold in a regulated market answers for what its law asks.
