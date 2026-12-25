# Design: versioning of the standard

Date: 2026-12-25. Status: approach approved by the owner and its three open points settled; this text awaits approval. Topic of #6, goal G-2.

## Intent

A product must know which version of the standard judges it, what a newer version adds, and by when it has to comply. Without that nobody can adopt the standard.

Non-goals: licence, how a product installs the gate, versioning of the product itself (interfaces.md covers its surfaces), cutting the first release.

## State of the art

- SemVer 2.0.0: the number scheme, referenced.
- OSPS Baseline: consumers name a specific version; retired ids are never reused; a substantial change of meaning gets a new id.
- SLSA 1.2: a new requirement on an existing level is a major version.
- Go: a module pins behaviour with its `go` line; old behaviour is kept at least two years.
- Ruff: new rules ship in preview first. Not taken: the constitution has no warnings.
- None of those read imposes a date to upgrade. That part is the owner's decision.

## Approaches

- A, chosen: a product pins an exact version; rule ids never change meaning towards stricter.
- B: new rules ship in preview, reported without blocking. It is a warning.
- C: each rule keeps its older behaviours, selected by the product's version. The gate carries every behaviour for every version.

## Words

- Release: a final version of the standard repository, numbered by SemVer 2.0.0. One number covers constitution, gate, adapters and templates.
- Stricter: something that passed can now fail.
- Breaking number: the major; before 1.0.0, the minor (Ruff and Cargo read 0.y this way). "Major" below means this.
- Declared version: the release a product names in the file `standard-version` at its root, a control path. No range, no `latest`.

## Rules (new part `constitution/versioning.md`)

| id | class | phase | where | measure |
|---|---|---|---|---|
| VER-1 | A | pr | product | `standard-version` names one existing release, not lower than on the base branch |
| VER-2 | A | pr, nightly | product | 180 days have not passed since the first release with a major higher than the declared one |
| VER-3 | A | release | standard | every id of the previous release is present, active or retired; no retired id is active again |
| VER-4 | A | release | standard | each check accepts the `.pass` fixtures the previous release had under the same id |
| VER-5 | C | release | standard | rubric: under an unchanged id, does any rule, limit or judge question require more than before |
| VER-6 | A | release | standard | a release that has an id the previous one lacked raises the major |

- VER-2 counts from the first newer major, so later majors do not restart the clock. Minor and patch releases are never forced.
- VER-4 alone accepts an exception: the old fixture was wrong under the text of its own rule.
- A stricter rule is retired and replaced: a new id, with the retired one listed beside it.
- The standard repository declares no version: rules.md already judges it by its latest final release.

## Upgrading

- A product is judged by the version declared by the change under review, so the change that raises it is judged by the new one. It touches a control path, so CTL-1 escalates it.
- Ids new in that version enter `pending-rules`, or their violations enter a migration, at most 180 days ahead. rules.md already allows both for a rule introduced by the same change.
- A replaced rule keeps blocking the product until its replacement blocks it. Without this, tightening a rule would switch it off for 180 days.
- The gate keeps a retired check for 360 days after the release that retires it: 180 to upgrade plus 180 pending.
- Longest distance from a major release to full compliance: 360 days.

## Not assessed

- The releases of the standard cannot be listed with their dates (VER-1, VER-2).
- A product starts a replaced rule's pending period and the gate no longer has the retired check.
- The previous release cannot be read (VER-3, VER-4, VER-6).

## Release numbers

- The first release is 0.1.0.
- 1.0.0 is the first release that reaches the north star: the system stops itself on every rule. Here that means `pending-rules` is empty and every rubric passes calibration.
- VER-2 and VER-6 apply from 0.1.0.

## Settled with the owner

- A fix that makes a check do what its rule already said is a patch, although it is stricter. The violations it newly finds enter a migration. Otherwise every gate bug fix would be a major with a deadline for every product.
- A product never goes back to a lower version. A bad release is fixed by a newer one.

## Limits

- VER-2 reads something outside the product's tree, so the same commit can pass today and fail later. That is the purpose of the rule.
- VER-4 covers checked rules only; VER-5 covers text and needs a calibrated judge (#4).
- VER-3 to VER-6 run at `release`, which no workflow runs yet (#16).
- All six enter `pending-rules` here.

## Review

An adversarial review found 3 critical, 5 important and 4 minor points; none changed an owner decision. Fixed in the rules, which win over this text: the order of 0.y and 1.0.0, VER-5 covering everything in a release, migrations opened by an upgrade, inherited dates on replacement, chains, retention in VER-3, and VER-7 for 1.0.0. Accepted: a product more than 360 days behind may reach not-assessed and escalate. Left to the gate (#5): running a retired check.
