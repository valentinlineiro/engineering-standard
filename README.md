# engineering-standard

A language-neutral engineering standard that lets a human supervise instead of approving each step.

The repository holds the standard, its documentation and the first checks. They run on every change proposal, the documentation checks also on `main`; see the [roadmap](docs/roadmap.md) for what is missing.

## Install

Needs a Rust toolchain with Cargo, and git.

```sh
cargo build --release --manifest-path gates/Cargo.toml
```

## Usage

```sh
cargo run --quiet --manifest-path gates/Cargo.toml -- --help
```

Run `gates/target/release/gate` in a git repository. Each command exits 0 (pass), 1 (fail) or 2 (not assessed).

- `gate docs`: DOC-1, DOC-2, DOC-3, DOC-7 and DOC-9 over the tracked files.
- `gate change --base <rev>`: DOC-5 and DOC-8 over the commits since `<rev>`.
- `gate control --base <rev>`: CTL-1, failing when a path in `control-paths` changed.
- `gate run --phase <phase> [--base <rev>]`: every rule of `hook`, `pr`, `main`, `rc`, `release`, `ship` or `nightly` (`pr` includes `hook`) as `pass`, `fail`, `not-assessed`, `pending` or `escalate`; the last two do not change the exit status. Without `--base`, the rules that compare with it are not assessed.

## Contents

- [constitution/rules.md](constitution/rules.md): what is required, starting point of the standard.
- [templates/](templates/): starting point of each document.
- [docs/product.md](docs/product.md): goals, scope and critical journeys.
- [docs/development.md](docs/development.md): context, concepts and risks.
- [docs/decisions/](docs/decisions/): why things are as they are.

## Contributing

Questions and proposals go to the repository's issue tracker. Changes are accepted only from people the owner has invited, as change proposals that the owner approves.

## License

Except `product.md`, `roadmap.md` and `development.md` under `docs/` and `templates/`, which are CC BY-SA 4.0:

UNLICENSED © Valentín Liñeiro
