---
status: accepted
date: 2026-12-25
---
# Declare access and stop on what is undeclared

## Context and Problem Statement

Nothing said who holds which access, and an access given by mistake went unnoticed.

## Considered Options

- A control file declares every sensitive access, and more than that, observed, blocks.
- Protections and second factor only, with no inventory.
- Two people approve every change.

## Decision Outcome

Declared and watched. Two people per change would put a person in every change and needs a second one: the judge reviews changes and an owner approves intent.
