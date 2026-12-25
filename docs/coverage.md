# Coverage

What published catalogs ask of software engineering, set against the rules of the [constitution](../constitution/rules.md). It exists so that "no topic is left" can be checked instead of remembered. Read 2026-12-25.

## States

| state | meaning |
|---|---|
| covered | rules block what the item asks |
| partial | rules block part of it; the rest is named |
| gap | no rule, and the constitution should have one |
| adapter | depends on a technology, so an adapter states it |
| out | proposed as outside the standard, with the reason; the owner decides |

A rule counts as covering even while it is in `pending-rules`: this measures what is required, not what is checked.

## Matrices

- [Security](coverage/security.md): OSPS Baseline 2026.08.28, NIST SSDF 1.1.
- [Product quality](coverage/quality.md): ISO/IEC 25010, SWEBOK V4.
- [Process](coverage/process.md): ISO/IEC/IEEE 12207, DORA capabilities.
- [Agentic work](coverage/agentic.md): OWASP agentic top 10, NIST AI 600-1, Anthropic harness practices.

## Topics to define

Gaps and partials of the four matrices, grouped. Order is the proposed one.

| topic | what is missing |
|---|---|
| Agent work | left after the work rules: documented tools; sharing work among several agents |
| Agent security | left after the agent rules: communication between agents; isolation of the workspace; origin of models, skills and tool servers; detecting misbehaviour |
| Intake and requirements | left after the trace: the order in which work is taken; keeping requests proven by other than a test or fixture |
| Flow and validation | left after the flow rules: whether a reached target is acted on; lessons of a request abandoned before anything merges |
| Defects and incidents | left after LOOP-4 and OPS-6: severity and communication during an incident; a defect nobody reports; where users report one |
| Vulnerability response | left after SEC-8 to SEC-11: a disclosure policy beyond contact and time to answer; VEX for what does not affect |
| Verification depth | left after SEC-12 to SEC-15, TST-9 and TST-10: scanning the deployed product; generated text artifacts; test data beyond personal data (DATA-9) is only judged |
| Licensing | left after LIC-1 to LIC-5: third-party code copied into the tree; base images and system packages; licence marks per file; patents and trademarks |
| Infrastructure and configuration | left after INF-1 to INF-5: security requirements of infrastructure; a layout for infrastructure repositories; how providers and dependencies are chosen beyond a justification |
| Access and governance | left after ACC-1 to ACC-6: whether a declared access is still used; recovery of a single owner’s account; roles other than owner; public discussion |
| Release and end of life | left after REL-4 to REL-13: keeping versions whose support ended; telling installed copies; a minimum support period |
| Usability and capacity | left after USE-1 to USE-3 and CAP-1 to CAP-3: learnability, recognizability, operability, engagement, assistance and self-descriptiveness; user errors other than bad values and destructive slips; how much a product consumes; planning beyond 30 days |
| Products that use a model | left after MDL-1 to MDL-7: truth, tone and bias; watching live outputs; training; what is sent to a model beyond the data rules |
| Internationalisation | left after I18N-1 to I18N-11: right-to-left writing; confusable characters; cultural conventions beyond formats |
| Exceptions | from no catalog: the convention in the rules has no rule id |

The open specification of the gate, adapters and judge stays where the rules list it, under `Open`.

## Limits of this matrix

- ISO/IEC 25010, ISO/IEC/IEEE 12207 and SWEBOK were read from secondary sources (iso25000.com and Wikipedia), not from the standards. The 12207 list is that of the 2026 edition; its source says 30 processes and omits Measurement, taken from the 2017 edition.
- Only the names of the OWASP agentic risks were used, not its guide.
- ISO/IEC 5338 and ISO/IEC 42001 were not read.
- A state is a reading of the rule text by the author of the matrix. No check verifies it.
