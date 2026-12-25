---
status: accepted
date: 2026-12-25
---
# Record each gate run as a signed attestation

## Context and Problem Statement

Rules read results of earlier runs that nothing defined, stored or protected from the builder.

## Considered Options

- A signed record per run: needs a signing identity outside the builder's reach.
- Unsigned records where the builder cannot write: trust rests on one forge's permissions.
- No records, each phase repeating the rules: the judge and load runs are not repeatable, and repeating allows retrying until green.

## Decision Outcome

The first, as a [SLSA Verification Summary Attestation 1.2](https://slsa.dev/spec/v1.2/verification_summary). Retention, which none of the sources read sets: a final version's records as long as its artifact can be fetched, others 180 days.
