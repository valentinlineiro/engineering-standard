# Data rules: design

Status: approved. Once merged, `constitution/data.md` is authoritative for the wording of each rule.

## Intent

The constitution asks nothing of what a product keeps: whether a new version can read it, whether it can be recovered, or what may be done with data about a person. OPS-3 reverts deployments, which works only while the previous version can read the data. Roadmap item 4, goal G-1, work item #6.

## Approaches

- Rules about schema migrations: they presume a store that declares a schema, so they miss documents, files and event logs.
- Separate parts for evolution, recovery and personal data: all three ask for the same description of what is stored.
- **Chosen:** one part that speaks of stores and stored forms, and leaves each engine to its adapter.

## Words

- A **store** is anywhere the product keeps data to read it in another run: a database of any model, files, objects, an event log, a queue, the storage of a browser.
- The **stored form** is the names, types and meaning of what is kept, whether the engine declares them or only the code does.
- A store is **derived** when it can be rebuilt entirely from other stores, as a cache or an index.
- A **person's data** is every personal datum that can be linked to them.
- **Production** is every environment with production's protection, including the one where a copy is restored.
- The **last release** is the last final release, as `interfaces.md` uses it. Before the first one, DATA-2 and DATA-3 pass.

## Rules

A new part, `constitution/data.md`. All class A, limit 0.

| id | phase | measure |
|---|---|---|
| DATA-1 | pr | a stored form that no description under `data/` states, or a write that does not match its description |
| DATA-2 | pr | a change after which the last release stops working with data written or converted by the new version |
| DATA-3 | pr | no test, on the store's real engine, in which the new version reads data written by the last release |
| DATA-4 | pr | a store that is not derived and declares no tolerable loss and recovery time; one that tolerates any loss less than all and keeps no copy, or a copy the product's credentials can delete; a derived store with no test that rebuilds it |
| DATA-5 | nightly | the last copy does not restore without a human, loses more than the tolerable loss, or takes longer than the recovery time |
| DATA-6 | pr | a stored datum not classified as personal or not; a personal one with no purpose and retention, or missing from `sensitive` |
| DATA-7 | pr | no test that personal data cannot be read once its retention has passed, or once its person has been erased, except what another declared purpose requires keeping |
| DATA-8 | pr | no test that all of a person's data can be exported in a machine-readable form |
| DATA-9 | hook | a value for a personal datum in the tree that is not recognisably synthetic; production data copied outside production |

All enter `pending-rules` dated 2027-06-22.

## Settled with the owner

- The rules name no kind of engine. Relational, document or any other is infrastructure bound by a **store adapter**, a fourth adapter axis.
- DATA-6 to DATA-9 apply to every product that keeps personal data, whether or not a law obliges it.
- Erasure removes data from live stores. Copies expire with their own retention, and a restore applies the erasures again.
- Soft deletion is not required.
- DATA-10 escalates removing stored data, a form or a store, and reclassifying a described datum. Classifying a new one does not escalate.
- DATA-4, DATA-5, DATA-7 and DATA-8 apply only to the stores the operator runs or rents.
- Erasure and export are described operations for the person or someone authorised, and erasure is passed on to the systems that received the data.
- Logs and telemetry are not stores. A queue meets DATA-7 and DATA-8 by expiring its messages.
- DATA-2 alone accepts an exception, to close a vulnerability.
- Old data may be converted by versioned code the product runs, or read in its old form. Data that cannot be deleted, as in an append-only log, meets DATA-7 when the key that encrypts it is destroyed.

## Where intent lives

Purposes with their retention, and each store's tolerable loss and recovery time, go in `docs/product.md` under `Quality Requirements`: they are intent, and the file is a control path. The descriptions under `data/` name those purposes and are not a control path, because adding a field changes no intent.

## What an adapter fixes

A store adapter states how a store and its stored forms are found in the tree, the description format, how data is converted, how a copy is made, protected and restored, and which values count as synthetic. A language adapter states which APIs reach a store.

## Standards

| source | rules |
|---|---|
| [Parallel change](https://martinfowler.com/bliki/ParallelChange.html): expand, migrate, contract | DATA-2 |
| [Google SRE book, ch. 26](https://sre.google/sre-book/data-integrity/): recovery matters, not copies; replicas are not copies | DATA-4, DATA-5 |
| [GDPR](https://eur-lex.europa.eu/eli/reg/2016/679/oj) (EU) 2016/679, arts. 5, 17, 25 and 32 | DATA-6, DATA-7, DATA-5 |
| GDPR art. 20, widened from the data the person provided to all of it | DATA-8 |
| [OWASP ASVS](https://github.com/OWASP/ASVS) 5.0.0: 14.1.1 and 14.2.7, at every level | DATA-6, DATA-7 |

DATA-1, DATA-3 and DATA-9 have no normative source.

## Elsewhere

- `rules.md`: Parts, Conventions (the fourth adapter axis) and control paths if any are added; a decision record; the glossary.
- `pending-rules`: the ten ids.
- #6 keeps: performance, versioning of the standard, evidence, cost, accessibility; exceptions partial.

## Not covered

Integrity validation of data already stored (the SRE book's third layer), soft deletion, consent and the legal basis of processing, and where data may be located. Consent and location depend on the law that applies, not on the code.

## Review

An adversarial review changed the rules above: the version in production is the one that must keep reading; the released artifact writes the old data; a restore is checked for returning erased people; erasure means absent from the store, not hidden; the tests are generated from every personal datum; a copy is not a store; DATA-9 moved to `pr`; OBS-5 takes the personal data from `data/`. The wording in `constitution/data.md` wins.

## Risks

- Ten more rules with no check, on the same date.
- DATA-5 is nightly, and no workflow runs that phase yet (#16).
- DATA-9 recognises synthetic values by their shape, so real data shaped like them passes.
- A tolerable loss of all lets a store go without copies. It is declared in a control path, so the owner decides.
- A new datum classified as not personal escapes DATA-7 and DATA-8, and nothing escalates it.
- A description can omit a datum that a store without a declared form receives; DATA-1 catches it only on the writes a test makes.
