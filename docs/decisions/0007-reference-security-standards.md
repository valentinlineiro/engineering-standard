---
status: accepted
date: 2026-12-24
---
# Reference security standards from a few rules

## Context and Problem Statement

The constitution had no security rule, so the system stopped nothing on that axis. Published standards cover it, but most of their requirements have no mechanical check.

## Considered Options

- Copy ASVS into the constitution: complete, but some 345 requirements would stop every run as not-assessed.
- Adopt OSPS Baseline whole: checkable, but written for open-source projects, which need a free licence, and it says little about application behaviour.
- A few own rules that reference them, with ASVS reached through the product's own tests.

## Decision Outcome

The third, with ASVS level 1 as the floor. What a tool cannot clear is excepted in a control file, never suppressed in code, so only the owner accepts it.
