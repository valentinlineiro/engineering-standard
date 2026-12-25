# Data rules

Part of the [engineering constitution](rules.md); its conventions apply here.

- A **store** is anywhere the product keeps data to read it in another run: a database of any model, files, objects, an event log, a queue, the storage of a browser. A copy is not a store, and neither are logs and telemetry, where OBS-5 masks personal data. A store adapter binds each kind.
- The **stored form** is the names, types and meaning of what is kept, whether the engine declares them or only the code does. A description of it lives under `data/`.
- A product **holds** a store when its operator runs or rents it. DATA-4, DATA-5, DATA-7 and DATA-8 apply only to the stores it holds; what stays on a person's own device is not one.
- A store is **derived** when it can be rebuilt entirely from other stores, as a cache or an index.
- A **person's data** is every personal datum that can be linked to them.
- **Production** is every environment with the protections of the one that serves users, as the store adapter lists them, including the one where a copy is restored.
- The **previous version** is the one in production or, for a product that deploys nothing, the last final release. Where there is none, DATA-2 and DATA-3 pass.

The purposes of personal data, each with its retention and the data it keeps, and each store's tolerable loss, recovery time and copy retention go under `Quality Requirements` in `docs/product.md`, because they are intent. A retention is a finite duration from a named event; a loss or a time is a duration, or `all` for a loss. The descriptions under `data/` name them and are not a control path, because adding a datum changes no intent.

## Evolution
| id | class | phase | measure | limit |
|---|---|---|---|---|
| DATA-1 | A | pr | a stored form that no description under `data/` states, or that leaves a value without a type; a described datum that no test writes; a write that does not match its description | 0 |
| DATA-2 | A | pr | a change after which the previous version cannot read, or loses, what the new version wrote or converted | 0 |
| DATA-3 | A | pr | no test, on the store's real engine, in which the new version reads, with every value preserved, data written by the artifact of each release whose form `data/` still describes; a conversion with no test that, interrupted, it resumes to the same result | 0 |
| DATA-10 | A | pr | removing a stored datum, a stored form or a store, or changing the classification or the purpose of a described datum, stops the run and escalates to the human; the builder cannot approve it | 0 |

Old data may be converted by versioned code the product runs, or read in its old form. The gate runs the released artifact to write that data; seeding a test this way is not the setup IT-1 forbids.

## Recovery
| id | class | phase | measure | limit |
|---|---|---|---|---|
| DATA-4 | A | pr | a store that is not derived and declares no tolerable loss and recovery time; one whose tolerable loss is less than all and that keeps no copy, or a copy that the credentials of the product or of its automation can alter or delete; a derived store with no test that writes through the product's operations, destroys it, rebuilds it and finds the same content | 0 |
| DATA-5 | A | nightly | the last copy does not restore without a human into a store the running version reads, loses more than the tolerable loss, or takes longer than the recovery time; an erased person is back once the restore has applied the erasures again; a copy older than its retention | 0 |

The record of erasures is kept outside the stores it is applied to. Before the first production deployment there is no copy, and DATA-5 passes; it does not apply to a repository that states `Deploys: nothing`, or to a product past its [retirement date](release.md).

## Personal data
| id | class | phase | measure | limit |
|---|---|---|---|---|
| DATA-6 | A | pr | a stored datum not classified as personal or not; a personal one with no purpose that `docs/product.md` declares | 0 |
| DATA-7 | A | pr | a personal datum with no test that it is absent from the store, read on its engine, after what production itself starts has run, once its retention has passed or its person has been erased, except what another declared purpose keeps; a system the product sent it to that is not asked to erase it; no operation a surface describes by which its person, or someone authorised, erases it, and no one else | 0 |
| DATA-8 | A | pr | a personal datum with no test that exporting its person's data returns it in a machine-readable form; secrets and data about other people are left out; the export is not an operation a surface describes, for its person or someone authorised and no one else | 0 |
| DATA-9 | A | pr | a value for a personal datum in test data, fixtures or seeds that is not recognisably synthetic; a configuration or a job outside production that can read a production store or copy | 0 |

The test kit generates the DATA-7 and DATA-8 tests from every datum that `data/` marks personal. The store adapter states how expiry is forced. These rules apply to every product that keeps personal data, whether or not a law obliges it. Erasure removes data from live stores; copies expire with their own retention, and a restore applies the erasures again. Data that cannot be deleted, as in an append-only log, meets DATA-7 when each person's data there has its own key and that key is destroyed, stays destroyed after a restore, and no derived store keeps the data in the clear. A queue meets DATA-7 and DATA-8 when its messages expire within a time that `docs/product.md` declares.

Only DATA-2 accepts an exception, for a change that closes a vulnerability and cannot be undone: the subject is the store and the stored form, the reason names the advisory or finding, and the expiry date is at most 180 days ahead.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Parallel change](https://martinfowler.com/bliki/ParallelChange.html) | expand, migrate, contract; that the previous version keeps reading is this constitution's own, from OPS-3 | DATA-2 |
| [Google SRE book](https://sre.google/sre-book/data-integrity/), chapter 26 | recovery is what matters, and replicas are not copies | DATA-4, DATA-5 |
| [GDPR](https://eur-lex.europa.eu/eli/reg/2016/679/oj), (EU) 2016/679, articles 5, 17, 25 and 32 | storage limitation, erasure, protection by default, restoring access | DATA-5 to DATA-7 |
| GDPR articles 15(3) and 20 | export in a machine-readable form | DATA-8 |
| [OWASP ASVS](https://github.com/OWASP/ASVS) 5.0.0: 14.1.1 and 14.2.7 | identifying sensitive data and deleting it after retention, at every level | DATA-6, DATA-7 |

Added: DATA-8 covers all of a person's data, not only what they provided. DATA-1, DATA-3, DATA-9 and DATA-10 are this constitution's own.
