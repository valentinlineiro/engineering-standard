---
status: accepted
date: 2026-12-25
---
# Answer every incident with a change

## Context and Problem Statement

A deployment could be reverted and nothing else happen: no rule said what an incident is or asked anything after one.

## Considered Options

- The incident returns as a change, with a failing test where production code changes, and a lesson or the reason for none.
- A separate postmortem record with its own actions: a second file type, another uncalibrated rubric, and actions that duplicate requests.
- Recovery metrics as goals: nothing blocks.

## Decision Outcome

The change. Deployments stop 7 days after an incident nobody has answered; a revert is never blocked, and the human can close a false alarm.
