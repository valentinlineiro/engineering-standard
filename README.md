# engineering-standard

A language-neutral engineering standard, and the machinery that enforces it.

- `constitution/` what is required: mechanically checkable rules, phases, limits.
- `adapters/<language>/` how each rule is recognised and checked in one language, with fixtures `<id>.pass` and `<id>.fail`.
- `gates/` the runner that executes the checks per phase and decides.
- `examples/` a conformant project and one minimal violation per rule.
- `self/` checks that only apply to this repository.

Status: constitution drafted; adapters, gates, examples and self checks not written yet. This repository is judged by its own latest final release; the first release is cut by hand.
