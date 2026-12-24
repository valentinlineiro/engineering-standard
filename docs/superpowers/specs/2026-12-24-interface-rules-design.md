# Interface rules: design

Status: draft, awaiting the owner. Once merged, `constitution/interfaces.md` is authoritative for the wording of each rule.

## Intent

Nothing in the constitution says what a product accepts and publishes, so a change can break whoever consumes it and no rule stops it. Roadmap item 4, goal G-1, work item #6.

## Approaches

- Name the formats in the rules (OpenAPI, RFC headers): the constitution would depend on technologies.
- One rule set per kind of surface: the same requirement written many times.
- **Chosen:** neutral rules in the constitution, formats and tools in one adapter per surface kind.

## Words

A **surface** is anything that enters through `infrastructure/in/` or that the product publishes for another system: requests, commands, messages, files, configuration, a library's public API. Not "contract", which the constitution already uses for a code abstraction. A **consumer** is whoever depends on a surface. Screens used by people are not covered.

## Rules

A new part, `constitution/interfaces.md`.

| id | class | phase | what it stops |
|---|---|---|---|
| API-1 | A | hook | a surface with no machine-readable description under `interfaces/` |
| API-2 | A | pr | something the tests send or receive that does not match the description, or a described operation with no test |
| API-3 | A | pr | an incompatible change with no new major version; where consumers deploy independently, also without keeping the previous major |
| API-4 | A | release | removing something not marked deprecated for 180 days |
| API-5 | A | pr | failing on a field we do not know in data received from another system |
| API-6 | A | pr | an input with no test that an invalid value is rejected with no effect |
| API-7 | A | ship | removing from production something used in the last 30 days, or whose use cannot be known: stops and escalates |

All enter `pending-rules` dated 2027-06-22. Only API-4 accepts an exception: a removal that closes a vulnerability.

## What the constitution fixes

- **Description:** a published standard of the surface kind, referenced with its version, that a check can validate against and compare between versions. A surface kind with no published standard uses a description generated from the built artifact; regenerating it must give no diff, and its generator is a control path.
- **Incompatible:** removing or renaming something; changing a type, a meaning or a default; requiring a new input; accepting less than before; returning something consumers were told they would not get. A change of meaning with the same shape is not detected.
- **Version:** Semantic Versioning 2.0.0, declared in the description. Major 0 is exempt from API-3, API-4 and API-7. A released major never returns to 0.
- **Baseline:** the description of the last final release. Before the first one, API-3 and API-4 pass; before the first production deployment, API-7 passes.
- **Third parties:** what another system owns is described as the part we use.
- **Periods:** 180 days (AIP-185 recommends it for beta; we apply it to every surface) and 30 days of use (our choice).

## What an adapter fixes

`adapters/` gains a second axis: surface kinds beside languages. A surface adapter states the description format and its version, the validator, the comparison tool, how deprecation is signalled and how use is measured. `adapters/` joins `control-paths`.

| kind | binding to be written |
|---|---|
| HTTP | OpenAPI; RFC 9457 errors with `code` and `message` as extensions, as ERR-2 requires; RFC 9745 and RFC 8594 headers |
| messages | AsyncAPI |
| files, configuration | JSON Schema, or the schema of the format |
| library, command line | the tool or dump that generates the description |

A surface with no adapter is `not-assessed`, which stops the run. Scheduled jobs receive no data and need no description.

ERR-2 does not change.

## Elsewhere

- `rules.md`: Parts and Conventions (the second adapter axis).
- #6 gains a topic with no rules yet: accessibility.

## Review

An adversarial review changed the rules above: API-1 and API-4 moved to `pr`; major 0 is no longer exempt from API-7; API-7 compares with production, counts 35 days and allows the OPS-3 revert; changes of meaning are caught by the tests of the last release. The wording in `constitution/interfaces.md` wins.

## Risks

- A new surface can declare version 0 and break it without asking, until something uses it in production.
- No workflow runs `release` or `ship` (#16), so API-4 and API-7 stop nothing until one does.
- No surface adapter exists. This repository is a command line and its file formats are read by adopters, so it is not exempt.
- The layout covers services only, so libraries are reached only once they have a profile.
