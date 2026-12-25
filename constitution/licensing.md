# Licensing rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Licences
The product's licence is what stands before the owner under `License` in `README.md` (DOC-1); licences named there for particular files are not it, and their text is in those files. The file `licenses` at the root holds the [SPDX](https://spdx.org/licenses/) identifiers accepted in dependencies, one per line, an identifier `WITH` its exception being its own line. `LICENSE` and `licenses` are control paths: both are the owner's choice.

A dependency is here each package the lock holds, for any use: production, test, build or tooling. The packages the ownership file names as the owner's are not dependencies. A dependency's licence is the one it declares, read as the adapter states. An expression with `OR` is satisfied by one accepted alternative; `AND` asks all. Identifiers match exactly; `X-or-later` and `X+` are satisfied by any listed version from X on.

## Contributions
An owner is a person the ownership file names. The builder never certifies: the [Developer Certificate of Origin](https://developercertificate.org/) 1.1 is a statement of a person. A run is a run of the builder, and its work is contributed by whoever launches it, under the terms of its tool. A person who contributes work made with a tool of their own signs off; a tool named as co-author needs none. A bot the ownership file lists is its owner's work, as is a merge commit that adds no content of its own.

LIC-4 judges the commits a change adds, and its record counts only for those. Who made a commit, and whether a run made it, is read from a source the builder cannot write; a sign-off counts only in a commit that such a source attributes to the person who signs.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| LIC-1 | A | hook | a licence other than `UNLICENSED` whose text, for each identifier it names, is not in the file `LICENSE` at the root as the SPDX matching guidelines read it, or `SEE LICENSE IN` naming another file | 0 |
| LIC-2 | A | pr | a dependency, direct or transitive, whose licence expression `licenses` does not satisfy, or whose licence is unknown | 0 |
| LIC-3 | A | rc | an artifact without `LICENSE`, where there is one, or, for a dependency it holds, without the licence and notice files its package ships or, where it ships none, the SPDX text of its licence and the authors it declares | 0 |
| LIC-4 | A | pr | a commit with an author or co-author who is a person and not an owner, without that person's `Signed-off-by`; a `Signed-off-by` on a commit of a run | 0 |
| LIC-5 | A | pr | a change to what `README.md` has under `License` that the owner has not approved | 0 |

LIC-2 may be excepted for one package, version and licence expression or `unknown`, with no expiry. The others have no exceptions.

The licences proposed by the [template](../templates/licenses) are permissive. Accepting another one accepts what it asks of a distribution. These rules do not detect third-party code copied into the tree, by a person or a model, a licence file that says other than what its package declares, or what an artifact holds that the lock does not, such as a base image or a system package.
