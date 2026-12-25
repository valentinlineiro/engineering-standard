# Security coverage

States are those of [coverage](../coverage.md).

## OSPS Baseline 2026.08.28

| controls | subject | state | rules or what is missing |
|---|---|---|---|
| AC-01, AC-02 | second factor, least privilege for people | gap | forge access of people |
| AC-03 | protected main branch | partial | [rules](../../constitution/rules.md) assume it in phase `main`; no rule checks it |
| AC-04, BR-01 | job permissions, untrusted metadata | covered | SEC-4 |
| BR-02 | unique release identifier | covered | REL-1, REL-2; VER for the standard |
| BR-03 | encrypted official channels | adapter | |
| BR-04 | release notes with security changes | gap | |
| BR-05 | standard dependency tooling | adapter | |
| BR-06 | signed releases | covered | SEC-5, EVD |
| BR-07 | secrets out of the repository, rotation policy | partial | SEC-1; rotation is missing |
| DO-01, DO-07 | user and build guides | covered | DOC-1, DOC-6 |
| DO-02 | how to report defects | gap | |
| DO-03 | how to verify a release | gap | |
| DO-04, DO-05 | support period | gap | |
| DO-06 | how dependencies are chosen and tracked | covered | DEP-1, lock as control path |
| GV-01 to GV-04 | members, roles, discussion, contribution | gap | |
| LE-01 to LE-03 | licence and contributor authorization | gap | DOC-1 only asks README to name one |
| QA-01 | public repository | out | a product may be private |
| QA-02 | dependency list and bill of materials | partial | lock; no bill of materials |
| QA-03, QA-06 | checks and tests before merge | covered | phase `pr`, TST |
| QA-04 | several repositories | partial | E2E-1 pins them; no security parity |
| QA-05 | no binaries in the repository | gap | |
| QA-07 | approval by another than the author | gap | CTL-1 covers control paths only |
| SA-01, SA-02 | design and interface descriptions | covered | DOC-2, API-1 |
| SA-03 | assessment and threat model per release | partial | SEC-6 verifies requirements; no threat model |
| VM-01 to VM-03 | disclosure policy, contact, private report | gap | |
| VM-04 | publish vulnerabilities and non-affected | gap | SEC exceptions hold the reasons, unpublished |
| VM-05, VM-06 | thresholds, blocking scans | covered | SEC-2, SEC-3, SEC-7; licences missing |

## NIST SSDF 1.1

| practice | subject | state | rules or what is missing |
|---|---|---|---|
| PO.1 | security requirements | covered | SEC-6 |
| PO.2 | roles and responsibilities | gap | |
| PO.3 | toolchains | covered | gate and adapters |
| PO.4 | criteria for security checks | covered | SEC limits |
| PO.5 | secure development environments | gap | only SEC-4 and EVD-1 |
| PS.1 | protect code from tampering | partial | CTL-1; access of people missing |
| PS.2 | verify release integrity | covered | SEC-5 |
| PS.3 | archive each release | partial | EVD-3 keeps records, not artifacts |
| PW.1, PW.2 | secure design and its review | partial | ASVS only; no threat model |
| PW.4 | reuse secured software | covered | DEP-1, SEC-2 |
| PW.5 | secure coding | covered | SEC-3, code rules |
| PW.6 | hardened build | adapter | |
| PW.7, PW.8 | analyse and test | partial | SEC-3, SEC-6; no dynamic or fuzz testing |
| PW.9 | secure default settings | covered | SEC-6, through ASVS |
| RV.1 | identify vulnerabilities continuously | partial | SEC-7; no reports from outside |
| RV.2 | assess and remediate | partial | exceptions of 180 days; no time to fix |
| RV.3 | root cause | gap | |
