# Security rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Security
| id | class | phase | measure | limit |
|---|---|---|---|---|
| SEC-1 | A | hook | a secret in the tree or in the history | 0 |
| SEC-2 | A | pr | a dependency, direct or transitive, with a published vulnerability or published as malicious | 0 |
| SEC-3 | A | pr | a static security analysis finding | 0 |
| SEC-4 | A | pr | an automation job whose permissions are not declared, or that declares a write permission or a secret without its reason; untrusted metadata, such as a branch name or a title, used unsanitised in a job; a change not yet accepted running where it can read a secret, the forge settings being part of the evidence | 0 |
| SEC-5 | A | ship | deploying an artifact whose build provenance is missing, or does not verify as signed by the expected hosted build platform, for this repository, from a commit on main or an [LTS branch](release.md), for the deployed digest | 0 |
| SEC-6 | A | rc | no ASVS level of at least 1 declared under `Quality Requirements` in `docs/product.md`, or a requirement of that level or below with neither evidence in `asvs` nor an exception | 0 |
| SEC-7 | A | nightly | a dependency of main, direct or transitive, with a published vulnerability or published as malicious | 0 |

A rule whose tool cannot run is not-assessed. The adapter states the vulnerability source and how fresh it must be. The checks skip the files under the root `fixtures/` and `gates/fixtures/`, which hold deliberate violations.

## Vulnerability response
The **vulnerability register** is read from a source the builder cannot write; a step outside the run, or the human, enters and closes its entries. An entry is a report received from outside, a vulnerability or malicious package in what users run, or whatever else the human declares one. The step outside the run scans what users run, as SEC-7 scans main, and enters what it finds; such a finding is a source only as its entry. It is an entry whether or not it was entered: one missing is a register that cannot be read. Entries of one cause, up to when they are answered, are one, joined by that step or the human and dated by the first. It is dated when the project could first know: the report received, or the advisory published.

An entry is **exploited** when the source the adapter names lists it as actively exploited, or a report or the human says so. It is **answered** when a change whose [source](work.md) is the entry has merged and what users run holds it, deployed or released, or the human has closed it with a reason: not affected, a false positive, cannot be exploited, or accepted for at most 180 days, after which it is open again, dated when the acceptance ends. A SEC-2 line in `exceptions` answers the entry of that advisory, for the package and versions it names, for as long as it lasts; it never answers an exploited entry, which only the register closes.

Its **deadline** is 14 days from its date, or, once exploited, 3 days from when it became so if that is earlier.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| SEC-8 | A | pr | no `SECURITY.md` at the root naming a contact, a private way to report and a time to first answer | 0 |
| SEC-9 | A | ship | a deployment or release while an entry past its deadline is not answered, or the register cannot be read, stops the run and escalates to the human; the builder cannot approve it. Not applied to one that delivers the fix of such an entry, when every other entry past its deadline has an open change | 0 |
| SEC-10 | A | pr | an entry that is exploited, not answered and not acknowledged by the human in the register stops the run and escalates | 0 |
| SEC-11 | A | nightly | a delivered fix of a vulnerability of the product itself with no advisory, where users of the product can read it, naming the affected versions, the fixed version and what a user does | 0 |

SEC-9 also runs at release and nightly, SEC-10 at nightly. SEC-9 passes before the first delivery to users; `Deploys: nothing` leaves releases under it. The step that enters an exploited entry tells the human at once, and SEC-10 then stops the run: what they may have to report to an authority, and whether to, is theirs.

## Threats, binaries and secrets
An **inlet** is an element of `infrastructure/in/` through which data comes in from outside: not a mapper, and not a timer. The file `threats` at the root holds one line per threat: the inlet, what can go wrong and its answer, a test by file and title or a rule id, other than a LOOP or JDG rule or SEC-13, that passed in this run; or `none, because` and a reason, for an inlet with none. It is not a control path, because adding a threat changes no intent; leaving one unanswered is an exception.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| SEC-12 | A | pr | an inlet with no line in `threats`; a line with no answer, or naming an inlet or an answer that does not exist or did not pass | 0 |
| SEC-13 | C | pr | threat rubric, three anchored questions scored 0/1/2 with cited evidence: do the lines cover what can go wrong with the inlets and data the change touches, with none removed or edited that still can; does each answer prove it; is every value the change adds to tests and fixtures made up, none taken from production or a real person | any 0 blocks |
| SEC-14 | A | hook | a tracked file that is not text, other than an image, a font, sound or video, told by content and not by name | 0 |
| SEC-15 | A | ship | a stored secret that automation or production can read, older than 90 days, or whose age cannot be read, stops the run and escalates to the human | 0 |

SEC-15 also runs at nightly. A secret's age counts from when its issuer made the value, so storing it again changes nothing; where only the date of storing can be read, the age cannot be read. A secret issued for one run and expiring within a day is not a stored one. [TST-9, TST-10 and TST-12](tests.md) fuzz the inlets.

## Standards
| standard | rules |
|---|---|
| [OSPS Baseline](https://baseline.openssf.org/versions/2026-08-28) v2026.08.28: BR-07.01 | SEC-1 |
| OSPS Baseline: VM-05.03, without its written policy, since the limit is the policy | SEC-2, SEC-7 |
| OSPS Baseline: VM-06.02 | SEC-3 |
| OSPS Baseline: AC-04, BR-01.01, BR-01.03 | SEC-4 |
| [SLSA](https://slsa.dev/spec/v1.2/) 1.2, Build L2 | SEC-5 |
| [OWASP ASVS](https://github.com/OWASP/ASVS) 5.0.0 | SEC-6 |
| OSPS Baseline: VM-02.01, VM-03.01 and VM-01.01's time to answer | SEC-8 |
| [NIST SP 800-218](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-218.pdf) 1.1: RV.1.3, RV.2 | SEC-9 |
| [CISA BOD 26-04](https://www.cisa.gov/news-events/directives/bod-26-04-prioritizing-security-updates-based-risk): a deadline follows exploitation | SEC-9 |
| European Commission, [reporting under Regulation (EU) 2024/2847](https://digital-strategy.ec.europa.eu/en/policies/cra-reporting) | SEC-10 |
| OSPS Baseline: VM-04.01 | SEC-11 |
| OSPS Baseline: SA-03.02; [Threat Modeling Manifesto](https://www.threatmodelingmanifesto.org/) | SEC-12, SEC-13 |
| OSPS Baseline: QA-05.01 and QA-05.02 | SEC-14 |
| OSPS Baseline: BR-07.02; [OWASP Secrets Management](https://cheatsheetseries.owasp.org/cheatsheets/Secrets_Management_Cheat_Sheet.html), on rotating; it advises against a calendar schedule, which the 90 days departs from | SEC-15 |

The register, the 3 and 14 days, the change as the answer, the threat lines, the question on test data and the 90 days are this constitution's own.

## Exceptions
Recorded in `exceptions`, as [exceptions](exceptions.md) says. The subject identifies one occurrence, never a path alone: the fingerprint of a secret; advisory, package and version; analysis rule and fingerprint of the code.

- SEC-1: a false positive, or a secret already revoked, since history may not be rewritable. No expiry.
- SEC-2 and SEC-3: the reason starts with `false-positive` or `unexploitable`, with no expiry, or with `accepted`, for at most 180 days. A line for SEC-2 also covers SEC-7.
- SEC-6: one requirement, or one whole chapter, that does not apply. No expiry.
- SEC-12: one threat of one inlet, accepted for at most 180 days. The subject is the inlet and the threat.
- SEC-14: a file that must be binary, such as a test fixture. The subject is the path and the digest of its content. No expiry.
- SEC-4, SEC-5, SEC-8 to SEC-11 and SEC-15 accept none.

## ASVS coverage
The file `asvs` at the root holds one line per covered requirement: requirement id and evidence. The evidence is a test under `src/test/`, named by file and title, that runs and passes in `pr` or `rc`; for a requirement that asks for documentation, it is a heading of a document. It is not a control path, because adding coverage changes no intent. SEC-6 confirms that the evidence exists and passes, not that it proves the requirement.
