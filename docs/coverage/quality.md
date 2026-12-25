# Product quality coverage

States are those of [coverage](../coverage.md).

## ISO/IEC 25010

| characteristic | subcharacteristics | state | rules or what is missing |
|---|---|---|---|
| Functional suitability | completeness, correctness, appropriateness | partial | E2E-2, TST, WF-1; LOOP-6 traces requests proven by a test or fixture; completeness of the whole is not judged |
| Performance efficiency | time behaviour, capacity | covered | PERF-1 to PERF-4 |
| Performance efficiency | resource utilization | partial | CAP stops near a ceiling, not on how much is used; COST bounds money |
| Compatibility | interoperability | covered | API |
| Compatibility | co-existence | out | a property of the platform that runs the product |
| Interaction capability | inclusivity | partial | A11Y covers disabilities, I18N languages and formats; not other cultural conventions |
| Interaction capability | error protection | partial | API-6 rejects bad values; USE-1 to USE-3 destructive slips |
| Interaction capability | recognizability, learnability, operability, engagement, assistance, self-descriptiveness | gap | no rule beyond accessibility and USE |
| Reliability | availability, fault tolerance, recoverability | covered | OPS, RES, CON, DATA-4, DATA-5 |
| Reliability | faultlessness | partial | TST-7, LOOP-4; no measure of defects left open |
| Security | confidentiality, integrity, authenticity, accountability, non-repudiation, resistance | partial | SEC-6, OBS-3; the minimum level asks little of accountability and non-repudiation |
| Maintainability | modularity, reusability, analysability, modifiability, testability | covered | code and test rules, JDG-1, JDG-2 |
| Flexibility | adaptability, replaceability | covered | layout, ARC-1, adapters |
| Flexibility | scalability | partial | PERF-3 covers overload, not growth |
| Flexibility | installability | covered | DOC-6, REL-1 |
| Safety | operational constraint, risk identification, fail safe, hazard warning, safe integration | out | physical harm needs sector standards; a product with that risk should be refused until they are added |

## SWEBOK V4

| knowledge area | state | rules or what is missing |
|---|---|---|
| Requirements | partial | product.md, journeys, change records and LOOP-6; no description of the whole product |
| Architecture, Design, Construction | covered | code rules |
| Testing | covered | tests |
| Operations | partial | operation, OPS-6, INF-1 to INF-5; routine operational tasks are not ruled |
| Maintenance | partial | versioning, LOOP-4 and OPS-6 for defects and incidents |
| Configuration management | partial | control paths, lock, INF-1, INF-2; no identification of configuration baselines per release |
| Management | partial | intake by LOOP-1 and JDG-4; order and progress are not checked |
| Process | partial | phases and WF rules |
| Models and methods | covered | layout, domain rules |
| Quality | partial | the gate and the judge; their specification is open |
| Security | partial | see [security](security.md) |
| Professional practice | partial | LIC-1 to LIC-5; nothing on professional responsibility |
| Economics | covered | cost |
| Computing, mathematical, engineering foundations | out | knowledge of who builds, not a property of the product |
