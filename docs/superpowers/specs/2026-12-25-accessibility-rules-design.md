# Accessibility rules: design

Status: approved. Once merged, `constitution/accessibility.md` is authoritative for the wording of each rule.

## Intent

Nothing in the constitution asks that a person with a disability can use what a product offers. Roadmap item 4, goal G-1, work item #6.

## Approaches

- Name WCAG and keyboard use in the constitution: it binds the standard to the web.
- Leave it all to a web adapter: nothing then requires other adapters to cover it, and a product with another kind of interface would pass.
- **Chosen:** neutral rules in the constitution; an adapter per kind of user interface names the standard and the checks, as ADR 0009 does for surfaces.

## Words

A **user interface** is what a person reads or operates the product through. An interface can also be a surface, as a command line is: each part's rules apply to it in that role. A **view** is one state of it that a person is presented with. Every critical journey is operated by a person unless `docs/product.md` states under `Quality Requirements` `Not operated by a person, because <reason>`.

## Rules

A new part, `constitution/accessibility.md`. Limit 0.

| id | class | phase | measure |
|---|---|---|---|
| A11Y-1 | A | rc | a view shown in an e2e of a critical journey operated by a person that fails the automated accessibility check of its adapter |
| A11Y-2 | A | rc | such a journey with no e2e that completes it using only the input and output its adapter requires |
| A11Y-3 | C | rc | accessibility rubric over the views of those e2e: what the adapter lists as not decidable by a tool |

They reuse the drivers and runs of E2E-1 and E2E-2. A user interface with no adapter is not-assessed. A11Y-3 blocks under the calibration convention of the judge rules (#4).

## Exceptions

A11Y-1 accepts one for content another party supplies and the product cannot change: the subject is the view and that content, expiry at most 180 days ahead. No other rule accepts one.

## What a user interface adapter fixes

A fifth adapter axis. For one kind of interface it states how it is found in the tree, the accessibility standard and its version, the automated check, the input and output a journey must be completable with, and what the judge looks at.

The first is the web adapter: WCAG 2.2 level AA (ISO/IEC 40500:2025), test rules in the W3C ACT format, keyboard only. Adapters for mobile, desktop and command line are written when a product needs them; [WCAG2ICT](https://www.w3.org/TR/wcag2ict-22/) (W3C Group Note, informative) is their starting point.

## Elsewhere

- `rules.md`: Parts lists `accessibility.md`; four adapter axes become five.
- A decision record: neutral rules, standard in the adapter, no human audit per release.
- `pending-rules`: A11Y-1 to A11Y-3, dated 2027-06-22.
- #6 keeps: versioning of the standard, evidence, cost; exceptions partial.

## Not covered

No claim of conformance to any standard, views no e2e reaches, documents the product hands out, and testing with disabled people.

## Risks

- Three more rules with no check.
- No workflow runs `rc` (#16), so none runs yet.
- A tool decides only part of WCAG, and until the judge is calibrated the rest stops the run.
- A journey can be wrongly declared as not operated by a person; CTL-1 shows the change to the owner.

## Review

An adversarial review changed the wording: the rules apply per journey and user interface; the opt-out names one journey; views are taken where the adapter states, outside test code; a completion may use only the driver operations it allows; every criterion is decided by the check, A11Y-2 or the judge; the first judge run decides; what cannot be found or scored is not-assessed. `constitution/accessibility.md` wins.

## Settled with the owner

After the review:

- `docs/product.md` names, per critical journey, the user interfaces a person does it through, or why none does.
- The third-party exception covers A11Y-1 to A11Y-3.
- A user interface is what a person does a critical journey through; logs, exports and documents are not one.
