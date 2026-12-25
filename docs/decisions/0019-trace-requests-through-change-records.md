---
status: accepted
date: 2026-12-25
---
# Trace requests through the change records

## Context and Problem Statement

A change record ties a request to its evidence when the change is merged. A later change could delete that test and nothing would say so.

## Considered Options

- Treat the records as the requirements and keep their evidence.
- A living specification file: repeats the tests and must be maintained.
- Links held by the tracker: binds to a tool and needs a new adapter.

## Decision Outcome

The records. Evidence is moved or retired only when a later record says so, and the judge checks it against that change's source. No single text describes the whole product.
