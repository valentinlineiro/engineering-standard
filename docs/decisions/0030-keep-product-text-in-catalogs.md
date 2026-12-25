---
status: accepted
date: 2026-12-25
---
# Keep product text in catalogs from the start

## Context and Problem Statement

Nothing kept text and time from being corrupted, and a product written in one language had to change its code to add a second.

## Considered Options

- Text and time correct always, catalogs once a second language is declared.
- Text and time only.
- Catalogs and a pseudolocale from the start, with judged translations.

## Decision Outcome

Catalogs from the start. It costs a product in one language something, and adding a language then needs no change to code.
