---
status: accepted
date: 2026-12-25
---
# Apply the licences the owner declares

## Context and Problem Statement

README had to name a licence, and nothing asked for its text, for the licences entering through dependencies, for their notices in what is distributed, or for a contributor's permission.

## Considered Options

- The owner declares the licences and the gate applies them.
- The constitution fixes licence categories: a GPL product could not use GPL dependencies, and that choice is intent.
- A `LICENSE` and no unknown licence: a copyleft dependency enters unnoticed.

## Decision Outcome

The owner declares. Dependencies of any use are checked, and a contributor who is neither owner nor builder signs off. Code copied into the tree is not detected.
