# Documentation: design

Status: approved 2026-12-24. The rules live in `constitution/rules.md`.

## Intent
A product adopting the standard has documentation that stays true with a human on the loop:
the human approves changes of intent, not routine steps.

Non-goals: inventing documentation formats; storing state that can be derived; depending on a forge,
tracker or CI product. What a tool must provide is stated here; how it does so belongs in `gates/forge/`.

## Approaches
1. Prose with fixed headings plus judge: cheap, does not detect drift.
2. Checkable facts structured or derived, prose only for the why: more rigid templates, mostly A rules. **Chosen.**
3. Templates without checks: contradicts "there are no warnings".

## Standards rule (agreed)
If a standard exists, it is referenced with its version. Only what is cut or added is written, with the reason.

## Documents
| File | Standard | Cut or added, and why | Builder | Escalates |
|---|---|---|---|---|
| `README.md` | [Standard Readme](https://github.com/RichardLitt/standard-readme/blob/main/spec.md), at bef4320 | nothing | edits | no |
| `docs/development.md` | arc42 template 9.1.3 (EN), subset | see below | edits | no |
| `docs/decisions/NNNN-*.md` | MADR 4.0.0 | added: an accepted record is never edited, only superseded, to keep the history of why | adds | no |
| `docs/product.md` | [req42](https://github.com/Hruschka/req42-framework) 2.0.2 (EN), CC BY-SA 4.0, subset | see below | proposes | yes (CTL-1) |
| `docs/roadmap.md` | req42 2.0.2, section 11 Roadmap | see below | proposes | yes (CTL-1) |

arc42 subset: keep Context & Scope, Deployment View, Crosscutting Concepts, Risks & Technical Debt.
Cut Introduction & Goals, Constraints, Quality Requirements and Glossary (product.md, one place per fact),
Solution Strategy and Building Block View (the constitution fixes them), Runtime View (the tests
show it), Architectural Decisions (MADR).

req42 subset for product.md: keep Business Goals (PAM: purpose, advantage, metric), Stakeholders,
Scope, Quality Requirements, Constraints, Domain Terminology, Risks & Assumptions.
Cut Product Backlog (lives in the tracker), Supporting Models, Assets and Teams (nothing checks or reads them).
Added: Non-goals, inside Scope, so the builder knows what to refuse; Critical Journeys with ids, because
E2E-2 needs them.

Roadmap: req42 asks for delivery artifacts on a timeline, notation free. Cut: dates, replaced by order,
because an expired date forces an approval that changes no intent. Added: each item names its goal and
its work item. Progress is read from the tracker and never written here.

It is a file in the repository, not tracker data, because CTL-1 only sees diffs.

A change to `product.md` or `roadmap.md` goes in its own change proposal stating what changes, why, and which journeys it
affects. CTL-1 stops that proposal only; work that does not depend on it continues.

## Proposed rules
| id | class | phase | measure |
|---|---|---|---|
| DOC-1 | A | hook | README violates a requirement of Standard Readme |
| DOC-2 | A | hook | development.md, product.md, roadmap.md or a decision record lacks a required heading, or a section is empty or still holds template text. MADR: Context and Problem Statement, Considered Options, Decision Outcome |
| DOC-3 | A | hook | a relative link or referenced repository path does not resolve |
| DOC-4 | A | nightly | an external link does not resolve (network, so not in `hook`) |
| DOC-5 | A | pr | an accepted decision record is edited beyond its status |
| DOC-6 | A | pr | a shell block in README Install or Usage fails |
| DOC-7 | A | hook | journey ids in product.md differ from those in `journeys` |
| JDG-3 | C | pr | anchored questions: is each fact stated in one place; does the text explain what the code cannot; does a decision record contradict product.md |

Every A rule gets `.pass` and `.fail` fixtures. Checks are language-neutral and live in `gates/`.

## Calls made here (correct any)
- Documents are in English: Standard Readme reserves `README.md` for English when there are several languages.
- No line limit on documents: the standard has none. "Curated" is left to JDG-3.

## Open
1. DOC-6 with long-running commands (starting a server) needs a success criterion.
2. JDG-3 needs a calibration set.
