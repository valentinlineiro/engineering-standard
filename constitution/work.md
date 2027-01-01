# Work rules

Part of the [engineering constitution](rules.md); its conventions apply here. What is delivered must be what was asked, and the author does not declare that alone.

## Words

- A **change record** is one file that a change adds under `changes/`. It is one JSON object that holds the fields below, and is not a `.md` file.
- A **source** is where the request can be read: an issue, a message, a defect report, written or approved as written by the human and not edited by a run since; a rule that fails; or an entry of the [incident](operation.md) or [vulnerability](security.md) register. It is marked `defect` when it reports behaviour that passed verification and is wrong, and always when it is an entry.
- A **done criterion** is one observable statement that must hold for the request to be met.
- **Evidence** is a test, by file and title, every test of a test file, or a rule id, that passed in this run; or a path the change touches, which the judge reads. Where the change touches a file under `src/`, a criterion cites a test or a rule. The record itself is not evidence, nor is a LOOP or JDG rule. A criterion that only an end to end test proves names that test's path.

| field | content |
|---|---|
| source | a reference to the source |
| asked | what is asked, naming no data that is not public |
| done | one line per done criterion, each with its evidence |
| scope | the paths the change may touch; the record itself is always within it |
| dependencies | one justification per dependency the change adds |
| replaces | one line per test or fixture of the trace that the change moves or retires: old and new, or old and nothing |
| lesson | only for a change [FLOW-4](flow.md) asks it of |
| decision | only for a change that CTL-1 escalates: the decision of intent needed |

```json
{
  "source": { "ref": "#63", "defect": false },
  "asked": "Check the form of the change record",
  "done": [{ "criterion": "A change without a record fails", "evidence": "src/test/record failsWhenThereIsNoRecord" }],
  "scope": ["gates/", "pending-rules"],
  "dependencies": [],
  "replaces": [],
  "lesson": "",
  "decision": "Records are JSON"
}
```

`source`, `asked`, `done` and `scope` are required and the others may be left out; `defect` left out is false. A field not shown here, a value of another kind than the one shown, or a key written twice is an error. In `scope` a path covers itself, and one ending in `/` covers everything under it.

A run resumes an unmerged change from its record: a criterion without evidence is what is left.

- The **trace** is every fixture, every test a change record on the base branch names by file and title, and every test in a file under `src/test/` that one names by path, with their `replaces` lines applied in the order the records reached that branch. A moved test is a renamed one. It is what keeps a request proven after the change that delivered it.

## Rules
| id | class | phase | measure | limit |
|---|---|---|---|---|
| LOOP-1 | A | pr | a change that does not add exactly one change record, or whose record lacks a source, what is asked, a done criterion or a scope | 0 |
| LOOP-2 | A | pr | a done criterion that names no evidence, or evidence that does not exist or did not pass | 0 |
| LOOP-3 | A | pr | a change that CTL-1 escalates whose record names no decision | 0 |
| LOOP-4 | A | pr | a change of production code whose source is marked `defect`, other than a vulnerability in a dependency, and whose evidence holds no test that against the base branch's production code fails an assertion or panics in that code, or fixture the base check judges wrongly | 0 |
| LOOP-5 | A | pr | a change record the base branch holds that is edited, renamed or deleted | 0 |
| LOOP-6 | A | pr | a test or fixture of the trace, after the `replaces` lines of this change's record, that does not exist, is skipped or fails | 0 |
| JDG-4 | C | pr | request rubric, eight anchored questions scored 0/1/2 with cited evidence, read against the source itself: does the change meet every done criterion, with evidence that shows it met; do `asked` and `done` add no intent, cover the source or name what is left to another change and why, and name no data that is not public; is the declared scope no wider than the request needs; is a source that reports wrong behaviour marked `defect`; does each `replaces` line keep what the old one proved, or remove or change only behaviour the source asks to, or that the change it reverts brought; does each trace test or fixture the change edits still prove what it proved; does the request respect the Non-goals of `docs/product.md`; does a `lesson` name what let it happen, aim at that and come with the change, or is the reason for none sound; for a register entry, is nothing of it left to another change; for an incident, does the `lesson`, added or `none`, say what caused it and why nothing caught it before production | any 0 blocks |

Only LOOP-5 accepts an exception, to remove a secret or personal data from a record: the subject is the record, and its evidence and `replaces` lines stay. A revert keeps the record it reverts. WF-2 reads `scope` and DEP-1 reads `dependencies`; the builder writes both, so only JDG-4 judges them. The judge is the review by another than the author, in a separate run (AGT-7). JDG-4 blocks only while it passes calibration, as [rules.md](rules.md) says for every rubric.

The order of work is the human's, in the roadmap; no rule checks it. A criterion proven by a rule id or by any other path is not traced.

A request the judge cannot read, such as one made in a conversation, is written by the human, or approved as written, where it can. The run record names by digest the source as the judge read it; a source that differs no longer has that verdict.

## Not assessed

- The judge cannot read the source, or who wrote or approved it.

## Standards
Read 2026-12-25. ISO/IEC/IEEE 29148:2018, on requirements, was not read; nothing is taken from it.

No published standard covers the way from a request to a verified change. From [Effective harnesses for long-running agents](https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents), Anthropic: progress is kept outside the conversation and the author does not declare the work done (LOOP-2, JDG-4). The rest is this constitution's own.
