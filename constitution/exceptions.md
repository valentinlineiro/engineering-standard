# Exception rules

Part of the [engineering constitution](rules.md); its conventions apply here.

An **exception** is the human's decision to accept one finding. A finding that cannot be fixed is never suppressed in code (SUP-1, TST-8). It is a line of the file `exceptions` at the root: rule, subject, date (`YYYY-MM-DD`) or `-`, reason. The part of each rule says what may be excepted, how the subject is written and whether it has a date. Only a rule that says what may be excepted accepts one.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| EXC-1 | A | hook | a line that names a rule that accepts none, whose subject is not written as its part states, with no reason, with a date more than 180 days ahead or later than its part allows, or with `-` where its part states a date | 0 |
| EXC-2 | A | hook | a line whose date has passed | 0 |
| EXC-3 | A | hook | a line that excepts no finding of the rules it covers, in a run that ran them over its subject | 0 |
| EXC-4 | A | nightly | a line whose date is within 14 days | 0 |

An expired line excepts nothing. For a change that answers an [incident](operation.md) or a [vulnerability entry](security.md) it still counts, and EXC-2 does not stop it, so a date does not block a repair. EXC-3 is judged in every phase that runs the line's rule, and not where the rule could not run. EXC-4 stops the nightly run and escalates; it blocks no change, and the human renews the line or lets the finding block. A later date is a new line to approve.

`exceptions` is a control path the builder may propose a change to, in the same change as the code, since a finding that the change introduces would otherwise have no way through. CTL-1 escalates it, showing each line added or changed.

No rule of this part accepts an exception.
