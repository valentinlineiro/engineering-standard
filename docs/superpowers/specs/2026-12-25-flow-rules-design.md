# Flow rules

Design proposed on 2026-12-25. New part `constitution/flow.md`.

## Intent

The builder stops itself before work grows, piles up or ages, and what goes wrong leaves something behind. A goal nobody reads cannot guide what is built next.

- Goals: each change small and short lived; one open at a time; a lesson after each defect or exhausted retry; each goal's metric read.
- Non-goals: flow dashboards; estimates; a tracker or board format.
- Anti-goals: a limit that moves with the existing history; a goal not yet reached that blocks work.

## Approaches

1. **Bound the change and require learning** (chosen): limits from principle, checked without the human.
2. Flow metrics as ratchets: adapts to each project, but blocks a change for the history of others.
3. Only size and lessons: cheaper, but nothing limits piled work or unread goals.

## Design

| id | class | phase | requirement |
|---|---|---|---|
| FLOW-1 | A | pr | a change adds plus removes at most 1000 lines against its base |
| FLOW-2 | A | pr | a change is at most 7 days old |
| FLOW-3 | A | pr | an author has no other unmerged change opened earlier |
| FLOW-4 | A | pr | the record of a change after a defect or exhausted retries has a `lesson` |
| FLOW-5 | A | pr | each goal states its metric, target, where it is read and how often |
| FLOW-6 | A | ship | each goal's metric has a value no older than its interval |

- **FLOW-1:** every text file counts, tests and documents included. Not counted: the change record, reproducible generated code, locks. A deleted file counts as one line, as does a file moved without edits. No exception: split the change.
- **FLOW-2:** counted over every attempt at the same request, from the first time one is published, waiting for the human excluded, and read from a source the builder cannot write. At the limit the run escalates, since a retry cannot make a change younger.
- **FLOW-3:** a change that waits for the human does not count, so that a question does not stop the loop. Changes by people are judged the same.
- **FLOW-4:** triggered by a source marked `defect`, or by a change on which a rule failed after 3 retries. The field names what the change adds so it does not happen again (test, fixture, rule of the project, document), or `none, because`. A lesson about the standard rather than the project starts with `standard:`; nothing is sent anywhere. `JDG-4` gains one question: does the lesson name what let it happen, and aim at that.
- **FLOW-5 and FLOW-6:** in `Business Goals` of `product.md`. Whether the target is reached is for the human; no rule blocks on it. Where nothing deploys, FLOW-6 does not apply.

## Out of the standard

Visibility of work is derived from records, tracker and forge. Customer feedback reaches the loop as the source of a change. Reviewing risks is intent.

## Risks

- A change that cannot be split, such as vendored text, has no way through.
- Changes waiting for the human can pile up without limit.
- A request abandoned before anything merges leaves no lesson.
- 1000 lines and 7 days are the upper bounds of the sources, chosen so that they block only what is clearly too much.

## Sources

Read 2026-12-25. [Google, small CLs](https://google.github.io/eng-practices/review/developer/small-cls.html): 1000 lines. [DORA, small batches](https://dora.dev/capabilities/working-in-small-batches/): a week. [DORA, WIP limits](https://dora.dev/capabilities/wip-limits/) and the [Open Guide to Kanban](https://kanbanguides.org/open-guide-to-kanban/) 2025.7: limit work in progress; the number one is ours. [OpenAI, harness engineering](https://openai.com/index/harness-engineering/): failures fed back into the repository.

## Left to the builder

How the forge gives the dates and authors, how each adapter recognises generated code and locks, and the fixtures.

## Also changes

`rules.md` (Parts, within its word limit), `work.md`, `pending-rules`, `docs/product.md` (our own goals), the coverage documents and a decision record.

## After review

The [flow rules](../../../constitution/flow.md) are the current text. Changed from the design: migration lists do not count in the size; a change too old, or a deployment without a reading, waits for the human instead of having no way out; FLOW-6 passes before the first deployment; a change for a defect is not held back by other open changes; FLOW-2 also runs at `nightly`.
