---
status: proposed
date: 2026-12-24
---
# Write the gates in Rust

## Context and Problem Statement

The checks need a language that is compiled, takes dependencies and is cheap to run.

## Considered Options

- Go: fast builds, but `nil` and repeated error branches collide with NUL-1 and FUN-1.
- Rust: absence and errors are types, so those rules fit.

## Decision Outcome

Rust. Its dependencies are `pulldown-cmark`, because finding headings and links needs a CommonMark parser, and `spdx`, because DOC-1 needs the SPDX license list. `gates/src/main/lib.rs` only declares modules, so it counts as a declaration file for LAY-1. The test names TST-3 requires make the compiler warn; how to settle that without breaking SUP-1 belongs to the Rust adapter.
