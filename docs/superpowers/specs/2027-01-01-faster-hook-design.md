# A faster gate and steady times

Request: #92.

## Problem

`hook` takes 6 to 7 s of 10 on the runner, and a slow runner gave 10.021 s and
blocked a change that had nothing wrong. A step of the system clock adds its own
length to whatever is being timed.

## Approaches

- Raise the limit: hides the cost. Rejected.
- Run the groups of rules side by side: the time of each group would stop adding
  up to the time of `hook`. Rejected.
- Read the files of the product on every core, and keep what each query computes
  again. Chosen: it changes neither what is judged nor what is reported.

## Design

- `Products::described` parses the units in one thread a core, in parts, and
  keeps their order. The first unread source in that order is the one reported.
- The outermost token trees of a fragment are found once, not once a query.
- `SystemClock` reads the time of day once and counts on from it with a
  monotonic clock. The port and the rules do not change.

## Measured

Locally, 4 cores: the `LAY-1` group from 2.4 s to 1.1 s, `hook` from 5.5 s to
4.2 s.

## Cost to apply

None: no new file, field or step for who adopts the standard.
