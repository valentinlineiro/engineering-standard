# Incident rules: design

## Intent
A production incident must not end at the revert. It comes back as a change that says what caused it and why nothing caught it, and the system stops until it does.

## Approaches
- **A. The incident returns as a change (chosen).** Reuses the change record, `lesson`, LOOP-4, FLOW-4 and JDG-4. An incident with nothing to change in the repository ends as `none, because`.
- **B. A separate postmortem record** with its own actions. A second file type and an uncalibrated rubric; its actions duplicate requests.
- **C. DORA metrics as goals.** Blocks nothing.

## Design
In `constitution/operation.md`, a new `Incidents` section.

**Incident:** something that happened in production and is entered in the **incident register**: a deployment reverted, a burn-rate 14.4 alert that fired, data lost or exposed, or anything the human declares. The register is read from a source the builder cannot write. The builder may add to it, never remove or close. Events of one cause are one entry.

**Answered:** a change whose source is the entry has merged, or the human closed the entry with a reason (a false alarm).

| id | class | phase | measure | limit |
|---|---|---|---|---|
| OPS-6 | A | ship | deploying while an incident that happened 7 days ago or more is not answered, or the register cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |

- Returning to an earlier version is not a deployment under this rule, so a revert is never blocked.
- It passes before the first production deployment. `Deploys: nothing` leaves it out, as the other operation rules.
- Also runs at nightly, stated in prose.

Changes elsewhere:
- `work.md`: an incident entry is a source, and is marked `defect`. So LOOP-4 asks for a failing test when production code changes, FLOW-4 asks for a `lesson`, and FLOW-3 lets the fix pass other open work.
- JDG-4, eighth question: for an incident, the lesson also says why nothing caught it before it reached production.
- ADR 0021, `pending-rules` (OPS-6), coverage pages.

## Non-goals
Severity levels, on-call, communication with users, legal notification (Vulnerability response comes next), where users report a defect, the cost of an incident.

## Sources
SRE Book, ch. 14 and 15; NIST SP 800-61r3, RS.AN-03 and RC.RP-06 (those passages only). ISO/IEC 27035 and 20000-1 not read. The 7 days are this constitution's own, the same as FLOW-2.

## After review
Where this differs from the design above, this holds.
- The listed events are incidents whether entered or not; a missing entry is an unreadable register.
- The builder no longer adds entries: an entry it wrote would be a request of its own, and as `defect` it passed FLOW-3.
- The change for an incident leaves nothing of it to another change (JDG-4), and its lesson, added or `none`, says cause and why nothing caught it.
- An event after the entry is answered is a new entry, so a recurrence blocks again.
- `Deploys: nothing` is stated for OPS-6 itself.
