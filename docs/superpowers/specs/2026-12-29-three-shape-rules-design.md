# Check DEM-1, OCP-1 and FUN-1

## Intent

Close the last three pending rules that need only the parser and break our own
code today. Checked rules go from 39 to 42. No separate plan: this document is
the brief.

## Approaches

Each rule had two or three readings, counted over production code with a
throwaway parser. The owner ruled:

| Rule | Readings (sites to fix) | Ruling |
|---|---|---|
| DEM-1 | field accesses only (29); method calls too (66) | **fields only**: calls would fail ordinary iterator chains |
| OCP-1 | no branching on own enumerations (16); allowed inside their own methods (14) | **own methods allowed**: behaviour lives on the type |
| FUN-1 | branching on `Ok`/`Err` (3); also `map_err` (19); also `?` (152) | **also `map_err`**: translating an error handles it, `?` passes it on |

## DEM-1

In `domain/` and `application/`, a chain that reads 4 or more fields, tuple
fields included. Method names are not fields; calls, indexing, `?` and `&`
do not break the chain.

## OCP-1

In `domain/` and `application/`:

- a `match`, `if let`, `while let`, `matches!`, `==` or `!=` that names a
  variant of an enumeration declared in production code;
- a runtime type test: `Any`, `type_id`, `downcast`.

Exempt: the same inside an `impl` of that enumeration, trait implementations
included. `Option` and `Result` are not own enumerations.

The rule's text gains: "an enumeration's own methods may branch on it".

## FUN-1

In every production and test function: error handling is a `match`, `if let`
or `let else` on `Ok` or `Err`, or a call to `map_err`. A function that holds
any of them holds one statement. Comments and attributes are not statements.

## Fixing our code

- DEM-1: methods on the unit and its parts that return what the caller needs.
  Splitting a chain with `let` passes the check but is not a fix.
- OCP-1: move each branch into a method of its enumeration.
- FUN-1: move each translation or recovery into its own function.

Behaviour does not change: the existing tests stay as they are.

## Missed

- A chain split by `let`, or made of getters.
- A variant imported bare (`use Kind::*`) or through a renamed enumeration.
- Code inside macro arguments.
- `unwrap_or`, `.ok()` and the like swallowing an error: syntax alone does not
  tell whether they act on an `Option` or a `Result`.

## Left to the builder

Where the three checks live, how the adapter reports them and the names of the
new methods, under the code rules already checked.

## Done

The three ids leave `pending-rules`, the gate passes on this repository, and
the adversarial review's findings are fixed.

## After review

Changes to the design above:

- The sentence added to `OCP-1` ends "may branch on that enumeration", not
  "on it", which read as the external input.
- A runtime type test is a call to `type_id`, `downcast`, `downcast_ref`,
  `downcast_mut`, `type_name`, `TypeId::of` or `is::<T>`, or `Any` held as
  `dyn Any` or a bound. Bare names alike are not one.
- An enumeration is own within its product.
- FUN-1 counts the statements of every block down to the handling, so braces,
  a loop or an `async` block do not hide it. `while let` counts, and `Ok` and
  `Err` only when bare or of `Result`.
- DEM-1 also follows a chain through a dereference or a cast.

The DEM-1 fix is weaker than designed: `Facts` got five accessors that give
back its parts, so callers walk the same structure through a method. Methods
that answer what each caller needs would pass the limit of five a type
(CLS-1) and need `Facts` split first.

Also missed: `or_else` translating an error; a variant compared through a
constant or `contains`; a `From` for `ReadError` lets a later `?` drop its
context.
