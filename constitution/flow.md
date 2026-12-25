# Flow rules

Part of the [engineering constitution](rules.md); its conventions apply here. Work stays small, does not pile up and leaves a lesson when it goes wrong. A goal nobody reads cannot guide what comes next.

## Words

- The **size** of a change is the lines it adds plus the lines it removes against its base, in every text file, tests and documents included. A file deleted counts as one line; a file moved counts the lines edited, or one if none. The [change record](work.md), locks, reproducible generated code, and the lists a migration keeps (baselines, `pending-rules`, `exceptions`) do not count.
- A **request** is what a [source](work.md) asks; other references to it are the same request. An **attempt** is one change for it, abandoned or not.
- A change is **published** when it first leaves its run's workspace. Its **author** is the authenticated identity that published it.
- The **age** of a change is the time since the first publication or recorded run of any attempt at its request, waiting for a human excluded.
- A change is **open** from its publication until it is merged or abandoned. It **waits for a human** once a run has escalated it and every other rule passes.
- A **lesson** is what a change adds so that what went wrong does not happen again: a test, a fixture, a rule of the project or a document. A lesson about the standard rather than the project starts with `standard:`; nothing is sent anywhere.
- A goal's **reading** is one value of its metric and the time it was taken.

Age, author, order of publication, whether a change waits, failed retries and readings are read from a source the builder cannot write. Retries are counted over every attempt.

## Rules
| id | class | phase | measure | limit |
|---|---|---|---|---|
| FLOW-1 | A | pr | the size of a change | 1000 lines |
| FLOW-2 | A | pr | an open change whose age has reached the limit, or cannot be read, stops the run and escalates to the human; the builder cannot approve it | 7 days |
| FLOW-3 | A | pr | a change whose author has another change, published earlier, that is open and does not wait for a human; not applied to a change whose source is marked `defect` | 0 |
| FLOW-4 | A | pr | a change whose source is marked `defect`, or on which a rule failed 3 retries, whose record has no `lesson`: the lesson it adds, or `none, because` and a reason | 0 |
| FLOW-5 | A | pr | a goal under `Business Goals` of `docs/product.md` that does not state its metric, its target, where a reading is taken and how often | 0 |
| FLOW-6 | A | ship | a deployment while a goal has no reading, its latest is older than the goal states, or it cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |

FLOW-2 also runs at `nightly`, so that a change that nothing runs again does not escape it. None accepts an exception. A change too large is split; one too old waits for the human to approve it or abandon the request. A change by a person is judged the same.

Whether a goal is reached is the human's to judge; no rule blocks on it. Before the first production deployment FLOW-6 passes, and it does not apply where `docs/product.md` states `Deploys: nothing`.

## Not assessed

- The attempts at a request, their authors, dates or failed retries cannot be read.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Small CLs](https://google.github.io/eng-practices/review/developer/small-cls.html), Google | 1000 lines is usually too large | FLOW-1 |
| [DORA](https://dora.dev/capabilities/working-in-small-batches/): working in small batches | a batch that takes more than a week is too big | FLOW-2 |
| [DORA](https://dora.dev/capabilities/wip-limits/): WIP limits; [Open Guide to Kanban](https://kanbanguides.org/open-guide-to-kanban/) 2025.7 | limit the work in progress | FLOW-3 |
| [Harness engineering](https://openai.com/index/harness-engineering/), OpenAI, 2026-02-11 | a failure is fed back into the repository | FLOW-4 |

Added, because none of these sets them: the limit of one change, and the reading of goals. Cut: work visibility, which is derived from records, tracker and forge; customer feedback, which reaches the loop as the source of a change; review of risks, which is intent.
