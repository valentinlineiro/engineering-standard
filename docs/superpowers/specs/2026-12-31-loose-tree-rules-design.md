# Loose tree rules: WF-1, TST-1 and SEC-8

First of three batches of rules decided by reading the tree and the diff (#63). The other two are architecture (ARC-1, MOD-1, UC-1, CMP-1, DLV-1) and domain, errors and doubles (LAY-3, DOM-1, DOM-2, ERR-1, ERR-3, DBL-1).

## Intent

Close the three that need no new reader: no network, no test run, no new dependency.

## Approaches

- **A (chosen).** Judge each from what the gate already reads: the diff, the parsed units and the root files.
- B. Wait for test results and judge TST-1 by coverage, which shows a use case is executed, not only named. It blocks all three on the report reader.

## WF-1

A change fails when it touches code of a product under `src/main/<module>/domain/` or `src/main/<module>/application/` and no file of the same kind under `src/test/{unit,it,e2e,fuzz}/` of that product. The layer is the folder after the module, so a folder named `domain` deeper down is not one. A `.md` file is not code. A change to `doubles/` or `kit/` alone does not count: it proves nothing. A test the change removes proves only the removal of production. Renames, deletions and comment-only edits of production count, as the rule's text has no exception for them.

## TST-1

- A **use case** is what UT-1 already takes it to be: a unit of `application/` that holds no contract, other than a `mod.rs` with no function.
- It has a **unit test** when the unit under `src/test/unit/` that mirrors it has a test whose body names something the use case exports, which a private item is not.
- A **test without an assertion** is a test, at any level, whose body holds none of the macros listed in `adapters/rust/assertions`, written in it or inside another macro, and that expects no panic and is no `test_case` that states its result. An assertion inside a function the test calls does not count.

This repository breaks the first part in four units: `check_agents`, `check_files`, `standing` and `timed`. Their tests come in the same change. A text scan finds no test without an assertion.

## SEC-8

`SECURITY.md` at the root has three sections, each with text: `## Contact`, `## Report privately` and `## First answer`. The last holds a number of hours or days. The gate cannot tell that the contact answers.

This repository's file names GitHub's private vulnerability reporting for the first two, with no email address, and 14 days. `templates/security.md` gives adopters the same shape.

## Each rule

A pass and a fail fixture, its line removed from `pending-rules`, and one change record.

## Not covered

Whether a test proves anything: LOOP-2, TST-7 and JDG-4.
