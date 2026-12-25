# Versioning rules

Part of the [engineering constitution](rules.md); its conventions apply here.

- A **release** is a final version of the standard's repository, numbered by [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html). One number covers the constitution, the gate, the adapters and the templates. The first is 0.1.0. 1.0.0 is the first in which the system stops itself on every rule: nothing is in `pending-rules` and every judge rubric passes calibration.
- Something is **stricter** when what passed can now fail.
- The **breaking number** of a release is its major and, while that is 0, its minor, compared in that order, so 1.0.0 is higher than every 0.y. It rises with a rule that is new or stricter. A fix that makes a check do what its rule already said is not stricter in this sense.
- A **declared version** is the release a product names in the file `standard-version` at its root: one exact number, never a range or `latest`. The product is judged by that release, as declared by the change under review.
- A rule made stricter is **replaced**: it takes a new id, and its part lists the old one under `Retired` beside the new, with the release that retired it. A retired id never comes back.

## Product
| id | class | phase | measure | limit |
|---|---|---|---|---|
| VER-1 | A | pr | `standard-version` missing, naming no existing release, or naming one lower than on the base branch | 0 |
| VER-2 | A | pr | 180 days passed since the first release whose breaking number is higher than the declared one | 0 |

VER-2 also runs at `nightly`, so that a repository with no changes does not escape it. It counts from the first such release, so later ones do not restart the time. Other releases are never forced.

## Standard
| id | class | phase | measure | limit |
|---|---|---|---|---|
| VER-3 | A | release | an id, active or retired, that the previous release had and this one has neither active nor retired; a retired id that is active; or a retired check removed less than 360 days after the release that retired it | 0 |
| VER-4 | A | release | a `.pass` fixture the previous release had under an id that the check of the same id now rejects | 0 |
| VER-5 | C | release | rubric, one anchored question scored 0/1/2 with cited evidence: does nothing in the release (rule, limit, judge question, definition, convention, referenced standard, adapter, template or gate) make what passed under an unchanged id fail, other than a check now doing what its rule already said | any 0 blocks |
| VER-6 | A | release | a release with an id the previous one lacked and no higher breaking number | 0 |
| VER-7 | A | release | the first release numbered 1.0.0 or higher with a rule in `pending-rules` or a rubric that has not passed calibration | 0 |

VER-1 and VER-2 bind products. VER-3 to VER-7 bind the standard's repository, the one that publishes the releases, which declares no version and in which VER-1 and VER-2 do not apply: [rules.md](rules.md) already judges it by its latest release. The previous release is the highest one with a lower version; the first release has none to compare with.

Only VER-4 accepts an exception, when the old fixture broke the text of its own rule: the subject is the fixture, with no expiry.

## Upgrading

- The change that raises the declared version is judged by the new one. `standard-version` is a control path.
- A rule is introduced by that change, for `pending-rules`, when its id is not in the version declared before. Such a rule may also enter a migration.
- That change may open a migration, or add to one, for violations of a new or replacing rule and for those a fix newly finds, dated at most 180 days from that change. It lists only violations already in the tree of the base branch.
- A replacement does not restart the time: it keeps the pending date of the rule it replaces, and a violation the retired check already reported or listed keeps its date.
- A replaced rule keeps blocking the product until the latest rule that replaces it blocks. The gate keeps the retired check for 360 days after the release that retires it: 180 to upgrade and 180 pending.
- A product never returns to a lower version. A bad release is fixed by a newer one.

## Not assessed

- The releases of the standard and their dates cannot be listed.
- A replaced rule is pending and the gate no longer has the retired check.
- The previous release cannot be read.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) | the numbers and their order | VER-1, VER-6 |
| [OSPS Baseline maintenance](https://baseline.openssf.org/maintenance.html) | a specific version is named; retired ids are not reused; new meaning, new id | VER-1, VER-3, VER-5 |
| [SLSA specification stages](https://slsa.dev/spec-stages) | a new requirement raises the major | VER-6 |

VER-2 and VER-4 are this constitution's own.
