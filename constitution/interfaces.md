# Interface rules

Part of the [engineering constitution](rules.md); its conventions apply here.

A **surface** is anything that enters through `infrastructure/in/` or that the product publishes for another system: requests, commands, messages, files, configuration, the public API of a library. A **consumer** is whoever depends on a surface. Screens used by people are not surfaces.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| API-1 | A | hook | a surface with no machine-readable description under `interfaces/` | 0 |
| API-2 | A | pr | something a test sends to or receives from a surface that does not match its description; a described operation with no test | 0 |
| API-3 | A | pr | an incompatible change to a description with no new major version; where consumers deploy independently, also without keeping the previous major | 0 |
| API-4 | A | release | removing something that was not marked deprecated in its description 180 days before | 0 |
| API-5 | A | pr | data received from another system that fails only because it carries a field the description does not name | 0 |
| API-6 | A | pr | an input with no test showing that an invalid value is rejected with no effect | 0 |
| API-7 | A | ship | removing from production something used in the last 30 days, or whose use cannot be known, stops the run and escalates to the human; the builder cannot approve it | 0 |

## Descriptions

A description follows a published standard for its kind of surface, with its version, that a check can validate against and compare between versions. Where the kind has no published standard, the description is generated from the built artifact: regenerating it gives no diff, and the generator is a control path. What another system owns is described as far as the product uses it. The surface adapter fixes the format and the tools; a surface with no adapter is not-assessed.

## Compatibility

**Incompatible** is: removing or renaming something; changing a type, a meaning or a default; requiring a new input; accepting less than before; returning something consumers were told they would not get. A change of meaning that keeps the same shape is not detected.

Each description declares a Semantic Versioning version. Major 0 is exempt from API-3, API-4 and API-7; a released major of 1 or more never returns to 0. The comparison is with the description of the last final release. Before the first one, API-3 and API-4 pass; before the first production deployment, API-7 passes. No exception is accepted for these rules.

## Standards

| standard | rules |
|---|---|
| [Semantic Versioning](https://semver.org/spec/v2.0.0.html) 2.0.0 | API-3 |
| [AIP-180](https://google.aip.dev/180): what breaks a consumer | API-3 |

[AIP-185](https://google.aip.dev/185) recommends 180 days for beta features; this constitution applies them to every surface. The 30 days of use are its own choice. Formats are referenced by the surface adapters.
