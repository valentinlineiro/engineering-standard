# The pending rules by what checking them takes

The 190 rules of `pending-rules` on 2026-12-29, each in one group. The group is read from the rule's row, not tried: a check may show that a rule belongs elsewhere.

| Group | Rules | What a check takes |
|---|---|---|
| Code structure | 23 | The parser the gate already has. |
| Change and record | 11 | One reader of the change record, plus the diff the gate already reads. |
| Files the repository holds | 17 | The document reader the gate already has, over root files and `docs/product.md`. |
| One external tool | 15 | An adapter around a tool, as `SEC-1` has. |
| Declared and described | 25 | A declaration format and its reader: interfaces, data, telemetry, agents, models. |
| Proven by a test | 26 | One mechanism that ties a test to what it proves. |
| Running system, release or platform | 65 | Observed state: the code host, production, a record store, built artifacts. |
| Judgement | 8 | One judge adapter and calibrated rubrics. |

## First batches
The order here is superseded by `docs/roadmap.md`, items 5 and 6.
1. Syntax in one file: COM-1, COM-2, FUN-1, INH-1, TST-4, TST-5, NUL-1, DEM-1, OCP-1.
2. Layers and roles: ARC-1, MOD-1, CMP-1, DLV-1, UC-1, LAY-3, DOM-1, DOM-2, ERR-1, ERR-3.
3. The change record: the rules of *Change and record*.

## Code structure
ARC-1, MOD-1, DEM-1, NUL-1, DOM-1, DOM-2, UC-1, OCP-1, INH-1, CMP-1, DLV-1, ERR-1, ERR-3, MIN-1, COM-1, COM-2, FUN-1, LAY-3, TST-1, TST-4, TST-5, DBL-1, DBL-2.

## Change and record
LOOP-1, LOOP-2, LOOP-3, LOOP-4, LOOP-5, WF-1, WF-2, DEP-1, FLOW-1, FLOW-4, INF-5.

## Files the repository holds
FLOW-5, PERF-1, OPS-1, SEC-8, SEC-12, REL-9, LIC-1, LIC-4, LIC-5, DATA-6, I18N-1, I18N-6, COST-1, VER-1, VER-2, EXC-4, E2E-2.

## One external tool
LIC-2, SEC-2, SEC-3, SEC-4, SEC-7, REL-11, DOC-4, DOC-6, TST-6, TST-7, TST-9, TST-10, IT-2, DRIFT-1, I18N-5.

## Declared and described
API-1, API-3, API-4, USE-1, DATA-1, DATA-2, DATA-9, OBS-2, OBS-4, OBS-5, AGT-1, AGT-2, AGT-3, AGT-4, AGT-5, AGT-6, AGT-7, AGT-8, MDL-1, MDL-3, MDL-7, INF-1, I18N-4, I18N-7, I18N-8.

## Proven by a test
API-2, API-5, API-6, DATA-3, DATA-7, DATA-8, CON-1, CON-2, CON-3, RES-1, RES-2, RES-3, RES-4, MDL-2, MDL-4, MDL-6, I18N-2, I18N-3, PERF-4, ERR-2, IT-1, USE-3, OBS-1, OBS-3, LOOP-6, SEC-6.

## Running system, release or platform
ACC-1, ACC-2, ACC-3, ACC-4, ACC-5, ACC-6, CAP-1, CAP-2, CAP-3, COST-2, COST-3, COST-4, COST-5, COST-6, COST-7, COST-8, FLOW-2, FLOW-3, FLOW-6, INF-2, INF-3, INF-4, OPS-2, OPS-3, OPS-4, OPS-5, OPS-6, SEC-5, SEC-9, SEC-10, SEC-11, SEC-15, REL-1, REL-2, REL-3, REL-4, REL-5, REL-6, REL-7, REL-8, REL-10, REL-12, REL-13, EVD-1, EVD-2, EVD-3, EVD-4, DATA-4, DATA-5, DATA-10, API-7, VER-3, VER-4, VER-6, VER-7, E2E-1, A11Y-1, A11Y-2, I18N-9, I18N-10, PERF-2, PERF-3, MDL-5, USE-2, LIC-3.

## Judgement
JDG-1, JDG-2, JDG-3, JDG-4, SEC-13, VER-5, A11Y-3, I18N-11.
