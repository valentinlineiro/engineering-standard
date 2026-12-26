# CC-1 check: design

## Intent
The gate stops a function or a copy that breaks CC-1, in its own code first. Today the limits are followed by hand and missed.

## Approaches
- **A. Measured by the gate over the syntax tree (chosen).** Exact definitions; another language adds queries. All five measures are our code.
- **B. Clippy and jscpd.** Clippy counts the receiver as a parameter, skips closure parameters, has no cyclomatic measure and counts modules as nesting. jscpd adds Node.
- **C. lizard and jscpd.** No nesting measure; adds Python and Node.

## The rule
CC-1 is amended to say what each measure is:

> one check configuration over the whole tree: a function above 20 lines, every line from its signature to its end; cyclomatic complexity above 10; control constructs nested more than 2 deep; more than 1 parameter, the receiver not counted, exempt only a signature imposed by a type declared outside the repo; 100 tokens or more that appear twice, comments left out and literal values read as equal

## Design
- **A function** is a named function or a closure, in production and test code, those written inside macro calls included. Fixtures are not judged.
- **Lines:** all, blank and comment lines too, as FMT-1 counts them. Attributes and documentation above the signature are not part of it.
- **Cyclomatic complexity** (McCabe): 1, plus each `if`, loop, match arm after the first, match guard, `let ... else`, `&&` and `||`. `?` is not counted. A closure is measured apart.
- **Nesting:** `if`, `match` and loops inside one another within a named function. `else if` adds no level. A closure neither adds a level nor resets the count.
- **Imposed signatures:** a method of an implementation of a trait the repo does not declare; a closure written as the argument of a call to a name the repo does not declare. So `sort_by(|a, b| ..)` passes. A repo function with the same name removes the exemption.
- **Duplication:** lexical tokens without comments; string, character and number values read as equal, names not. Two runs that do not overlap, in one file or two. One finding per pair of runs, naming both places.
- **The limits** are constants of the check. No folder or file has its own.

### Where things live
- `adapters/rust/`: queries naming functions, control constructs, decision points and literals.
- The adapter returns, per unit, its functions (line, lines, complexity, nesting, parameters, whether imposed) and its tokens. The domain judges both.
- CC-1 leaves `pending-rules`, with a fixture that fails and one that passes.

### What gates/ must change
Measured today: three functions and at least one closure with two parameters, one place nested three deep, one repeated run of 100 tokens (the media table). Complexity is not measured yet. All fixed in the same change.

## Non-goals
Cognitive complexity; renamed or reordered copies; duplication in documents or configuration; a second language.

## Sources
SonarQube's duplication block (100 tokens), PMD CPD, and the sources of the Clippy lints named above, read on 2026-12-26.

## After review
- A macro call with several arguments that does not parse whole is read argument by argument. A function inside a `$( .. )*` repetition of `macro_rules!` may still go unmeasured.
- "The repo declares" means any declared name or trait, in any of its products. An import alias, a raw identifier or a trait made by a macro still passes as outside.
- A closure may be borrowed, parenthesised or in a block and still be imposed.
- A repo method that implements an outside trait (`new`, `fold`, `cmp`) removes the exemption for every call of that name.
- A repeated run is compared with the first place its tokens appear, so one copy can hide another until it is fixed.
- A table of 100 or more literal values reads as a copy of itself. Moving it out of the code is the way out.
- Signatures that the compiler or a C library imposes (procedural macros, `extern`) are judged, and nesting in a closure outside every named function is not.
