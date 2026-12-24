# Documentation rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Documentation
The human approves changes of intent, not routine steps: intent is written in control paths, progress is read from the tracker and never written. These checks are language-neutral and live in `gates/`.

| file | standard | cut or added |
|---|---|---|
| `README.md` | Standard Readme, `spec.md` at bef4320 | cut: matching the forge's description (tool binding) and the repository, folder or package name (a checkout can have any name); example code linted as project code (not language-neutral); external links move to DOC-4; requirements about meaning move to JDG-3 |
| `docs/development.md` | arc42 9.1.3: `Context and Scope`, `Deployment View`, `Cross-cutting Concepts`, `Risks and Technical Debts` | cut: what product.md, the constitution, the tests or the decision records already hold |
| `docs/decisions/NNNN-*.md` | MADR 4.0.0 | added: an accepted record is superseded, never edited, to keep the history of why |
| `docs/product.md` | req42 2.0.2: `Business Goals`, `Stakeholder`, `Scope`, `Quality Requirements`, `Constraints`, `Domain Terminology`, `Risks & Assumptions` | cut: backlog (tracker), supporting models, assets, teams (nothing checks them). Added: `Non-goals` as a subsection of `Scope`, so the builder knows what to refuse; a `Critical Journeys` section, for E2E-2 |
| `docs/roadmap.md` | req42 2.0.2: `Roadmap` | cut: who delivers (nothing checks it); dates, replaced by order, since an expired date forces an approval that changes no intent. Added: each item names its goal and its work item; a finished item is not removed for being finished |

The checks skip the documents under the root `fixtures/` and `gates/fixtures/`, which hold deliberate violations. A documentation repository, in Standard Readme's sense, has no file under a `src/` directory. A license owner is marked by `©`, `(c)` or `Copyright`.

Goals carry ids `G-<n>` and critical journeys ids `J-<n>`. A section with nothing to say reads `None, because <reason>`. The templates are in [templates/](../templates/); a placeholder is written `{{fill: ...}}`, guidance goes in comments. Templates derived from arc42 and req42 keep their attribution and CC BY-SA 4.0 licence.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| DOC-1 | A | hook | `README.md` lacks a section its standard requires, has sections out of order or mistitled, lacks the table of contents the standard requires, has a short description of 120 characters or more, or a `License` section without an SPDX identifier, `UNLICENSED` or `SEE LICENSE IN <filename>`, plus an owner, or not last | 0 |
| DOC-2 | A | hook | `development.md`, `product.md` or `roadmap.md` is missing; one of them or a decision record lacks a heading named above (decision record: `Context and Problem Statement`, `Considered Options`, `Decision Outcome`, and a `status`), has an empty section; one of them, a decision record or `README.md` still holds a template placeholder (`{{fill:` not opening an inline code span); a roadmap item without an existing goal id and a work item; a roadmap with neither items nor `None, because`; `product.md` without a goal id or a journey id | 0 |
| DOC-3 | A | hook | a relative link target that does not resolve (its `#fragment` is not checked: how anchors are formed depends on the tool that renders the text), outside accepted, deprecated and superseded decision records | 0 |
| DOC-4 | A | nightly | an external link answering 404 or 410, outside the records DOC-3 skips; any other failure to reach it is not-assessed | 0 |
| DOC-5 | A | pr | a decision record that is accepted on the base branch is deleted, renamed or edited, other than `status` to `deprecated` or `superseded by ADR-NNNN` and its `date` | 0 |
| DOC-6 | A | pr | README `Install` or `Usage` without a shell block; a fenced block there with no language; a shell block that, run in a disposable environment without secrets, does not exit 0, or, if declared long-running, does not pass its declared readiness check within its declared time; a discarded exit status | 0 |
| DOC-7 | A | hook | the id and name pairs under `Critical Journeys` in `docs/product.md` differ from the lines of `journeys` (a file at the repository root, one journey per line: id, space, name), or an id is repeated | 0 differences |
| DOC-8 | A | pr | one diff touches `docs/product.md`, `docs/roadmap.md` or `journeys` together with anything under `src/` | 0 |
| DOC-9 | A | hook | a tracked `.md` file written for this repository (not generated or vendored, and not an accepted, deprecated or superseded decision record) with more than 2000 words (runs of letters or digits), about ten minutes of reading for the human who must check it; no published standard sets a length | 0 |
