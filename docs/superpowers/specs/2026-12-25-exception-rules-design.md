# Exception rules: design

## Intent
An exception is the owner's decision about one finding: the builder proposes it, the owner approves it, and no accepted risk stays accepted without being decided again.

## Approaches
- **A. Check the register.** Malformed, expired and unused lines. An expiry blocks an unrelated change without notice.
- **B. A plus the life cycle (chosen).** A warning before expiry and a limit on every date.
- **C. B plus a ratchet on the number of lines.** A new vulnerability with no fix would be blocked by the count.

## Design

### `constitution/exceptions.md`
The convention moves here from `rules.md`. A finding that cannot be fixed is never suppressed in code. It is a line of the root file `exceptions`: rule, subject, date (`YYYY-MM-DD`) or `-`, reason. The part of each rule says what may be excepted, how the subject is written and whether it has a date.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| EXC-1 | A | hook | a line that names a rule that accepts none, whose subject is not written as its part states, with no reason, with a date more than 180 days ahead or later than its part allows, or with `-` where its part states a date | 0 |
| EXC-2 | A | hook | a line whose date has passed | 0 |
| EXC-3 | A | hook | a line that excepts no finding of the rules it covers, in a run that ran them over its subject | 0 |
| EXC-4 | A | nightly | a line whose date is within 14 days | 0 |

- An expired line excepts nothing. For a change that answers an incident or a vulnerability entry it still counts, and EXC-2 does not stop it, so a date does not block a repair.
- EXC-3 is judged in every phase that runs the line's rule, and not where the rule could not run.
- EXC-4 stops the nightly run and escalates; it blocks no change. The human renews the line or lets the finding block.
- No rule of this part accepts an exception.

### The builder proposes
`exceptions` joins the control paths a builder may propose a change to. CTL-1 escalates it with each line added or changed. The line may be in the same change as the code, because a finding that change introduces would otherwise have no way through. A later date is a new line to approve.

### Elsewhere
`rules.md` keeps a pointer and lists the part; ADR 0031; four `pending-rules` entries; `coverage.md` loses its last topic without rules.

## Non-goals
Recording who approved a line, which the history holds; limiting how many lines there are; changing what each rule may except.

## Sources
NIST OSCAL plan of action and milestones, where an accepted risk is recorded with the risk; vendor guidance on exception registers, read through summaries. No standard sets a duration. The 180 and 14 days are this constitution's own.

## After review
Where this differs from the design above, the parts hold.

- A line has four tab separated fields. SEC-2 and SEC-3 reasons start with their kind, and only `accepted` has a date, which is required.
- A SEC-2 line never answers an exploited entry, and answers only what it names.
- The repair delay is 14 days, for lines live when the entry was dated, and covers the runs that deliver the change.
- EXC-3 judges a one-change rule's line only where it is added, needs every covered rule to have run, and does not stop a repair.
- EXC-4 also runs on supported LTS branches.
