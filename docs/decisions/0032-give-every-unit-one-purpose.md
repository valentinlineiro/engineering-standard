---
status: accepted
date: 2026-12-25
---
# Give every unit one purpose

## Context and Problem Statement

A unit named `utils` or `helpers` has no reason to refuse a new member, so it only grows. Only use cases were kept from such names.

## Considered Options

- A closed list of names.
- The list, and no domain unit of loose functions.
- The list, and a judge on purpose.

## Decision Outcome

List and judge. The name is the symptom; whether a unit has one purpose only a judge can tell. `utility`, `tools`, `support`, `manager` and `base` can be words of a product's domain, so the judge decides them.
