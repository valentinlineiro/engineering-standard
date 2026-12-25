---
status: accepted
date: 2026-12-25
---
# Pin a release and never redefine a rule id

## Context and Problem Statement

Nothing said which version of the standard judges a product, what a newer one adds, or by when the product has to comply.

## Considered Options

- A product pins a release, and a stricter rule takes a new id.
- New rules ship in a preview that reports without blocking: that is a warning.
- Each rule keeps its older behaviours, selected by the product's version: the gate carries every behaviour of every version.

## Decision Outcome

The first. [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) numbers the releases; before 1.0.0 the minor marks a breaking change. A product has 180 days to take a release that breaks, which none of the sources read imposes, so that no product stays frozen.
