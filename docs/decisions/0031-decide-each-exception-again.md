---
status: accepted
date: 2026-12-25
---
# Decide each exception again

## Context and Problem Statement

No rule checked the register of exceptions, and the builder could not propose a line, so the human wrote each one.

## Considered Options

- Check malformed, expired and unused lines.
- The same, with a warning before expiry and a limit on every date.
- The same, with a number of lines that may only fall.

## Decision Outcome

Warning and limit. The builder proposes a line and the human approves it. A ratchet on the count would block a new vulnerability that has no fix.
