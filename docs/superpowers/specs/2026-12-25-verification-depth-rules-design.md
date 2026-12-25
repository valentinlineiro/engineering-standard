# Verification depth rules: design

## Intent
What an outsider can do to the system is written down and answered, entries survive input nobody thought of, and nothing sits in the repository or in the secret store that nobody can check or that has grown old.

## Approaches
- **A. Deterministic rules tied to the code, a judge for quality (chosen).** The gate takes longer on a change that reaches an entry.
- **B. Only binaries and secret age.** Nothing dynamic; design stays unverified.
- **C. A security review by the judge.** Rests on an uncalibrated rubric and leaves nothing to run again.

## Design
An **entry** is an element of `infrastructure/in/` other than a mapper.

`threats`, a file at the root, holds one line per threat: entry, what can go wrong, and its answer (a test by file and title, or a rule id), or `none, because` for an entry with none. Not a control path: adding a threat changes no intent. A threat left unanswered is an `exceptions` line, which is one.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| SEC-12 | A | pr | an entry with no line in `threats`; a line naming an entry or an answer that does not exist, or a test that did not pass | 0 |
| SEC-13 | C | pr | threat rubric: do the lines cover what can go wrong with the entries and data the change touches; does each answer prove it; is every value the change adds to tests and fixtures made up, none from production or a real person | any 0 blocks |
| SEC-14 | A | hook | a tracked file that is not text, other than an image, a font, sound or video | 0 |
| SEC-15 | A | ship | a stored secret that automation or production can read, older than 90 days, or whose age cannot be read, stops and escalates; also at nightly | 0 |
| TST-9 | A | pr | an entry with no fuzz test; the fuzz test of an entry the change reaches failing in 60 s | 0 |
| TST-10 | A | nightly | a fuzz test failing in 10 minutes | 0 |

- A **fuzz test** lives in `src/test/fuzz/`, mirrors its entry and feeds it generated input. It **fails** on a crash, an outcome that is not a success or a declared error, or an input not answered within 1 s. The failing input is kept and run first ever after.
- TST-2 and the layout in `rules.md` add `fuzz/`.
- A secret issued for one run and expiring within a day is not stored.
- SEC-14 accepts an exception (a test fixture that must be binary), with its reason.
- ADR 0023, `pending-rules`, coverage pages, JDG calibration as any rubric.

## Non-goals
Web application scanners and other dynamic tools against a deployed product (an adapter's `asvs` evidence), penetration tests, secrets of the people who own the project, dependencies' binaries.

## Sources
OSPS Baseline 2026.08.28: SA-03.02, QA-05.01 and .02, BR-07.02; NISTIR 8397 (abstract only); Threat Modeling Manifesto; OWASP Secrets Management; ClusterFuzzLite in CI, whose example times are longer. No source read gives a secret's lifetime, a test data rule or the times here: they are this constitution's own.

## After review
Where this differs from the design above, this holds.
- "Entry" is now **inlet**: an entry is already something in a register. Timers are not inlets.
- The inlets a change reaches share 60 s, at least 1 s each, so that COST-8 can be met.
- A fuzz test that stops early or does not call its inlet fails; the error mapper's generic answer is not a declared error; failing inputs are kept as text in the test.
- An answer is a test or rule that passed in this run; a line without one fails.
- A secret's age counts from when its issuer made it. OWASP advises against a calendar schedule; the 90 days departs from it.
- A SEC-14 exception names path and content digest.
