# Agent loop and complete gate report

Design approved on 2026-12-24. Its order in the work is the [roadmap](../../roadmap.md)'s.

## Intent

An agent working alone takes an event to a delivery that does what was asked, and learns from it. The human decides only intent. Today the constitution regulates what is delivered, not the way from the event to the delivery, and the gate reports green while most rules are not checked.

## Goals, non-goals, anti-goals

- Goals: every event ends in a recorded outcome; verification compares the result with the request; lessons reach the project or the standard; the gate reports every rule.
- Non-goals: a program that runs the agent; a binding to one tracker, chat or forge; the Rust adapter; the agent identity.
- Anti-goals: a record nobody checks; an agent that invents intent and then verifies itself against it; a lesson that carries private project data into this public repository.

## Constraints

Tool independent. Every rule blocks and is checked. Published standards are referenced with their version before anything is written.

## The loop, once per event

| step | the agent | leaves |
|---|---|---|
| Observe | receives an issue, a ticket or a message; an adapter brings it | the source reference |
| Understand | gathers the context: what is asked, why, what code and decisions it touches | what is asked and how to tell it is done |
| Decide | decides whether to act, and plans if needed | the plan, or why nothing is done |
| Act | executes | the change |
| Verify | compares the result with what is asked, then with the standard | evidence for each done criterion |
| Learn | looks at how the work went | a project lesson, a proposal to the standard, or nothing |

The agent asks the human only when it cannot write what is asked, or how to tell it is done, without inventing intent.

## Proposed rules

A new part, `constitution/loop.md`. Ids and wording are proposals.

| id | class | requirement |
|---|---|---|
| LOOP-1 | A | a change states its source, what is asked and its done criteria |
| LOOP-2 | A | each done criterion names its evidence |
| LOOP-3 | A | an escalation names the intent decision it needs |
| LOOP-4 | A | a defect that passed verification leaves a test or fixture that fails without its fix |
| JDG-4 | C | the change does what the source asks, and the record adds no intent of its own |

Not checkable from a change, so not rules: that the record was written before the plan, and that every event received got an outcome.

The record travels with the change; the adapter says where. When the source is private, the record holds a reference and a neutral summary. The reviewer is an agent other than the author and reads the source, not only the record.

## Learning

| | about the project | about the standard |
|---|---|---|
| lesson | domain, code, way of working there | a rule is missing, excessive, ambiguous or badly checked |
| goes to | that repository: a test, a decision record, or a risk in `development.md` | a proposal to this repository, with evidence and no project data |
| changed by | the project's agent | this repository, never the project |
| reaches | that project | every adopter, with the next release |

A project never skips a rule while a correction is pending; if blocked, it escalates.

Correcting the standard:

- What is required (a rule or a limit) changes: intent, the human approves.
- How it is checked changes, to match what is already required: no human, given a fixture that fails before the fix and a reviewer other than the author. **Not enabled** until the agent has its own identity; until then the human approves both.

## Complete gate report

`gate run --phase <phase> [--base <rev>]`. `pr` includes the `hook` rules; other phases run their own. One line per rule with status, id, class, phase and evidence, then a summary.

| status | meaning | blocks |
|---|---|---|
| `pass` | the check ran and passed | no |
| `fail` | violated, or its pending date has passed | yes, exit 1 |
| `not-assessed` | no check and not listed, or the check could not run | yes, exit 2 |
| `pending` | no check, listed, date not passed | no |
| `escalate` | CTL-1 touched; the job `ctl-1` still blocks it | in that job |

Rules are read from the tables in `constitution/`, joining those of the base branch and of the change, so deleting a rule does not hide it.

`pending-rules`, at the root and a control path, holds one line per unchecked rule: id and expiry date, 180 days from adoption. Against the base branch it may only shrink and no date may move later, except for a rule introduced by the same change. A listed rule that has a check fails. When the base has no list, the change's list is accepted: CTL-1 escalates it.

The constitution gains this clause, since its migration clause covers only violations. A decision record holds the choice.

New dependency: the `time` crate, in infrastructure only, for today's date and date arithmetic, which the standard library lacks.

## Approaches

For unchecked rules: a pending list with expiry (chosen: honest and mergeable); blocking every unassessed rule (nothing could be merged, not even new checks); reporting without blocking (a warning, which the constitution forbids).

For the loop: rules in the constitution (proposed: the only one that obliges); a guide in `AGENTS.md` (nothing checks it); a program that runs the loop (much larger, and unsafe while the agent can approve its own change).

## Order

1. Complete gate report with `pending-rules`: it lets new rules enter without blocking everything.
2. Later, after the pilot and the judge calibration: the loop rules, entering as pending, then their checks. JDG-4 needs a calibration set.

## Risks

- On the expiry date, any `hook` or `pr` rule still pending blocks every change.
- An agent writes the criteria it is verified against; only the reviewer and JDG-4 counter that, and JDG-4 is not calibrated.
- MAPE-K (IBM, autonomic computing) covers a similar loop. Read it before writing `loop.md`, and reference it where it fits.

## Left to the builder

Line format of the report, format of the record, names inside `gates/`.
