# Accessibility rules

Part of the [engineering constitution](rules.md); its conventions apply here.

In this part, a **user interface** is what a person reads or operates the product through. A **view** is one state of it that a person is presented with. An interface can also be a [surface](interfaces.md), as a command line is: each part's rules apply to it in that role. Every journey under `Critical Journeys` is operated by a person unless `docs/product.md` states under `Quality Requirements` `Not operated by a person, because <reason>`.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| A11Y-1 | A | rc | a view shown in an e2e of a critical journey operated by a person that fails the automated accessibility check of its user interface adapter | 0 |
| A11Y-2 | A | rc | a critical journey operated by a person with no e2e that completes it using only the input and output its user interface adapter requires | 0 |
| A11Y-3 | C | rc | accessibility rubric over the views of those e2e, one question scored 0/1/2 with cited evidence: does each view meet what its adapter lists as not decidable by a tool | any 0 blocks |

These rules use the drivers and runs of E2E-1 and E2E-2. A user interface with no adapter is not-assessed. A11Y-3 blocks under the calibration convention of the judge rules.

Only A11Y-1 accepts an exception, for content another party supplies and the product cannot change: the subject is the view and that content, and the expiry date is at most 180 days ahead.

## Adapters

A user interface adapter states, for one kind of user interface, how it is found in the tree, the accessibility standard it applies and its version, the automated check, the input and output a journey must be completable with, and what the judge looks at.

Passing these rules is not a claim of conformance to any standard: views that no e2e reaches are not checked.
