---
status: accepted
date: 2026-12-25
---
# Bound each change and require a lesson

## Context and Problem Statement

Nothing limited how large or old a change grows or how many are open, a failure could be fixed without leaving anything behind, and no goal was ever read.

## Considered Options

- Fixed limits taken from published guidance, and a lesson in the change record.
- Flow metrics as ratchets: a change is blocked for the history of others.
- Only size and lessons: nothing limits piled work or unread goals.

## Decision Outcome

Fixed limits: 1000 lines, 7 days, one open change for each author, those waiting for the human aside. Goals must be read before a deployment; reaching them stays the human's judgement.
