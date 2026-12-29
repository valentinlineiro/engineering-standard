# Code rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Architecture and domain
| id | class | phase | measure | limit |
|---|---|---|---|---|
| ARC-1 | A | hook | dependency graph by fixed path: `domain` depends only on the language's standard core and itself, without nondeterministic sources (time, randomness and the environment come through application contracts); `application` depends on `domain` and `shared`, without nondeterministic sources; `infrastructure` depends on `application`, `domain` and `shared`; `in/` never depends on `out/` and `out/` never on `in/`; `composition` depends on `src/main` except `fakes/`; only `main` depends on `composition`; `main` depends only on `composition`; modules see each other only as MOD-1 says; external dependencies in domain and application only from the per-layer allowlist; production never depends on `src/test/` | 0 violations |
| LAY-1 | A | hook | a source unit under `src/` outside the layout paths | 0 |
| LAY-2 | A | hook | a contract (any type with callable members, including function-typed properties) declared in `src/main` outside `domain/` and `application/`, unless private to its unit; a contract declared in `domain/` and implemented by `infrastructure/`; logic in a unit of `application/` meant to hold only contracts | 0 |
| LAY-3 | A | hook | a public class in `infrastructure/out/` that implements no application contract (mappers and any other class there are private); the public entry of an aggregate exposing anything but the root, value objects, errors and events; an entity used outside its aggregate; a value object with mutable state or an external dependency | 0 |
| SUP-1 | A | hook | a suppression: any comment or annotation that disables, ignores or relaxes a lint, type, format, coverage or mutation check, or an unchecked cast that silences the type checker | 0 |
| CTL-1 | A | pr | a diff touching a control path, counting both sides of a rename or move, stops the run and escalates to the human; the builder cannot approve it. Fixture: a diff that edits a check's own configuration | 0 |
| MOD-1 | A | hook | a dependency on another module other than its public entry (allowed only from `infrastructure/` and `composition`); a dependency on `src/main/shared/` that is not a value object or domain error; a cycle between modules | 0 |
| NAME-1 | A | hook | a single-letter name other than `i`, `j`, `k` as a loop index or as the parameter of a one-expression lambda | 0 |
| DEM-1 | A | hook | in domain and application, a chain of 4 or more member accesses (external payloads are converted to own types at the boundary, where this does not apply) | 0 |
| NUL-1 | A | hook | in domain and application, a null value returned, accepted or stored; absence is the one absence value or type the adapter fixes; null lives only in boundary adapters | 0 |
| CLS-1 | A | hook | a class with more than 5 public methods, more than 100 lines or more than 4 instance fields | 0 |
| DOM-1 | A | hook | the aggregate root without a non-public constructor and a public factory (creation and rehydration); an entity created outside its aggregate; an exported function that creates one | 0 |
| DOM-2 | A | hook | a domain event that no use case takes as its input; value objects wrapping one primitive with no validation or behaviour | 0 |
| UC-1 | A | hook | a unit of `application/` that holds other than one use case, or a use case with more than one public entry point; a use case that depends on another use case; new names Manager, Helper, Utility, generic Service, Coordinator, Facade, Workflow, Saga | 0 |
| OCP-1 | A | hook | in domain and application, a runtime type test, or a branch chain on a type discriminant (a property of a value whose type is a closed set of variants, or an own enumeration); an exhaustive branch over an external input is allowed only in a mapper in `infrastructure/`; an enumeration's own methods may branch on that enumeration | 0 |
| INT-1 | A | hook | an interface with more than 5 methods | 0 |
| INH-1 | A | hook | a production class that extends a concrete class (composition over inheritance); exempt the language's base error type and the one domain error base | 0 |
| CMP-1 | A | hook | creation of an `infrastructure/` class outside `src/main/composition/` and `src/test/` (including by reflection or factory); in `composition/` any control flow: branch, loop, conditional or short-circuit expression, error handling, callback, collection iteration; reading the environment outside `infrastructure/out/config/` | 0 |
| DLV-1 | A | hook | an element of `infrastructure/in/` other than a mapper with cyclomatic complexity above 3, or calling more than one use case; a mapper that calls a use case or `out/` | 0 |

## Errors
| id | class | phase | measure | limit |
|---|---|---|---|---|
| ERR-1 | A | hook | domain error without a literal stable `code`; raising a generic untyped error, or a domain error without the stable `code`, in domain or application | 0 |
| ERR-2 | A | pr | contract suite throws every domain error and an unknown error through every `infrastructure/in/` role: response carries `code` and `message`, an explicit status where the transport has one, a generic fallback, no stack, no class name | 0 failures |
| ERR-3 | A | hook | catch-and-format of errors outside the error mapper in `infrastructure/in/`; error handling in `infrastructure/out/` that does anything but raise a domain or application error, or retry as [RES-2](resilience.md) allows; an empty handler or a swallowed error anywhere (turning a declared error into a degraded result the interface description names does not swallow it) | 0 |

## Code
| id | class | phase | measure | limit |
|---|---|---|---|---|
| CC-1 | A | hook | one check configuration over the whole tree: a function above 20 lines, every line from its signature to its end; cyclomatic complexity above 10; control constructs nested more than 2 deep; more than 1 parameter, the receiver not counted, exempt only a signature imposed by a type declared outside the repo; 100 tokens or more that appear twice, comments left out and literal values read as equal | 0 |
| PAR-1 | A | hook | boolean parameter; variadic, optional or default parameter; a sole object parameter typed inline instead of by a named type from the same layer or a lower one; a function that mutates its parameter; exempt only a signature imposed by a type declared outside the repo (library callbacks). Constructors count: dependencies travel in one named type | 0 |
| MIN-1 | A | pr | a single-implementation contract, except an application contract that a use case uses and a non-fake `infrastructure/out/` class implements; an application contract with no use-case user or no non-fake `out/` implementation; pass-through wrappers, unread config keys, unused exports or variables | 0 new |
| COM-1 | A | hook | commented-out code; a comment restating the next symbol | 0 |
| COM-2 | A | hook | journal, attribution, closing-brace and banner comments (`// ----`); `TODO`, `FIXME`, `HACK` without an issue reference | 0 |
| FUN-1 | A | hook | a function containing error handling in which the handling is not its only statement | 0 |
| NAME-2 | A | hook | the names `temp`, `tmp`, `obj`, `thing`, `stuff`, `foo`, `bar`; the suffixes `Info`, `Data`, `Impl`; numbered series (`a1`, `a2`) | 0 |
| NAME-3 | A | hook | encodings: an `I` before a capitalised word in the name of an interface; a name led by `m_`; a name of two words or more led by a type tag (`arr`, `b`, `bln`, `dw`, `lp`, `lpsz`, `n`, `p`, `str`, `sz`) | 0 |
| NAME-4 | A | hook | a name of a folder, file, module, namespace, package, type or use case that holds the word `util`, `utils`, `misc` or `miscellaneous`, or ends in the word `helper`, `helpers`, `common` or `commons`, in production or test code, `shared/`, `doubles/` and `kit/` included | 0 |
| MAG-1 | A | hook | in production code, a numeric literal other than -1, 0 or 1 outside a named constant | 0 |
| FMT-1 | A | hook | the formatter check fails, or a unit exceeds 200 lines | 0 |
| WF-1 | A | pr | production change in domain or application without a test change in the same diff | 0 |
| WF-2 | A | pr | files changed outside the scope declared in the [change record](work.md) | 0 |
| DEP-1 | A | pr | dependency added without a justification in the change record | 0 |

For NAME-4 a name is read without its extensions, from the first dot that does not lead it, split into words at `_`, `-`, spaces, digits and changes of case (`HTTPUtils` is `http`, `utils`) and compared without case. So `date_utils` and `PaymentHelper` fail, `CommonStock` passes, and `dateutils` is one word, left to JDG-1. Exempt: generated or vendored code, and a name that a tool or framework declared outside the repo imposes, as the adapter lists.
