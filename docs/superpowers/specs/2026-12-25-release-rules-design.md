# Release and end of life rules: design

## Intent
A user can tell what a version is, what changed, whether it is genuine and until when it is looked after. Ending support or the product is a decision the owner takes and announces.

## Approaches
- **A. Published verifiable, ended on notice (chosen).** The standard fixes what a release carries; the owner declares how long it is supported.
- **B. Publishing only.** Version, notes and bill of materials: a product can be abandoned in silence.
- **C. The Cyber Resilience Act as is.** Five years of support as a floor: the standard would set the owner's intent.

## Design
A new part, `constitution/release.md`, after REL-1 to REL-3 in `tests.md`.

- A **final version** is what REL-2 promotes. Its **assets** are what it gives users: artifacts, notes, bill of materials.
- `docs/product.md` declares the **support**: either `latest`, so a version ends when the next one is final, or each supported line with its end month. A version is **supported** while its support has not ended.
- For SEC-9, what users run includes every supported version: a vulnerability is answered when each one that holds it has the fix.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| REL-4 | A | release | a final version that is not a Semantic Versioning number higher than every earlier one of its line | 0 |
| REL-5 | A | release | notes that do not name every change merged since the previous final version, marking those that fix a vulnerability or are incompatible | 0 |
| REL-6 | A | rc | an artifact with no bill of materials, in CycloneDX or SPDX, of every dependency it holds | 0 |
| REL-7 | A | release | an asset users fetch with no signed provenance, or no instructions where users read to verify the asset and its publisher | 0 |
| REL-8 | A | nightly | an asset of a supported version that cannot be fetched or differs from its recorded digest | 0 |
| REL-9 | A | pr | a product whose `docs/product.md` declares no support | 0 |
| REL-10 | A | pr | a support end set or moved earlier that is less than 180 days away, or a change from lines to `latest` while a line is supported | 0 |
| REL-11 | A | pr | a dependency or runtime whose maintainer ended its support, or declared it deprecated or abandoned, 180 days ago or more | 0 |
| REL-12 | A | nightly | a product past its declared retirement date with a resource still running, a secret or credential still valid, or a sensitive access other than the owners' | 0 |

- **Retirement** is a support end for every version, declared with its date, so REL-10 gives 180 days of notice, in which DATA-8 lets people take their data. Removing the stored data stays under DATA-10.
- A product that publishes no artifact passes REL-7 and REL-8.
- Exceptions: REL-11 only, with an expiry: the subject is the dependency and version.
- ADR 0027, `pending-rules`, coverage pages.

## Non-goals
A minimum support duration; independent release of modules, since a product has one version and the interface rules govern compatibility; telling installed copies that support ended; selling in a regulated market, which the owner answers for.

## Sources
OSPS Baseline 2026.08.28, BR-02, BR-04, BR-06, DO-03 to DO-05, QA-02; Regulation (EU) 2024/2847, article 13 and annex I; NIST SSDF 1.1 PS.2 and PS.3, read from the coverage matrix only.

## After review
Where this differs from the design above, `constitution/release.md` holds.

- Releases came only from main, so an older supported line could never be fixed. The owner chose: the latest version, plus at most two long-term lines, each with its branch, taking fixes only and after main (REL-13).
- `rc`, SEC-5, ACC-3, API-3, API-4 and DATA-5 know those branches and retirement.
- A version in production stays supported; README.md states the support.
- REL-12 reads production only and asks that stores be gone; REL-11 does not stop repairs.
- Exceptions for withdrawn assets, forced ends, dependencies and faults main does not hold.
