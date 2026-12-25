# Process coverage

States are those of [coverage](../coverage.md).

## ISO/IEC/IEEE 12207

| processes | state | rules or what is missing |
|---|---|---|
| Acquisition, supply | out | contracts between organisations |
| Life cycle model management | covered | constitution and versioning |
| Infrastructure management | partial | SEC-4; production is not described in the repository |
| Portfolio, human resource management | out | decisions of an organisation, not of a product |
| Quality management, quality assurance | partial | the gate; its specification is open |
| Measurement | partial | TST-7, OPS-1, COST-6 to COST-8 measure; no measurement process |
| Knowledge management | partial | documentation and decision records; lessons missing |
| Project planning, assessment and control | partial | roadmap; progress is read from the tracker, no rule |
| Decision management | covered | decision records, DOC-5 |
| Risk management | partial | risk sections exist; nothing revisits them |
| Configuration management | partial | control paths |
| Information management | covered | documentation |
| Business analysis, stakeholder needs, requirements | partial | product.md; requests proven by a test or fixture are traced (LOOP-6) |
| Architecture, design, implementation | covered | code rules |
| System analysis | out | a technique, not an outcome |
| Integration, verification | covered | tests, phases |
| Transition | covered | `release`, `ship` |
| Validation | partial | E2E-2, PERF-2 and OPS validate critical journeys; goals are never measured |
| Operation | partial | operation; incidents missing |
| Maintenance | partial | defects missing |
| Disposal | partial | API-4, API-7, DATA-7, DATA-10 retire interfaces and data; not a product |

## DORA capabilities

| capabilities | state | rules or what is missing |
|---|---|---|
| Test automation, continuous integration | covered | tests, phases |
| Continuous delivery, deployment automation | covered | REL |
| Database change management | covered | DATA-1 to DATA-3 |
| Monitoring and observability, proactive failure notification | covered | OBS, OPS |
| Pervasive security | partial | see [security](security.md) |
| Code maintainability | covered | code rules |
| Documentation quality | covered | documentation |
| Version control | partial | assumed, main branch rules not checked |
| Trunk-based development, working in small batches | partial | WF-2 bounds the scope; no limit on the size or age of a change |
| Work in process limits | gap | |
| Visibility of work, visual management | gap | |
| Streamlining change approval | covered | only intent escalates; JDG-4 reviews by another than the author |
| Customer feedback, user-centric focus, business monitoring | gap | the Validation gap above |
| Test data management | partial | DATA-9 |
| Flexible infrastructure, platform engineering | adapter | |
| AI stance | partial | the constitution states what the builder may not do; no statement of permitted tools |
| AI-accessible internal data, healthy data ecosystems | partial | documents and data are described; nothing says the builder can reach them |
| Learning culture | gap | lessons of [the agent loop](../superpowers/specs/2026-12-24-agent-loop-design.md) |
| Loosely coupled teams | partial | MOD-1 bounds module dependencies; not independent release |
| Team experimentation, choosing tools, culture, leadership, job satisfaction, well-being | out | about people in an organisation |
