# Interface rules

Part of the [engineering constitution](rules.md); its conventions apply here.

In this part, a **surface** is anything that enters through `infrastructure/in/` or that the product publishes for another system: requests, commands, messages, files, configuration, the public API of a library. A **consumer** is whoever depends on a surface. An entry that receives no data, such as a timer, is not a surface. A page rendered for people is not a surface; the requests it sends are.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| API-1 | A | pr | a surface, or an operation, input or output of one, that its description under `interfaces/` does not name; data another system owns that the product reads and no description names; a description that is invalid against its standard, leaves a value without a type, or differs from its regeneration | 0 |
| API-2 | A | pr | a value a surface accepts or returns in a test that does not match its description; a described operation with no test of a successful result | 0 |
| API-3 | A | pr | an incompatible change within a major version, including a test of a surface from the last final release that fails against the change; a new major that stops serving the previous one, unless the surface adapter states that the kind always ships with its consumers; a description that is removed or returns to major 0 | 0 |
| API-4 | A | pr | removing something whose deprecation mark was not in the description of a final release published at least 180 days earlier | 0 |
| API-5 | A | pr | a reader of data another system owns with no test showing that a field the description does not name is ignored | 0 |
| API-6 | A | pr | a described input that restricts its values with no test, for each restricted field, showing that a value outside them returns an error and leaves stored state unchanged | 0 |
| API-7 | A | ship | removing from production something used in the last 35 days, or whose use has not been measured for that long, stops the run and escalates to the human; the builder cannot approve it. Reverting a deployment as OPS-3 requires is not a removal | 0 |

## Descriptions

A description follows a published standard for its kind of surface, with its version, that a check can validate against and compare between versions. Where the kind has no published standard, the description is generated from the built artifact, and the generator is a control path. What another system owns is described as far as the product uses it; only API-1 and API-5 apply to it. `interfaces/` is not a control path: describing what exists changes no intent. The surface adapter fixes the format and the tools; a surface with no adapter is not-assessed.

## Compatibility

**Incompatible** is: removing or renaming something; changing a type or a default; requiring a new input; accepting less than before; no longer guaranteeing an output; returning a value consumers were told they would not get. A change of meaning that keeps the same shape is detected only where a test of the last final release observes it.

Each description declares a Semantic Versioning version; where consumers select the artifact by its version (a library, a command line), it is the artifact's version. A surface keeps its identity by what consumers address, not by the file that describes it. Versions are compared within one major: ceasing to serve a whole major is governed by API-4 and API-7, not API-3, and API-4 does not count what a served major still offers. Major 0 is exempt from API-3 and API-4, not from API-7.

API-3 and API-4 compare with the description of the highest final release below the version under change, and pass for a surface that release does not describe. API-7 compares with the version running in production, and passes before the first production deployment. Only API-4 accepts an exception, for a removal that closes a vulnerability: the subject is the surface and what is removed, the reason names the advisory or finding, and the expiry date is at most 180 days ahead.

## Standards

| standard | rules |
|---|---|
| [Semantic Versioning](https://semver.org/spec/v2.0.0.html) 2.0.0 | API-3 |
| [AIP-180](https://google.aip.dev/180), changelog of 2025-10-21 | API-3 |

Only the major of Semantic Versioning is checked. From AIP-180 only the cases listed under Compatibility are taken; the rest depend on its protocols and are left to the surface adapter. [AIP-185](https://google.aip.dev/185) (2024-10-22) recommends 180 days for beta features and asks only for a reasonable period for stable ones; this constitution applies 180 to every surface. The 35 days of use are its own choice, longer than a month so a monthly consumer is seen. Formats are referenced by the surface adapters.
