# Exception rules

Part of the [engineering constitution](rules.md); its conventions apply here.

An **exception** is the human's decision to accept one finding. A finding that cannot be fixed is never suppressed in code (SUP-1, TST-8). It is a line of the file `exceptions` at the root, of four fields separated by tabs: rule, subject, date (`YYYY-MM-DD`) or `-`, reason. The part of each rule says what may be excepted, how the subject is written and what it asks of the reason or of the change that adds the line. Only a rule that says what may be excepted accepts one. A subject whose part states no date has `-`. What a part asks and a program cannot decide, the human judges when approving.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| EXC-1 | A | hook | a line not of four fields, naming a rule that accepts none, whose subject is not written as its part states, with no reason, whose reason or adding change does not meet what its part asks, with a date more than 180 days ahead or later than its part allows, or with `-` where its part states a date | 0 |
| EXC-2 | A | hook | a line whose date has passed | 0 |
| EXC-3 | A | hook | a line that excepts no finding of the rules it covers, in a run that ran them over its subject | 0 |
| EXC-4 | A | nightly | a line whose date is within 14 days | 0 |

An expired line excepts nothing. There is one delay: for a change that answers an [incident](operation.md) or a [vulnerability entry](security.md), and for the runs that deliver it, a line that had not expired when the entry was dated counts until 14 days after its date, and EXC-2 does not stop them.

EXC-2 and EXC-3 are judged in every phase that runs the line's rule, and not where the rule could not run. A line is unused only when every rule it covers ran and none found it. A rule that judges one change, or compares it with an earlier version, finds nothing once the change has merged: its line excepts, and EXC-3 judges it, only in the change that adds or edits it. EXC-3 does not stop a change that answers an incident or a vulnerability entry.

EXC-4 runs on main and on every supported [LTS branch](release.md). It stops the nightly run and escalates, and blocks no change: the human renews the line, removes it or lets it end. A later date is a new line to approve.

`exceptions` is a control path the builder may propose a change to, in the same change as the code, since a finding that the change introduces would otherwise have no way through. CTL-1 escalates it, showing each line added or changed.

No rule of this part accepts an exception.
