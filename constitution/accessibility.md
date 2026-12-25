# Accessibility rules

Part of the [engineering constitution](rules.md); its conventions apply here.

In this part, a **user interface** is what a person does a critical journey through, and what it shows them in doing so; logs, exported files and documents are not one by themselves. A **view** is one state of it that a person is presented with; what another party's software shows, such as a mail client, is not a view of the product. An interface can also be a [surface](interfaces.md), as a command line is: each part's rules apply to it in that role. For each journey under `Critical Journeys`, `docs/product.md` states under `Quality Requirements`, with the journey id, the kinds of user interface a person does it through, such as `J-1: web, command line`, or `J-1: not operated by a person, because <reason>`.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| A11Y-1 | A | rc | a view taken in an e2e of a critical journey operated by a person that fails the automated accessibility check of its user interface adapter | 0 |
| A11Y-2 | A | rc | a critical journey, and a user interface named for it, with no e2e that completes it there using only the input and output the adapter requires, except input the adapter's standard itself excepts | 0 |
| A11Y-3 | C | rc | accessibility rubric over the views of the e2e of critical journeys operated by a person: one anchored question per criterion the adapter leaves to the judge, scored 0/1/2 with cited evidence | any 0 blocks |

These rules use the drivers and runs of E2E-1 and E2E-2. The adapter states the points at which views are taken. The check runs at each of them, from the harness and not from test code, and leaves nothing out except through `exceptions`. The first complete judge run of a release candidate digest decides; it is not run again.

Not-assessed: a critical journey with neither statement; a user interface with no adapter; a user interface named for a journey that no adapter finds; an e2e that drives a journey through a user interface not named for it; an e2e of a journey operated by a person in which no view is checked; a criterion for the judge with no evidence to score it on.

A11Y-3 blocks under the calibration convention of the judge rules.

A11Y-1, A11Y-2 and A11Y-3 accept an exception only for content another party supplies and the product cannot change: the subject is one occurrence (the journey id, the user interface, the view, the rule or criterion and the element, as the adapter identifies them), and the expiry date is at most 180 days ahead.

## Adapters

A user interface adapter states, for one kind of user interface:

- how it is found in the tree;
- the accessibility standard it applies and its version;
- the automated check, and the points at which views are taken and how each is identified;
- the input and output a journey must be completable with, and which driver operations may act and observe: a completion that uses any other, or does a step another way, does not count;
- for every criterion of the standard, whether the automated check, A11Y-2 or the judge decides it, and the evidence the judge gets. A result the check leaves for review goes to the judge.

Passing these rules is not a claim of conformance to any standard: views that no e2e reaches are not checked.
