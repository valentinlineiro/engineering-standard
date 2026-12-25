# Units with one purpose: design

## Intent
No junk drawers: no `utils`, `helpers` or any unit or type without a clear purpose, in production or test code. A drawer has no reason to refuse a new member, so it only grows.

## Approaches
- **A. A closed list of names.** Decidable by a program; dodged by another name.
- **B. A, and no domain unit of loose functions.** Stronger, and judges a shape rather than a purpose.
- **C. A, and a judge on purpose (chosen).** The name is the symptom; whether a unit has one purpose only a judge can tell.

## Design

### NAME-4, in `constitution/code.md`
Class A, phase hook, limit 0: a folder, file or type whose name is, or ends in, `util`, `utils`, `utility`, `utilities`, `helper`, `helpers`, `common` or `misc`, as a word of the name. So `date_utils` and `PaymentHelper` fail, and `CommonStock` does not. It covers all code, `test/kit/` included, and accepts no exception.

`Helper` and `Utility` leave UC-1, which keeps its other names, so that each fact is stated once.

### JDG-1, in `constitution/rules.md`
A sixth question: has each unit and type one purpose, stated by its name, that would refuse an unrelated member? It applies to `test/` as to `main/`, and to `shared/` and `kit/`. A 0 blocks, as for the other five.

### Pending
NAME-4 joins `pending-rules` dated 2027-06-22. Its check comes with the syntax rules, beside NAME-1 and NAME-2. The JDG-1 question blocks only once the judge passes calibration on that rubric.

## Left to the builder's judgement
`tools`, `support`, `manager` and `base` can be words of a product's domain, so the list leaves them to the judge; `manager` stays forbidden for use cases by UC-1.

## Non-goals
Restricting what a free function may do; a rule on unit size, which FMT-1 and CLS-1 already set.

## Sources
The advice against these names, not an enforced standard: Dave Cheney, "Avoid package names like base, util, or common"; search summaries only.

## After review
- `utility` and `utilities` left the list: in billing or energy they are domain words. UC-1 keeps `Helper` and `Utility` as before.
- `util`, `utils`, `misc` and `miscellaneous` fail in any position; the rest only as the last word. Modules, namespaces, packages and use cases are covered too.
- How a name is split into words is in the rule. Generated, vendored and framework-imposed names are exempt.
