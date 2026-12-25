# Process coverage

States are those of [coverage](../coverage.md).

## ISO/IEC/IEEE 12207

| processes | state | rules or what is missing |
|---|---|---|
| Acquisition, supply | out | contracts between organisations |
| Life cycle model management | covered | constitution and versioning |
| Infrastructure management | gap | |
| Portfolio, human resource management | out | decisions of an organisation, not of a product |
| Quality management, quality assurance | covered | the gate |
| Knowledge management | partial | documentation and decision records; lessons missing |
| Project planning, assessment and control | partial | roadmap; progress is read from the tracker, no rule |
| Decision management | covered | decision records, DOC-5 |
| Risk management | partial | risk sections exist; nothing revisits them |
| Configuration management | partial | control paths |
| Information management | covered | documentation |
| Business analysis, stakeholder needs, requirements | partial | product.md; no traceability |
| Architecture, design, implementation | covered | code rules |
| System analysis | out | a technique, not an outcome |
| Integration, verification | covered | tests, phases |
| Transition | covered | `release`, `ship` |
| Validation | gap | nothing asks whether a goal was reached after release |
| Operation | partial | operation; incidents missing |
| Maintenance | partial | defects missing |
| Disposal | gap | retirement of a product |

## DORA capabilities

| capabilities | state | rules or what is missing |
|---|---|---|
| Test automation, continuous integration | covered | tests, phases |
| Continuous delivery, deployment automation | covered | REL |
| Database change management | covered | DATA-1 to DATA-3 |
| Monitoring and observability, proactive failure notification | covered | OBS, OPS |
| Pervasive security | covered | security |
| Code maintainability | covered | code rules |
| Documentation quality | covered | documentation |
| Version control | partial | assumed, main branch rules not checked |
| Trunk-based development, working in small batches | gap | no limit on the size or age of a change |
| Work in process limits | gap | |
| Visibility of work, visual management | gap | |
| Streamlining change approval | partial | only intent escalates; review by another is missing |
| Customer feedback, user-centric focus, business monitoring | gap | the Validation gap above |
| Test data management | partial | DATA-9 |
| Flexible infrastructure, platform engineering | adapter | |
| AI stance, AI-accessible internal data, healthy data ecosystems | partial | see [agentic](agentic.md) |
| Learning culture | gap | lessons of [the agent loop](../superpowers/specs/2026-12-24-agent-loop-design.md) |
| Loosely coupled teams | covered | MOD-1 |
| Team experimentation, choosing tools, culture, leadership, job satisfaction, well-being | out | about people in an organisation |
