# Observability and operation rules: design

Status: approved by the owner. `constitution/operation.md` is authoritative for the wording of each rule.

## Intent

Nothing in the constitution says what a running product must emit or how it is operated, so nothing deployed can be verified. Roadmap item 4, goal G-1, work item #6.

## Approaches

- Leave it to each product: no rule to check, and the system stops nothing.
- Require the full SRE practice and every OpenTelemetry signal: much of it gives no limit that can block.
- **Chosen:** nine rules a check can decide, referencing OpenTelemetry and the Google SRE Workbook. DORA metrics give no blocking limit; no published version of OpenSLO was found and OpenFeature is before 1.0, so neither is referenced.

## Rules

A new part, `constitution/operation.md`.

| id | phase | what it stops | reference |
|---|---|---|---|
| OBS-1 | pr | an entry to the system with no trace, or an error recorded without its domain `code` | OpenTelemetry |
| OBS-2 | pr | telemetry that is undeclared or breaks the semantic conventions | semantic conventions 1.46.0 |
| OBS-3 | rc | authentication attempts or failed authorisations not logged, at any ASVS level | ASVS 5.0.0, 16.3.1 and 16.3.2 |
| OBS-4 | hook | a log that is not a structured record with a declared event name, data built into its text, or a write to console or file outside the telemetry adapter | OpenTelemetry logs data model |
| OBS-5 | pr | a sensitive attribute emitted unmasked | ASVS 5.0.0, 16.2.5 |
| OPS-1 | pr | a critical journey with no service level objective | SRE Workbook |
| OPS-2 | ship | deploying with no multiwindow, multi-burn-rate alert for each objective | SRE Workbook, alerting on SLOs |
| OPS-3 | ship | a deployment that fires the fast-burn alert and is not reverted without a human | SRE Workbook |
| OPS-4 | pr | a change while an error budget is spent | SRE Workbook, error budget policy |

Review added OPS-5, OPS-4 at `ship`; OPS does not apply to a repository that deploys nothing; `slo/` is a control path.

All enter `pending-rules` dated 2027-06-22. The SRE Workbook is CC BY-NC-ND 4.0, so it is linked and never copied. No exception is accepted for these rules.

Domain and application reach telemetry only through application contracts, as ARC-1 already requires; the SDK lives in `infrastructure/out/telemetry/`.

## Where intent lives

Each objective is a line under `Quality Requirements` in `docs/product.md`: journey id, indicator, target and window. That file is a control path, so only the owner sets a target.

The declared events and attributes are a registry in the repository, not a control path: adding telemetry changes no intent.

## OPS-4

A gate cannot tell a fix from a feature, and whoever writes the change would label it. So with a budget spent, or one that cannot be read, OPS-4 does not block: it escalates, and the owner merges fixes and security changes only.

## Sensitive data

A root file `sensitive`, a control path, lists the attribute names or patterns that are sensitive. Kept in the registry, the builder could drop a mark and pass OBS-5.

## Risks

- OBS-5 masks only what someone listed.
- No workflow runs rc or ship (#16), so OBS-3, OPS-2 and OPS-3 stop nothing until one does.
- OPS-4 needs production data, which no gate reads yet.
- The layout covers services only, so a repository with nothing deployed, like this one, cannot meet the OPS rules once they are checked.
