# Product

## Business Goals

- G-1, human on the loop. Purpose: the system stops itself and the human only supervises. Advantage: the human's time goes to intent, not to reviewing every step. Metric: human interventions that did not change intent; target none. Read: in the run records, monthly.
- G-2, adoptable. Purpose: a product can take the standard and run under it. Advantage: rules are written once and reused. Metric: products running every rule that applies to them; target at least one. Read: from the owner, quarterly.

## Stakeholder

- Owner: decides intent and approves what CTL-1 escalates.
- Builder: the agent or person who writes changes and must be stopped when they break a rule.
- Judge: scores the rubrics JDG-1, JDG-2, JDG-3, JDG-4, A11Y-3 and VER-5.

## Scope

The constitution, the adapters that bind it to a language, the gates that run it, `examples/` (a conformant project and one minimal violation per rule) and `self/` (checks only for this repository). It meets two external systems: a tracker, which holds work items and progress, and a forge, which holds change proposals and their approval.

Deploys: nothing.

### Non-goals

- Inventing formats where a published standard exists.
- Storing progress or state that can be derived.
- Depending on one forge, tracker, CI product or tool.
- Layout profiles for projects that are not services, until a real need.

## Quality Requirements

- A person can read any one document in about ten minutes (DOC-9).
- Security: OWASP ASVS 5.0.0, level 1.

## Constraints

- The repository is public and unlicensed: others may read it, not reuse it.

## Domain Terminology

- Constitution: the rules, in `constitution/`.
- Adapter: how one language, one kind of surface, one runtime mechanism, one kind of store, one kind of user interface or one agent harness recognises and checks each rule.
- Gate: what runs the checks of a phase and decides.
- Control path: a file whose change is escalated to the owner.

## Risks & Assumptions

- Assumption: a judge can be calibrated well enough to block. If not, rubric rules stop the run and escalate, which works against G-1.
- Risk: rules that nothing runs are read as advice.

## Critical Journeys

- J-1 A product adopts the standard.
- J-2 A change that breaks a rule is stopped without a human.
- J-3 A change of intent reaches the human.

---

Structure derived from [req42](https://github.com/Hruschka/req42-framework) 2.0.2 by Peter Hruschka and Gernot Starke, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), with sections cut and added; this document is under the same licence.
