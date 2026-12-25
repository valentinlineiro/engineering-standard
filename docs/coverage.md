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
| Agent work | the loop from event to outcome; stated done criteria; review by another than the author; resumption between sessions; several agents on one repository; record of what the builder did |
| Agent security | untrusted text that reaches the builder; the tools, permissions and isolation of the builder; instructions and memory as control paths; pinned models, skills and tool servers; independence of the judge |
| Intake and requirements | what enters, in what order; each request traced to a test, beyond critical journeys |
| Defects and incidents | a test that fails without the fix; what follows an incident; root cause |
| Vulnerability response | how reports arrive; time to fix |
| Licensing | the product's licence; licences accepted in dependencies; contributor authorization |
| Infrastructure and configuration | production described in the repository; manual changes detected |
| Access and governance | who decides; who holds which access; second factor; protection of the main branch as a rule |
| Release and end of life | release notes; bill of materials; support period; retirement of a product |
| Products that use a model | behaviour that is not deterministic; instruction injection; harmful or invented output |
| Exceptions | a rule of their own |
| Internationalisation | languages, time zones, encodings |

## Limits of this matrix

- ISO/IEC 25010, ISO/IEC/IEEE 12207 and SWEBOK were read from secondary sources (iso25000.com and Wikipedia), not from the standards. The 12207 list is that of the 2026 edition and has 29 processes where its source says 30.
- Only the names of the OWASP agentic risks were used, not its guide.
- ISO/IEC 5338 and ISO/IEC 42001 were not read.
- A state is a reading of the rule text by the author of the matrix. No check verifies it.
