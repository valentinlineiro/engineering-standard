# Security rules: design

Status: approved by the owner; corrected after review. `constitution/security.md` is authoritative for the wording of each rule and its references.

## Intent

The security axis has no rule, so the system stops nothing on it. Add few rules that a check can decide, each pointing at a published standard instead of copying it. Roadmap item 4, goal G-1, work item #6.

## Approaches

- Copy ASVS into the constitution: complete, but some 345 requirements, most with no mechanical check, would stop every run as not-assessed.
- Adopt OSPS Baseline whole: checkable, but written for open-source projects (it requires a free licence) and says little about application behaviour.
- **Chosen:** a few own rules referencing both, with ASVS reached through the product's own tests.

## Rules

A new part, `constitution/security.md`, listed under Parts.

| id | phase | what it stops |
|---|---|---|
| SEC-1 | hook | secrets in tree or history |
| SEC-2 | pr | vulnerable or malicious dependencies |
| SEC-3 | pr | static security findings |
| SEC-4 | pr | automation that exposes secrets or permissions |
| SEC-5 | ship | artifacts without verified provenance |
| SEC-6 | rc | ASVS requirements with no evidence |
| SEC-7 | nightly | SEC-2 on main, so an advisory on an idle branch is seen |

The constitution names no scanner: the adapter or `gates/forge/` binds each rule to a tool. A rule whose tool cannot run is not-assessed.

The seven enter `pending-rules` in the same change, dated 2027-06-22. SEC-2 and SEC-3 are the cheapest to check and SEC-6 the most valuable.

## Exceptions

SUP-1 stays: no suppression in code. What a tool cannot clear is recorded in a root file `exceptions`, a control path, so only the owner accepts it. A false positive or an unexploitable finding does not expire; an accepted real one does, within 180 days.

## SEC-6 mapping

A root file `asvs` maps each requirement to a test or, when the requirement asks for documentation, to a heading. It is not a control path: adding coverage changes no intent.

## Risks

- SEC-6 proves that a test is named, not that it tests the requirement. A judge question could cover that once JDG-1 to JDG-3 are calibrated.
- No workflow runs rc or ship (#16), so SEC-5 and SEC-6 stop nothing until one does.
- ASVS is written for web applications. A command-line tool like `gates/` excludes whole chapters.

## Not here

Risks of the agent itself (OWASP Top 10 for Agentic Applications 2026) belong to the agent loop (#18). Checks for the six rules belong to the adapter and the gates.
