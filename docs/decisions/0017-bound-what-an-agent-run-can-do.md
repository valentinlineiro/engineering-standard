---
status: accepted
date: 2026-12-25
---
# Bound what an agent run can read, reach and do

## Context and Problem Statement

The builder and the judge are agents. An instruction hidden in what an agent reads cannot be reliably detected.

## Considered Options

- Require injection detection: not deterministic.
- Adopt an OWASP AISVS level with an evidence file: its appendix for coding agents requires a person to review all generated code.
- Rules on what an agent environment allows, read by one adapter per harness.

## Decision Outcome

The third, with a sixth adapter axis. The rules follow Meta's Agents Rule of Two: a run with untrusted text, a sensitive reach and an outward action waits for the human at every outward action.
