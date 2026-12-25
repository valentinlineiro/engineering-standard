# File checks (LAY-1, FMT-1, TST-2) plan

Spec: `docs/superpowers/specs/2026-12-25-first-checks-design.md`, change 2 without SEC-1, which follows alone because `gitleaks` has to be installed.

## Decisions
- A product root is a folder with a tracked `Cargo.toml`; a file belongs to the deepest one.
- Code under `src/` in a language with no adapter is not-assessed, never pass.
- `adapters/rust/` holds the layout patterns and the attributes that mark a test.
- A file of only `mod` and `use` declarations is no source unit for LAY-1.
- FMT-1 gives each staged file to `rustfmt` on its input; `rustfmt::skip` fails it.
- The documentation checks read the staged content, as SEC-14 does.

## Tasks, each test first
1. Products and units; LAY-1.
2. TST-2.
3. FMT-1, with a `Formatter` contract.
4. Documentation checks on staged content.
5. Fixtures, fix what `gates/` violates, take the three ids off `pending-rules`.

## Limits
Tests made by a macro that writes no test attribute are not recognised.
