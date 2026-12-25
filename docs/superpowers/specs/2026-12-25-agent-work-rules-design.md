# Agent work rules

Design approved on 2026-12-25, with option A for resuming. Builds on the [agent loop design](2026-12-24-agent-loop-design.md), whose loop, learning and escalation criterion stand.

## Intent

An agent working alone takes a request to a change that does what was asked, and the human decides only intent. Today the constitution judges what is delivered, not whether it is what was asked. No published standard covers that way; the practice taken is to keep progress outside the conversation and not let the author declare itself done.

- Goals: every change says what it answers and how that is proven; a stopped run can be resumed; `WF-2` and `DEP-1`, which read a scope and a justification no file holds, get one.
- Non-goals: a program that runs the loop; checking how the agent worked; a protocol to share work among agents.
- Anti-goals: a record nobody checks; an agent that invents intent and then verifies itself against it.

## Approaches

1. **The change record** (chosen): rules over what each change states about itself. Checkable without any tool; does not watch how the agent worked.
2. A record of every action, as the IETF [agent audit trail](https://datatracker.ietf.org/doc/draft-sharif-agent-audit-trail/) draft: more audit, heavy, not ratified, and judges the process instead of the result.
3. Rules on the harness, such as planning before acting: stops earlier, but little can be checked and it differs per harness.

## The record

A new part, `constitution/work.md`. Every change adds one file under `changes/`, never edited once on main. It holds:

| field | content |
|---|---|
| source | reference to the issue, message or defect that asked; `defect` marks a defect |
| asked | what is asked, in words that name no private data |
| done | one line per criterion, each with its evidence |
| scope | the paths the change may touch |
| dependencies | one justification per dependency added |
| decision | only when the change waits for the human: the intent decision needed |

Evidence is a test (file and title) or a rule id that passed in this run, or a path the change touches, which the judge reads.

While the change is unmerged, the record is the progress: a criterion without evidence is what is left.

## Rules

All enter `pending-rules` and accept no exception.

| id | class | phase | requirement |
|---|---|---|---|
| LOOP-1 | A | pr | a change adds a record with a source, what is asked, a done criterion and a scope |
| LOOP-2 | A | pr | each done criterion names evidence that exists, and that passed if it is a test or a rule |
| LOOP-3 | A | pr | a change the gate escalates names the decision it needs |
| LOOP-4 | A | pr | a change whose source is a defect names a test or fixture that fails without the change |
| LOOP-5 | A | pr | a record on main is never edited or deleted (added while writing, as a check of its own) |
| JDG-4 | C | pr | the judge reads the source itself: the change does what it asks; the record adds no intent, hides no part of the request, and declares no wider scope than it needs |

`WF-2` reads `scope` and `DEP-1` reads `dependencies`. The builder writes both, so only `JDG-4` keeps them honest.

`JDG-4` is the review by another than the author: its run is separate (`AGT-7`). A source the judge cannot read is not-assessed, so a request made only in conversation is written where the judge can read it before the change is judged.

## Resuming and untrusted text

By [agent rules](../../../constitution/agents.md), an unmerged change another run wrote is untrusted text, and pushing is an outward action. So a resumed run needs the human's approval for every push, which ends working unattended.

A step outside the run that pushes for it does not help by itself: what an injected run writes still leaves through it. Allowing it narrows a security rule, so **the owner decides**:

- **A, recommended:** `agents.md` states that publishing is not an outward action of the run when all hold: a step outside the run does it and nothing else; it writes only that change's unmerged branch; the run holds no secret and no data that is not public; no automation runs that branch's code with a secret. What an injected run can then do is leave a change that the gate and `JDG-4` still judge.
- **B:** keep `AGT-2` as written; resuming, or acting on a request a third party wrote, needs approval per action.

In a repository that is not public, A does not apply.

## After review

The [work rules](../../../constitution/work.md) are the current text. Review tightened them: the source is written or approved by the human, or is a failing rule; the judge also reads the evidence and the `defect` mark; `LOOP-5` accepts one exception.

## Not rules

- Sharing work among agents: scope is bounded and changes are integrated against main; no standard for claiming tasks exists.
- That the record was written before the plan, and that every event got an outcome: not visible in a change.
- Describing and testing tools: a product's own tools are code, already under code and test rules.
- A lesson to the project or the standard: the loop design stands; nothing in a change shows one was missed.

## Risks

- The builder writes the criteria it is verified against; only `JDG-4` counters that, and it is not calibrated, so it stops and escalates until it is.
- `changes/` grows by one small file per change.
- A record in a public repository can leak what a private source said.

## Left to the builder

The record's file format and name, how a test is named in it, and the fixtures.

## Also changes

`rules.md` (Parts and the list of rubrics; control paths do not change), `pending-rules`, `docs/coverage.md`, `docs/coverage/agentic.md`, `docs/coverage/process.md`, `docs/product.md` if a term is added, and a decision record.
