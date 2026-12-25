# Data rules

Part of the [engineering constitution](rules.md); its conventions apply here.

- A **store** is anywhere the product keeps data to read it in another run: a database of any model, files, objects, an event log, a queue, the storage of a browser. A store adapter binds each kind.
- The **stored form** is the names, types and meaning of what is kept, whether the engine declares them or only the code does. A description of it lives under `data/`.
- A store is **derived** when it can be rebuilt entirely from other stores, as a cache or an index.
- A **person's data** is every personal datum that can be linked to them.
- **Production** is every environment with the protection of the one that serves users, including the one where a copy is restored.
- The **last release** is the last final release. Before the first one, DATA-2 and DATA-3 pass.

The purposes of personal data, each with its retention, and each store's tolerable loss and recovery time go under `Quality Requirements` in `docs/product.md`, because they are intent. The descriptions under `data/` name them and are not a control path, because adding a datum changes no intent.

## Evolution
| id | class | phase | measure | limit |
|---|---|---|---|---|
| DATA-1 | A | pr | a stored form that no description under `data/` states, or a write that does not match its description | 0 |
| DATA-2 | A | pr | a change after which the last release stops working with data written or converted by the new version | 0 |
| DATA-3 | A | pr | no test, on the store's real engine, in which the new version reads data written by the last release | 0 |

Old data may be converted by versioned code the product runs, or read in its old form.

## Recovery
| id | class | phase | measure | limit |
|---|---|---|---|---|
| DATA-4 | A | pr | a store that is not derived and declares no tolerable loss and recovery time; one whose tolerable loss is less than all and that keeps no copy, or a copy the product's credentials can delete; a derived store with no test that rebuilds it | 0 |
| DATA-5 | A | nightly | the last copy does not restore without a human, loses more than the tolerable loss, or takes longer than the recovery time | 0 |

## Personal data
| id | class | phase | measure | limit |
|---|---|---|---|---|
| DATA-6 | A | pr | a stored datum not classified as personal or not; a personal one with no purpose and retention, or missing from `sensitive` | 0 |
| DATA-7 | A | pr | no test that a personal datum cannot be read once its retention has passed, or once its person has been erased, except what another declared purpose requires keeping | 0 |
| DATA-8 | A | pr | no test that all of a person's data can be exported in a machine-readable form | 0 |
| DATA-9 | A | hook | a value for a personal datum in the tree that is not recognisably synthetic; production data copied outside production | 0 |

These rules apply to every product that keeps personal data, whether or not a law obliges it. Erasure removes data from live stores; copies expire with their own retention, and a restore applies the erasures again. Data that cannot be deleted, as in an append-only log, meets DATA-7 when the key that encrypts it is destroyed. These rules accept no exception.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Parallel change](https://martinfowler.com/bliki/ParallelChange.html) | expand, migrate, contract | DATA-2 |
| [Google SRE book](https://sre.google/sre-book/data-integrity/), chapter 26 | recovery is what matters, and replicas are not copies | DATA-4, DATA-5 |
| [GDPR](https://eur-lex.europa.eu/eli/reg/2016/679/oj), (EU) 2016/679, articles 5, 17, 25 and 32 | storage limitation, erasure, protection by default, restoring access | DATA-5 to DATA-7 |
| GDPR article 20 | export in a machine-readable form | DATA-8 |
| [OWASP ASVS](https://github.com/OWASP/ASVS) 5.0.0: 14.1.1 and 14.2.7 | classification and deletion, at every level | DATA-6, DATA-7 |

Added: DATA-8 covers all of a person's data, not only what they provided. DATA-1, DATA-3 and DATA-9 are this constitution's own.
