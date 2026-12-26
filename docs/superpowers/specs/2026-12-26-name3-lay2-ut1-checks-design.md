# NAME-3, LAY-2 and UT-1 checks: design

## Intent
The gate stops an encoded name, a misplaced contract and a use case tested around its doubles. Checked rules go from 27 to 30.

## Approaches
- **A. These three now, UT-2 and UT-3 next (chosen).** No test rewrite hides the new checks in review. LAY-3 waits for DOM-1 and DOM-2, which must say how an aggregate is recognised.
- **B. All five at once.** About 80 unit tests rewritten in the same diff as three new checks.
- **C. All six.** Needs an aggregate convention with no aggregate in the repo to try it on.

## NAME-3
Amended to close the list:

> encodings: an `I` before a capitalised word in the name of an interface; a name led by `m_`; a name of two words or more led by a type tag (`arr`, `b`, `bln`, `dw`, `lp`, `lpsz`, `n`, `p`, `str`, `sz`)

- `IRepository` fails, `IOSource` and `Iterator` pass.
- `strName`, `bDone` and `n_rows` fail; `str`, `n` alone and `name_str` pass.
- Modules and types are not read for tags: only interfaces are read for `I`.
- Known cost: a domain word that is also a tag (`p_value`, `n_gram`, `b_tree` as a variable) fails and must be spelled out.

## LAY-2
The measure stays. The adapter and the check read it as:

- **Contract:** a trait, or a type with a field or alias that is a function (`fn`, `dyn Fn*`). Private means no `pub`.
- **Where:** in `src/main/`, a contract that is not private must be in a unit under `<module>/domain/` or `<module>/application/`.
- **Domain contracts:** a trait declared under `domain/` and implemented under `infrastructure/` fails. Matched by name within the product.
- **Contract-only units:** a unit under `application/` that declares a contract that is not private holds no function body, a default method included.

## UT-1
The measure stays. It is read as:

- **Adapter:** a type of `src/main/` that implements an application contract and is not in a `fakes/` folder.
- In `src/test/unit/`, naming an adapter inside a call's argument, or binding it to a name that is then an argument, fails. So a unit test of the adapter itself still builds it and calls it.
- In `src/test/unit/`, `doubles/` excluded, implementing an application contract fails: doubles live in `doubles/`.
- **Directly:** each test in a unit that mirrors a use case names, in its own body, something that use case unit declares.

## What gates/ must change
Measured today: no name, contract or contract unit breaks NAME-3 or LAY-2, and no adapter is passed in a unit test. The two tests of `run_phase` call the use case through a `run` function, so they will call it directly.

## Where things live
`adapters/rust/` names what is a function field and an implementation; the adapter returns it per unit and the domain judges. The three rules leave `pending-rules`, each with a fixture that fails and one that passes.

## Non-goals
LAY-3, UT-2, UT-3; a second language; type inference.

## Gaps that stay
An adapter built by a function in `kit/` and passed on is not seen. Names are matched as written, so an import alias hides them. Traits and fields made by a macro are not read.
