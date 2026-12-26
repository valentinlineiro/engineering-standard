# First batch of checks and the Rust adapter: design

## Intent
The gate judges its own code by the standard: 18 more rules stop instead of being reported as pending (8 of 222 checked today, 26 after).

## Approaches
- **A. Configure existing tools.** `clippy`, `rustfmt`, `gitleaks`, `cargo-deny`. Many rules would be only partly covered, and a partly checked rule cannot leave `pending-rules`.
- **B. Own checks over the syntax tree (chosen).** `tree-sitter`, with queries per language. Another language adds queries, not an engine. Every check is written here.
- **C. Lints inside the compiler** (Dylint). Sees types; tied to unstable compiler interfaces and to Rust.

## Design

### Where things live
- `adapters/rust/`: what the constitution asks a language adapter to state, as data: queries, file naming, test recognition. It joins `control-paths`. The gate embeds it, so the adapter and the engine are released together.
- `gates/`: the engine. `tree-sitter` is used only under `infrastructure/out/`.
- A **product root** is a directory holding a Cargo manifest. The layout applies to each; `gates/` is one. `src/main/lib.rs` counts as the process entry and holds only module declarations.

### The rules, in three changes
1. **Exceptions:** EXC-1, EXC-2, EXC-3. A finding gains a subject, and the lines of `exceptions` are applied to findings after every check has run.
2. **Files:** LAY-1, FMT-1 (`rustfmt --check`, and 200 lines a file), TST-2, SEC-14, SEC-1.
3. **Syntax:** SUP-1, TST-3, TST-8, CLS-1, INT-1, PAR-1, NAME-1, NAME-2, MAG-1, UT-4.

Each change removes its ids from `pending-rules`, so the owner approves what starts to block. Each rule has a fixture that fails and one that passes, as today. What `gates/` violates is fixed in the same change.

### External tools
- SEC-1 runs `gitleaks`, at a pinned version checked by digest in the workflow. Where it is missing the rule is not-assessed and the run stops, so it must also be installed where the gate runs locally.
- `rustfmt` comes with the pinned toolchain.

### The first change
It also holds SEC-14, the first checked rule that accepts an exception, so the path is used end to end. The gate cannot read change records yet, so EXC-2 and EXC-3 also stop the repair of an incident or a vulnerability, where the rule gives it a delay.

## Non-goals
The other code and test rules, CC-1 among them; architecture and domain rules, which need dependency resolution; migrations and baselines, so no product can adopt these rules with violations yet; a second language; SARIF output.

## Sources
tree-sitter and gitleaks from general knowledge, not verified in this session; Dylint and the 2026 Clippy goal from search summaries.

## After review
- SEC-14 and the exception rules read what git holds staged, not the working copy, which a checkout, an attribute or an edit could make differ.
- A symbolic link's content is judged too: only submodules are skipped. `exceptions` that is not one plain file is not assessed.
- A media mark also asks for the zeros a real header has, and more formats count. A binary placed behind a real header still passes: stopping it needs a parser per format.
- A line of spaces or tabs is a malformed line.

## After review of the second change
- tree-sitter came in here rather than with the syntax rules: reading line by line let tests and code through.
- One contract per language adapter gives the facts of a source and runs its formatter, with only the root's staged configuration.
- A manifest or a link under `src/`, and code pulled by path from a file that is no unit, fail LAY-1.
- Code of a language without an adapter is not assessed, under `src/` or elsewhere; `.github/` is the platform's.
- A documentation example that `cargo test` runs is a test outside `src/test`.
- A test made by a macro the adapter does not list, and that writes no test attribute, is not recognised.

## After review of the third change
It came in two halves: names, marks and titles first; CLS-1, INT-1, PAR-1 and UT-4 next.

- A macro body is parsed again as code, so the same queries judge what it declares, suppresses and counts.
- NAME-1 reaches lifetimes, type parameters and loop labels, as the owner decided.
- A capital name is a binding in a parameter, a closure or a plain `let`.
- A number is named by the constant, attribute or discriminant that holds it, not by code inside it.
- `while i < n` makes `i` a loop index, as `for` does.
- The titles of parameterised cases are titles.

Not judged, or judged harshly, and left as it is:
- `#[warn(..)]` passes: it relaxes a lint only under a `deny`, which one attribute does not tell.
- No vendored or generated code is declared yet, so NAME-4 judges it all.
- NAME-4 reads source units, declared modules and types and the package: not `[lib]` or `[[bin]]` names, nor files that are no unit.
- `sha1` with `sha2` is a numbered series.
- TST-8 reads `todo` in any comment of a test, prose included.
- Scanner marks such as `nosemgrep` and `NOSONAR` are not listed.

The second half: review found eight gaps, all closed.

- Parentheses around one type are no tuple, and a receiver written with its type is no parameter.
- PAR-1 reads `&mut` on the parameter itself, not one nested in its type.
- UT-4 judges control flow inside a macro call in a test.
- Types of one name in different modules or `cfg` branches do not add up.
- A block for a type parameter, a primitive or a standard library type counts on its own.
- A declaration named by a metavariable is measured.
- A tuple is followed through aliases, references and `Self`.

Left as it is:
- Methods that a macro call adds inside a block or trait are not counted.
- PAR-1 does not follow an alias of `bool` or `Option`.
- PAR-1 reads a path or a trait by its last name, so namesakes collide.
- PAR-1 judges `extern` signatures: the plan exempts only trait implementations.
- A type split between its name and an alias of it is measured apart.
