# Security rules Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The constitution states six security rules and their exceptions, and the gate reports them as pending.

**Architecture:** Text and control files only. The gate already reads every `constitution/*.md`, so no code changes.

**Tech Stack:** Markdown; `gate run` from `gates/`.

**Spec:** [security rules design](../specs/2026-12-24-security-rules-design.md)

## Global Constraints

- Branch `topics-first`; one change with the roadmap reorder already committed there.
- The constitution names no tool or forge.
- Every document at most 2000 words; `constitution/rules.md` has 1496.
- Pending date for the new rules: `2027-06-22`.

## Review Focus

- A reader taking `exceptions` to cover rules that accept none (SEC-4, SEC-5, SUP-1).
- A SEC row the gate does not parse, so the rule is silently absent: the pending count must be exactly 59.
- A measure that needs one named product to be assessed (tool binding).
- An exception kind without a stated expiry.
- `asvs` wrongly listed as a control path.

---

### Task 1: The rules, their exceptions and their record

**Files:**
- Create: `constitution/security.md`, `docs/decisions/0007-reference-security-standards.md`
- Modify: `constitution/rules.md`, `pending-rules`, `control-paths`, `docs/product.md`, `docs/superpowers/specs/2026-12-24-security-rules-design.md`

- [ ] **Step 1: Baseline.** Run in `gates/`: `cargo run -q -- run --phase pr --base main | tail -1`. Expected: `7 pass, 0 fail, 1 escalate, 53 pending, 0 not-assessed`.

- [ ] **Step 2: Write `constitution/security.md`.** Title `# Security rules`, then the same "Part of the engineering constitution" line as the other parts. One table with header `| id | class | phase | measure | limit |`, rows SEC-1 to SEC-6 with class, phase, measure and limit from the spec's table. A second table `| rule | standard |` mapping each id to the spec's reference column. Under `## Exceptions`, one bullet per row of the spec's exception table; SEC-4 and SEC-5 accept none. Under `## ASVS coverage`: the file `asvs` at the root, one line per covered requirement, requirement id and test path.

The second table must not put a rule id in its first column (the gate rejects a rule row outside a rule table): use `| standard | rules |`.

- [ ] **Step 3: Edit `constitution/rules.md`.** Under Parts add `- [security.md](security.md): secrets, dependencies, analysis, automation, provenance and ASVS.` In Conventions add:

```
- A finding that cannot be fixed is never suppressed in code. It is recorded in the file `exceptions` at the root, a control path, one per line: rule, subject, expiry date or `-`, reason. Only a rule that says what may be excepted accepts one. An expired or unused line fails.
```

In Layout / Control paths add `exceptions` next to `pending-rules`.

- [ ] **Step 4: Edit the control files.** Append `SEC-1 2027-06-22` to `SEC-6 2027-06-22` to `pending-rules`; add `exceptions` to `control-paths`; under `## Quality Requirements` in `docs/product.md` add `- Security: OWASP ASVS 5.0.0, level 1.`

- [ ] **Step 5: Decision record 0007**, MADR headings as in 0006, `status: accepted`, title "Reference security standards from a few rules", options and outcome from the spec's Approaches.

- [ ] **Step 6: Mark the spec approved.** Replace its Status line with "approved by the owner", and drop both "(proposed)" markers.

- [ ] **Step 7: Verify.** Run in `gates/`, after committing: `cargo run -q -- run --phase pr --base main`. Expected: `59 pending, 0 fail, 0 not-assessed`, exit 0, `pending SEC-1 A hook` present, and CTL-1 escalating the control files.

- [ ] **Step 8: Commit.** `constitution: add the security rules`, with the session's attribution lines.
