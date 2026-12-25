# Flow rules

Part of the [engineering constitution](rules.md); its conventions apply here. Work stays small, does not pile up and leaves a lesson when it goes wrong. A goal nobody reads cannot guide what comes next.

## Words

- The **size** of a change is the lines it adds plus the lines it removes against its base, in every text file, tests and documents included. A file deleted, or moved without edits, counts as one line. The [change record](work.md), locks and reproducible generated code do not count.
- The **age** of a change is the time since the first publication of any attempt at the same request, abandoned ones included, waiting for a human excluded.
- A change is **open** from its publication until it is merged or abandoned. It waits for a human while nothing but a human decision can move it.
- A **lesson** is what a change adds so that what went wrong does not happen again: a test, a fixture, a rule of the project or a document. A lesson about the standard rather than the project starts with `standard:`; nothing is sent anywhere.
- A goal's **reading** is one value of its metric and the time it was taken.

Age, author and the order of publication are read from a source the builder cannot write.

## Rules
| id | class | phase | measure | limit |
|---|---|---|---|---|
| FLOW-1 | A | pr | the size of a change | 1000 lines |
| FLOW-2 | A | pr | a change whose age has reached the limit, or cannot be read, stops the run and escalates to the human; the builder cannot approve it | 7 days |
| FLOW-3 | A | pr | a change whose author has another change, published earlier, that is open and does not wait for a human | 0 |
| FLOW-4 | A | pr | a change whose source is marked `defect`, or on which a rule failed 3 retries, whose record has no `lesson`: the lesson it adds, or `none, because` and a reason | 0 |
| FLOW-5 | A | pr | a goal under `Business Goals` of `docs/product.md` that does not state its metric, its target, where a reading is taken and how often | 0 |
| FLOW-6 | A | ship | deploying while a goal has no reading, or its latest is older than the goal states | 0 |

None accepts an exception: a change too large or too old is split. A change by a person is judged the same.

Whether a goal is reached is the human's to judge; no rule blocks on it. FLOW-6 does not apply where `docs/product.md` states `Deploys: nothing`.

## Not assessed

- The publications of a request, their authors or their dates cannot be read.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Small CLs](https://google.github.io/eng-practices/review/developer/small-cls.html), Google | 1000 lines is usually too large | FLOW-1 |
| [DORA](https://dora.dev/capabilities/working-in-small-batches/): working in small batches | a batch that takes more than a week is too big | FLOW-2 |
| [DORA](https://dora.dev/capabilities/wip-limits/): WIP limits; [Open Guide to Kanban](https://kanbanguides.org/open-guide-to-kanban/) 2025.7 | limit the work in progress | FLOW-3 |
| [Harness engineering](https://openai.com/index/harness-engineering/), OpenAI, 2026-02-11 | a failure is fed back into the repository | FLOW-4 |

Added, because none of these sets them: the limit of one change, and the reading of goals. Cut: work visibility, which is derived from records, tracker and forge; customer feedback, which reaches the loop as the source of a change; review of risks, which is intent.
