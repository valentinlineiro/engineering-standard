# Architecture rules: ARC-1, MOD-1, UC-1, CMP-1 and DLV-1

Second of three batches of rules decided by reading the tree (#63).

## Intent

Check the shape of a product: who depends on whom, what a use case is, and where the parts are wired. No network, no test run, no new dependency.

## Approaches

Where the work `run_phase` hands to other units of `application/` goes:

- **A (chosen).** `run_phase` is the only use case of a run. It reads through the contracts and hands the data to functions of `domain/`, which hold what `check_agents`, `check_files`, `standing` and `timed` hold today.
- B. Change UC-1 so a use case may orchestrate others. Cheaper, and it admits the coordinators the rule keeps out.

What an `infrastructure/` class is in a language without classes:

- **A (chosen).** A type that implements an application contract. The Rust adapter fixes this; the constitution does not change.
- B. Every struct of `infrastructure/`. About 238 constructions of 65 types, almost all of them internal data.

## Each rule

**ARC-1.** The layer of a unit comes from its path. A dependency is a path the unit names.

- The graph between `domain`, `application`, `infrastructure`, `in/`, `out/`, `composition`, `main` and `src/test/` is the rule's text.
- `domain` and `application` name no nondeterministic source; the adapter lists them. `domain` also names none of the paths in `adapters/rust/io-paths`.
- A crate of the manifest named in `domain` or `application` is listed for that layer in `dependencies` at the root, one `<layer> <crate>` a line. The file is a control path. This repository lists `percent_encoding` and `spdx` for `domain`.

**MOD-1.** A module is a folder of `src/main/` other than `composition`, `shared` and `catalogs`. Its public entry is what `crate::<module>` names directly. `shared/` holds only value objects, which are types with no method that takes `&mut self`, and domain errors: no trait and no free function. Only `infrastructure/` and `composition/` depend on another module, and `composition/<name>` may name anything of module `<name>`. No two modules depend on each other, directly or through others.

**UC-1.** A use case is what UT-1 and TST-1 already take it to be: a unit of `application/` that holds no contract, other than a `mod.rs` with no function. It has one public function, a constructor apart, names no other use case unit, and declares no name with the words the rule bans.

**CMP-1.** Outside `composition/` and `src/test/`, no unit constructs a type that implements an application contract; a type building itself does not count. `composition/` has no control flow. Only `infrastructure/out/config/` reads the environment; the arguments of the program are not the environment.

**DLV-1.** A mapper is a unit of `infrastructure/in/` whose name ends in `mapper`. Any other function there has complexity at most 3 and calls at most one use case. A mapper calls no use case and nothing in `out/`. "Element" is read as a function, as complexity is measured.

How UC-1 and DLV-1 read the source:

- A public entry is a public function at the top of a unit, a method of an implemented application contract, or a public method or associated function of a type the unit does not keep private. A constructor is an associated function that returns its type.
- A banned name is that of a type or of the file, not of a local.
- A call to a use case is the name of one of its entries followed by a parenthesis, in a unit that names its module. A unit that only receives the use case from elsewhere is not seen.

## Changes to the gate itself

- `check_agents`, `check_files`, `standing` and `timed` leave `application/`; their tests move with them. What describes each unit with its parsed source moves to `Products`.
- `infrastructure/in/cli/assessment.rs` becomes a mapper, and the function that calls two use cases is split.
- The variables `secrets/tool.rs` passes to the scanner are read in `out/config/`.

## Delivery

Two pull requests, to stay under the 1000 lines of FLOW-1:

1. UC-1 and DLV-1, with the refactor.
2. ARC-1, MOD-1 and CMP-1.

Each rule gets a pass and a fail fixture, loses its line in `pending-rules` and is named in the change record.

## Not covered

A dependency written in the body of a `macro_rules!`, one reached through a re-export or an alias, input and output through `std::io`, which `io-paths` does not list, and a type built by a function other than its own, such as a factory in another unit. Whether a module boundary is the right one. A callback handed over by name, `map(f)`, is not seen as control flow in `composition/`, and `std::env::temp_dir` is not taken as reading the environment.
