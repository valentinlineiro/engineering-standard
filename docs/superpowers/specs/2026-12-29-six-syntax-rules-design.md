# Check NUL-1, INH-1, TST-4, TST-5, COM-1 and COM-2

## Intent

Close six of the pending rules that need only the parser the gate already has,
in one PR, and learn whether batching is faster than one design per check.
Checked rules go from 33 to 39. No separate plan: this document is the brief.

## Approaches

- All nine syntax rules at once: OCP-1, DEM-1 and FUN-1 break our own code and
  need rulings first, so the six easy ones would wait.
- **Six now, three in a second design (picked).**
- Narrow the three in the Rust adapter until today's code passes: fast, but
  bends the rules to the code.

## Path rules

The gate already resolves every path a unit names (UT-3). Three more lists in
`adapters/rust/`, matched the same way, one path a line:

| Rule | List | Judged in | Paths |
|---|---|---|---|
| NUL-1 | `null-paths` | `domain/` and `application/` | `ptr::null`, `ptr::null_mut`, from `std` and `core` |
| TST-4 | `mock-paths` | every unit | the mocking crates (`mockall`, `mockito`, `faux`, `unimock` and the like), the HTTP fakes `wiremock` and `httpmock`, `mock_instant`, `tokio::time::pause` and `advance` |
| TST-5 | `wait-paths` | `src/test/` | `sleep` of `std::thread`, `tokio::time` and `async_std::task`, `tokio::time::sleep_until`, `std::thread::park_timeout` |

For NUL-1, `Option` is the absence type the adapter fixes.

## INH-1

Rust has no class that extends a class. The rule is reported as checked with
nothing to find.

## Comments

The adapter reads comments from the syntax tree, so text inside a string is
never a comment. Consecutive line comments are one comment.

COM-1:

- Commented-out code: a comment that is not documentation, has a line ending in
  `;`, `{` or `}`, and parses without error as items or statements.
- Restating: every word of the comment, articles apart, is a word of the name
  declared right after it. Documentation comments count.

COM-2, on every comment:

- banner: a run of four or more of `- = * # ~`;
- closing brace: any comment after a `}` on the same line;
- journal and attribution: a line starting with a date (`2026-01-31`),
  `@author`, `Author:`, `Written by`, `Created by` or `Modified by`;
- `TODO`, `FIXME` or `HACK` with no `#<number>` and no URL in the comment.

## What these checks miss

Each rule leaves `pending-rules` although the check is narrower than the text:

- TST-4: a hand-written spy or stub with behaviour.
- TST-5: polling without a deadline, and waits reached through our own code.
- COM-1: a restatement in other words; commented-out code that does not parse.
- COM-2: a journal written as prose.
- All six: files of other languages (queries, scripts, workflows).

## My calls, to check

- TST-5 judges only tests, because the rule is in the test constitution. A
  retry delay in production is allowed.
- HTTP fakes count as mocks.

## Left to the builder

File and type layout within the code limits. Tests come first. Violations the
checks find in our own code are fixed in the same PR, never exempted.

## Done when

The six ids are out of `pending-rules`, the gate passes on this repository, and
one adversarial review on a separate clone has had its fix pass.
