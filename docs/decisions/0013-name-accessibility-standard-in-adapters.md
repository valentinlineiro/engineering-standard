---
status: accepted
date: 2026-12-25
---
# Name the accessibility standard in each user interface adapter

## Context and Problem Statement

Nothing asked that a person with a disability can use what a product offers. The reference standard, WCAG, is written for the web.

## Considered Options

- Name WCAG and keyboard use in the constitution: it binds the standard to one kind of interface.
- Leave accessibility to the web adapter: nothing then requires other adapters to cover it, and a product with another kind of interface would pass.
- Neutral rules in the constitution, with the standard and the checks in one adapter per kind of user interface.

## Decision Outcome

The third, with a fifth adapter axis. No person audits each release: what no tool can decide goes to the judge, so until the judge is calibrated that part stops the run.

The web adapter, when written, takes [WCAG 2.2](https://www.w3.org/TR/WCAG22/) level AA (ISO/IEC 40500:2025), test rules in the [ACT format](https://www.w3.org/WAI/standards-guidelines/act/) and keyboard-only completion. Adapters for mobile, desktop and command line are written when a product needs them, starting from [WCAG2ICT](https://www.w3.org/TR/wcag2ict-22/) (W3C Group Note of 2025-12-11, informative).
