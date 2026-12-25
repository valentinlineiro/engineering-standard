---
status: accepted
date: 2026-12-25
---
# State data rules over stores, bound by store adapters

## Context and Problem Statement

Nothing asked whether a new version can read what a product keeps, whether it can be recovered, or what may be done with data about a person.

## Considered Options

- Rules about schema migrations: they presume a store that declares a schema, so they miss documents, files and event logs.
- Rules for each kind of database: the constitution would depend on technologies.
- Rules that speak of stores and stored forms, with each kind of store bound by a store adapter.

## Decision Outcome

The third. Adapters gain a fourth axis. A store with no adapter is not-assessed.
