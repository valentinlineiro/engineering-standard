# Domain, errors and doubles: LAY-3, DOM-1, DOM-2, ERR-1, ERR-3, DBL-1

Third of three batches of rules decided by reading the tree (#63).

## Intent

Close six rules and the last batch: 59 to 65 checked.

## Approaches

The root of an aggregate:

- **A (chosen).** By convention: the type named after the folder, in PascalCase.
- B. An empty marker trait, as jMolecules marks roots. The name stays free, and every product has to declare and implement the trait.

A discarded error:

- **A (chosen).** Clippy, which knows types, for the methods on `Result`; the tree for the rest. The gate compiles the product.
- B. The tree alone, inferring the type from the declared return of the function called. A `Result` held in a variable passes.
- C. The tree alone, banning the same methods on `Option` too. It fails code the rule allows.

## Element kinds in Rust

Stated by the adapter. Inside `domain/<aggregate>/`, the first that applies:

| Kind | Recognised by |
|---|---|
| root | the type named after the folder |
| error | a type with a `code` method |
| event | a type declared in `events.rs` or under `events/` |
| entity | a struct with a field named `id` |
| value object | any other type |

The **error mapper** is the unit `error_mapper.rs` of a role of `infrastructure/in/`.

## ERR-1

In `domain/` and `application/`:

- a domain error whose `code` returns anything but a string literal. For a computed `code`, a domain error is a type a function fails with or one declared in `errors.rs`, so a value object may compute its own;
- a type a public function fails with, declared in the product, with no `code`;
- a public function, `Result` alias or associated error type whose error is `String`, `&str`, a trait object or a catch-all of a listed crate;
- `panic!`, `unreachable!`, `todo!`, `unwrap` or `expect`.

## ERR-3

- A method of `adapters/rust/discarding-methods` called on a `Result` (`ok`, `unwrap_or`, `unwrap_or_default`, `unwrap_or_else`, `map_or`, `map_or_else`), and `let _ =` on one. Clippy finds both, with a configuration the gate writes; the product's own does not count. A product that does not compile is `not-assessed`. What is compiled is what is staged, copied outside the repository and built in `gate/` under the product's `target/`, so that nothing built of the staged content passes for the working tree's. ERR-3 stays in `hook`: a run that starts cold builds that folder before the gate, as the adapter of the forge does. A `let _ =` on any `#[must_use]` type is reported, since Clippy does not say which. A `Result` that a statement drops (`load();`) is found too. Every target is built, tests and examples with it; no lint of the product stops the build.
- An `Err` arm that is empty, or that gives a value instead of an error without using the error it binds, and an `if let Ok` with no `else`. Read from the tree. An error that reaches the result is reported, not swallowed. A `_` beside an `Ok` arm, the `else` of an `if let Ok` and the `else` of a `let Ok` are `Err` arms too, and a guard that asks the error uses it.
- An `Err` arm or `map_err` that formats, in `infrastructure/in/` outside the error mapper.

Compiling runs the build scripts and macros of the judged code. EVD-1 governs where that may happen; this rule adds no signing identity to the run.

## DBL-1

A unit under `src/test/doubles/` fails on control flow (the list CMP-1 uses), a closure, or a call that is not on the adapter's allowlist: the methods `get`, `insert`, `put`, `contains`, `contains_key`, `remove`, `push`, `borrow`, `borrow_mut` and `lock`, and the calls that only make a value (`new`, `default`, `vec!`, `clone`, `to_string`, `to_owned`, `to_vec`, `into`, `String::from`, `Duration::from_secs` and names in upper case). `fakes/` is left to DBL-2.

## LAY-3

- A `pub` or `pub(crate)` type under `infrastructure/out/` that implements no application trait. `pub(super)` and `pub(in ...)` count as private to the role.
- The public entry of an aggregate (`domain/<aggregate>/mod.rs`) declaring or re-exporting an entity publicly.
- An entity named outside its aggregate.
- A value object with a `&mut self` method, a field of a listed interior mutability type, or an import from outside the product and the standard library.

## DOM-1

- A folder under `domain/`, other than `shared/`, with no type named after it.
- A root with a public field, or an enum as root, since its variants are public.
- A root with no public associated function that returns it. One serves creation and rehydration: the gate cannot tell them apart without names.
- An entity built (struct literal or typed call) outside its aggregate.
- A public free function that returns a new entity.

## DOM-2

- An event no use case takes as a parameter of its public function.
- A value object of one field of a primitive type, with no method beyond reading it and no constructor that can fail.

## This repository

- ERR-3: Clippy reports 30 discarded errors today.
- DBL-1: `StatedClock` branches.
- LAY-3: four public types under `out/` implement no contract.
- DOM-1: seven of the nine folders under `domain/` (all but `change` and `snapshot`) have no type named after them. They get one, or their content moves.

## Delivery

One rule or pair per pull request, under FLOW-1's 1000 lines. A rule leaves `pending-rules` in the pull request that leaves the repository passing it.

1. DBL-1.
2. ERR-1.
3. ERR-3: fix the discarded errors, with no rule change.
4. ERR-3: the check, in three: what the tree says is swallowed, what in/ formats, then Clippy and the rule.
5. LAY-3 and DOM-2.
6. DOM-1: give each aggregate its root, with no rule change.
7. DOM-1: the check.

Each rule comes with a pass and a fail fixture and one change record.

## Not covered

For ERR-1: an error type that is neither text nor a trait object nor declared in the product, one renamed by `use`, a domain error with no `code` that no public signature names, and `assert!`, `process::exit` or indexing as ways to stop. For DBL-1: a callback held in a field or passed as a function, and `new` on a type that does real work. An error discarded by a method of a product's own type. An entity reached through a value the root returns, without naming its type. For ERR-3: `while let`, a panic outside domain and application, `is_ok`, `is_err` and `matches!`, `iter` on a `Result`, and a `map_err` given a function by name, which the tree does not read for formatting. Nor does it see `Display::fmt` called by its path, or an error made text by `String::from`. A discard written `_ = load()`, `drop(load())`, `let _name = load()` or by flattening it away is not seen, nor code behind a feature that is not on by default, a `required-features` target or a package outside `default-members`. A build script that needs git, or a dependency in a submodule, leaves the product `not-assessed`.
