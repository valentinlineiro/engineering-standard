# Work rules

Part of the [engineering constitution](rules.md); its conventions apply here. What is delivered must be what was asked, and the author does not declare that alone.

## Words

- A **change record** is one file that a change adds under `changes/`. It holds the fields below.
- A **source** is where the request can be read: an issue, a message, a defect report. It is marked `defect` when it reports behaviour that passed verification and is wrong.
- A **done criterion** is one observable statement that must hold for the request to be met.
- **Evidence** is a test, by file and title, or a rule id, that passed in this run; or a path the change touches, which the judge reads.

| field | content |
|---|---|
| source | a reference to the source |
| asked | what is asked, naming no data that is not public |
| done | one line per done criterion, each with its evidence |
| scope | the paths the change may touch; the record itself is always within it |
| dependencies | one justification per dependency the change adds |
| decision | only for a change that waits for the human: the decision of intent needed |

While a change is unmerged its record is its progress: a criterion without evidence is what is left, and a run resumes from it.

## Rules
| id | class | phase | measure | limit |
|---|---|---|---|---|
| LOOP-1 | A | pr | a change that adds no change record, or whose record lacks a source, what is asked, a done criterion or a scope | 0 |
| LOOP-2 | A | pr | a done criterion that names no evidence, or evidence that does not exist or did not pass | 0 |
| LOOP-3 | A | pr | a change that CTL-1 escalates whose record names no decision | 0 |
| LOOP-4 | A | pr | a change whose source is marked `defect` and whose evidence holds no test or fixture that fails without the change | 0 |
| LOOP-5 | A | pr | a change record the base branch holds that is edited, renamed or deleted | 0 |
| JDG-4 | C | pr | request rubric, three anchored questions scored 0/1/2 with cited evidence, read against the source itself: does the change do what the source asks; does the record add no intent and hide no part of the request; is the declared scope no wider than the request needs | any 0 blocks |

None accepts an exception. WF-2 reads `scope` and DEP-1 reads `dependencies`; the builder writes both, so only JDG-4 judges them. The judge is the review by another than the author, in a separate run (AGT-7). JDG-4 blocks only while it passes calibration, as [rules.md](rules.md) says for every rubric.

A request made only where the judge cannot read it, such as in a conversation, is written where it can before the change is judged.

## Not assessed

- The source cannot be read by the judge.

## Standards
Read 2026-12-25.

No published standard covers the way from a request to a verified change. From [Effective harnesses for long-running agents](https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents), Anthropic: progress is kept outside the conversation and the author does not declare the work done (LOOP-2, JDG-4). The rest is this constitution's own.
