# Licensing rules: design

## Intent
The product says under what terms it may be used, nothing enters it under terms the owner did not accept, what is distributed carries the notices it owes, and whoever contributes has said they may.

## Approaches
- **A. The human declares, the gate applies (chosen).**
- **B. The constitution fixes licence categories.** A GPL product could not use GPL dependencies: that choice is intent.
- **C. A `LICENSE` and no unknown licence.** A copyleft dependency enters unnoticed.

## Design
A new part, `constitution/licensing.md`.

- The product's licence is what `README.md` names under `License` (DOC-1).
- `licenses`, a file at the root, holds the SPDX identifiers accepted in dependencies, one per line. `LICENSE` and `licenses` are control paths.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| LIC-1 | A | hook | the README names a licence other than `UNLICENSED` and no `LICENSE` file at the root holds its text | 0 |
| LIC-2 | A | pr | a dependency, direct or transitive, of any use, whose SPDX licence expression the `licenses` file does not satisfy, or whose licence is unknown | 0 |
| LIC-3 | A | rc | an artifact without the product's licence, or without the licence text and notices each dependency it holds requires | 0 |
| LIC-4 | A | pr | a commit whose author is neither an owner nor the builder, without that author's `Signed-off-by` ([DCO](https://developercertificate.org/) 1.1); a `Signed-off-by` on a commit of a run | 0 |

- An expression with `OR` is satisfied by one accepted alternative; `AND` asks all.
- Who made a commit is read from a source the builder cannot write.
- The builder never certifies: DCO is a statement of a person. Its work is contributed by whoever launches it, under the terms of the tool.
- Exceptions: LIC-2 for one package, version and licence, no expiry. The others, none.
- `templates/licenses` proposes permissive licences (Apache category A): Apache-2.0, MIT, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, BSL-1.0, 0BSD.
- ADR 0024, `pending-rules`, `control-paths`, coverage pages.

## Non-goals
A licence mark in every file (REUSE); detecting third-party code a model reproduces, which is left as a named gap; patents and trademarks; the licence of this repository, which is the owner's to choose.

## Sources
OSPS Baseline 2026.08.28: LE-01.01, LE-02, LE-03, VM-05; DCO 1.1; SPDX License List; Apache 3rd Party License Policy and Generative Tooling Guidance; Linux Foundation generative AI policy. ISO/IEC 5230 was not read. OSPS asks a free licence of open source projects; a proprietary product may be `UNLICENSED` here.

## After review
Where this differs from the design above, `constitution/licensing.md` holds.

- LIC-5 is new: a change to README's `License` needs the owner.
- LIC-1 accepts `SEE LICENSE IN` only for `LICENSE`; the product's licence is what stands before the owner.
- The owner's own packages, named in the ownership file, are not dependencies.
- LIC-3 names the files that travel with a dependency.
- LIC-4 judges added commits only; co-authors count; tools, listed bots and empty merges need no sign-off; "run" means a run of the builder.
- The template adds `Unicode-3.0`, which common Rust dependencies need.
- Named gaps: base images and system packages; a licence file that contradicts the declaration.
