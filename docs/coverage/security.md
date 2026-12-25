# Security coverage

States are those of [coverage](../coverage.md).

## OSPS Baseline 2026.08.28

| controls | subject | state | rules or what is missing |
|---|---|---|---|
| AC-01, AC-02 | second factor, least privilege for people | covered | ACC-1, ACC-2, ACC-4; extra access is detected, not prevented |
| AC-03 | protected main branch | covered | ACC-3 |
| AC-04, BR-01 | job permissions, untrusted input to jobs | partial | SEC-4; declared permissions need not be minimal, and input of trusted collaborators is not covered |
| BR-02 | unique release identifier | partial | REL-1, REL-2 tie digests; two releases may share a version identifier |
| BR-03 | encrypted official channels | adapter | |
| BR-04 | release notes with security changes | gap | |
| BR-05 | standard dependency tooling | adapter | |
| BR-06 | signed releases | covered | SEC-5, EVD |
| BR-07 | secrets out of the repository, rotation policy | covered | SEC-1; SEC-15 bounds the age of a stored secret |
| DO-01, DO-07 | user and build guides | covered | DOC-1, DOC-6 |
| DO-02 | how to report defects | partial | DOC-1 requires Contributing, with where to ask; no guide to report a defect |
| DO-03 | how to verify a release | gap | |
| DO-04, DO-05 | support period | gap | |
| DO-06 | how dependencies are chosen and tracked | partial | DEP-1 justifies each, a lock pins them; no description of the process |
| GV-02, GV-03 | public discussion, contribution guide | partial | DOC-1 and JDG-3 require Contributing as Standard Readme states it; no requirements for acceptable contributions |
| GV-01, GV-04 | members, roles, access grants | covered | the file `access`, ACC-1, CTL-1; roles are owner and not owner |
| LE-01 | contributor authorization | partial | LIC-4: contributors other than owners and the builder |
| LE-02, LE-03 | licence of source and releases | partial | LIC-1, LIC-3, LIC-5; nothing requires a free licence |
| QA-01 | public repository | out | a product may be private |
| QA-02 | dependency list and bill of materials | partial | lock; no bill of materials |
| QA-03, QA-06 | checks and tests before merge | covered | phase `pr`, TST |
| QA-04 | several repositories | covered | E2E-1 pins them; ACC-6, and ACC rules over every repository |
| QA-05 | no binaries in the repository | partial | SEC-14; generated text artifacts are not detected |
| QA-07 | approval by another than the author | partial | a run judges each change and an owner approves intent; a second person is not required ([access](../../constitution/access.md)) |
| SA-01, SA-02 | design and interface descriptions | covered | DOC-2, API-1 |
| SA-03 | assessment and threat model per release | partial | SEC-6 and threats by entry (SEC-12, SEC-13); not revisited per release |
| VM-01 to VM-03 | disclosure policy, contact, private report | partial | SEC-8: contact, private way and time to answer; no coordinated disclosure terms |
| VM-04 | publish vulnerabilities and non-affected | partial | SEC-11 publishes fixed ones; no VEX for what does not affect |
| VM-05, VM-06 | thresholds, blocking scans | partial | SEC-2, SEC-3, SEC-7, LIC-2; no written policy |

## NIST SSDF 1.1

| practice | subject | state | rules or what is missing |
|---|---|---|---|
| PO.1 | security requirements | partial | SEC-6 for the application; infrastructure is described and watched (INF) but has no security requirements; none for third-party components |
| PO.2 | roles and responsibilities | partial | owners and their approvals; no other roles |
| PO.3 | toolchains | partial | CTL-1, SEC-4, EVD-1; the gate and adapter specification is open |
| PO.4 | criteria for security checks | covered | SEC limits |
| PO.5 | secure development environments | partial | SEC-4, EVD-1 |
| PS.1 | protect code from tampering | covered | CTL-1, ACC-1 to ACC-5 |
| PS.2 | verify release integrity | partial | SEC-5 at `ship`; acquirers get no way to verify |
| PS.3 | archive each release | partial | EVD-3 keeps records, not artifacts |
| PW.1, PW.2 | secure design and its review | partial | ASVS and threats by entry; no design review beyond the judge |
| PW.4 | reuse secured software | covered | DEP-1, SEC-2 |
| PW.5 | secure coding | covered | SEC-3, code rules |
| PW.6 | hardened build | adapter | |
| PW.7, PW.8 | analyse and test | partial | SEC-3, SEC-6, TST-9, TST-10; nothing scans the deployed product |
| PW.9 | secure default settings | covered | SEC-6, through ASVS |
| RV.1 | identify vulnerabilities continuously | partial | SEC-7 and reports from outside; no policy of roles and disclosure |
| RV.2 | assess and remediate | covered | SEC-9 deadlines; acceptance for at most 180 days |
| RV.3 | root cause | partial | FLOW-4 asks a lesson; nothing asks to look for similar vulnerabilities |
