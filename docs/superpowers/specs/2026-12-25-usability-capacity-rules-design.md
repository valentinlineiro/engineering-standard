# Usability and capacity rules: design

## Intent
A person cannot lose what they stored by one slip, and production does not fill up or expire without warning.

## Approaches
- **A. Only what a check can decide (chosen).** Protection against destructive mistakes, and ceilings of production.
- **B. A plus a judge rubric** on whether views, help and errors explain themselves: an eighth uncalibrated rubric, and a judge does not show that a person learns.
- **C. B plus measured task completion** in production: needs real users and no product has them yet.

## Design

### `constitution/usability.md`
A **destructive operation** removes something a person or consumer stored, or changes several such things in one call. It is **undoable** when an operation of the product brings back what it removed or changed for at least 7 days.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| USE-1 | A | pr | an operation that removes stored data, or changes several items in one call, that its interface description does not mark destructive | 0 |
| USE-2 | A | rc | a destructive operation a person does through a user interface that is neither undoable nor completed only after a separate step that names what will be lost | 0 |
| USE-3 | A | pr | a destructive operation whose targets the caller does not name one by one (a filter, "all") that is neither undoable nor offers a preview that changes nothing and refuses to run unless the caller confirms what it affects | 0 |

A call that names its one target through a machine interface needs no confirmation. Each is shown by a test. Erasing personal data (DATA-7) is not made undoable, so it confirms. What a timer or retention removes is not a person's operation.

### `constitution/capacity.md`
A **ceiling** is a limit of production that use consumes and beyond which the product fails or refuses work: storage, connections, a provider quota, the range of an identifier. Money is COST. The infrastructure adapter states the ceilings of each kind of resource and how their use is read, and why any is left out. A ceiling is **near** when more than 80 % is used, or the growth of the last 7 days fills it within 30.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| CAP-1 | A | ship | deploying without, for every ceiling, an alert when it becomes near, defined with its recipient under `slo/` | 0 |
| CAP-2 | A | ship | a deployment while a ceiling is near, or cannot be read, stops the run and escalates to the human; the builder cannot approve it | 0 |
| CAP-3 | A | ship | a certificate, domain name or credential production uses that expires within 14 days | 0 |

CAP-2 and CAP-3 also run nightly. Neither stops a deployment that raises that ceiling or replaces what expires, or that answers an incident. Before the first production deployment, and for `Deploys: nothing`, they pass. A store that fills itself by design and evicts, such as a cache, is not a ceiling.

No rule of either part accepts an exception. ADR 0028, `pending-rules`, coverage pages.

## Non-goals
Learnability, user engagement and the wording of help; capacity planning beyond the next 30 days; choosing what to scale.

## Sources
ISO/IEC 25010:2023 (definitions read through arc42); Command Line Interface Guidelines, clig.dev, on confirmation and dry run; WCAG 2.2, 3.3.4. No standard for capacity was found. The figures 7 days, 80 %, 7 and 30 days, and 14 days are this constitution's own.

## After review
Where this differs from the design above, the two parts hold.

- Destructive is defined by what the person loses: hiding, flagging and overwriting a single thing count; what can be rebuilt does not. User interfaces include those no journey uses.
- USE-2 and USE-3 say what their tests show. A command line may confirm by an option naming the target; erasing a person needs no preview.
- CAP-3 escalates and counts renewed certificates and credentials only when the renewal is overdue. A quota that resets is near only if exhausted before the reset.
- Store adapters and `externals` state ceilings too. The exemptions read the description.
- Error protection and resource utilization stay partial in the coverage pages.
