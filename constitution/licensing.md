# Licensing rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Licences
The product's licence is what `README.md` names under `License` (DOC-1). The file `licenses` at the root holds the [SPDX](https://spdx.org/licenses/) identifiers accepted in dependencies, one per line, an identifier `WITH` its exception being its own line. `LICENSE` and `licenses` are control paths: both are the owner's choice.

A dependency is here each package the lock holds, for any use: production, test, build or tooling. Its licence is the one it declares, read as the adapter states. An expression with `OR` is satisfied by one accepted alternative; `AND` asks all. Who made a commit, and whether a run made it, is read from a source the builder cannot write.

The builder never certifies: the [Developer Certificate of Origin](https://developercertificate.org/) 1.1 is a statement of a person. The work of a run is contributed by whoever launches it, under the terms of its tool.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| LIC-1 | A | hook | a licence other than `UNLICENSED` whose text, for each identifier it names, is not in the file `LICENSE` at the root, or `SEE LICENSE IN` naming another file; `UNLICENSED` while `LICENSE` exists | 0 |
| LIC-2 | A | pr | a dependency, direct or transitive, whose licence expression `licenses` does not satisfy, or whose licence is unknown | 0 |
| LIC-3 | A | rc | an artifact without `LICENSE`, where there is one, or without the licence text and notices that each dependency it holds requires | 0 |
| LIC-4 | A | pr | a commit with an author or co-author who is neither an owner nor the builder, without that person's `Signed-off-by`; a `Signed-off-by` on a commit of a run | 0 |

LIC-2 may be excepted for one package, version and licence, with no expiry. The others have no exceptions.

The licences proposed by the [template](../templates/licenses) are permissive. Accepting another one accepts what it asks of a distribution. These rules do not detect third-party code copied into the tree, by a person or a model.
