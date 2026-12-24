# engineering-standard

A language-neutral engineering standard that lets a human supervise instead of approving each step.

The repository holds the standard, its documentation and the first checks. Nothing runs them automatically yet: see the [roadmap](docs/roadmap.md).

## Install

Needs a Rust toolchain with Cargo, and git.

```sh
cargo build --release --manifest-path gates/Cargo.toml
```

## Usage

```sh
cargo run --quiet --manifest-path gates/Cargo.toml -- --help
```

Run `gates/target/release/gate docs` at the root of a repository. It checks DOC-1, DOC-2, DOC-3, DOC-7 and DOC-9 over its tracked files and exits 1 on a failure and 2 when something cannot be assessed. It cannot exit 0 yet: the DOC-2 check for template text needs the templates. It does not check link fragments.

## Contents

- [constitution/rules.md](constitution/rules.md): what is required, starting point of the standard.
- [docs/product.md](docs/product.md): goals, scope and critical journeys.
- [docs/development.md](docs/development.md): context, concepts and risks.
- [docs/decisions/](docs/decisions/): why things are as they are.

## Contributing

Questions and proposals go to the repository's issue tracker. This is a private repository: changes are accepted only from people the owner has invited, as change proposals that the owner approves.

## License

Except `docs/product.md`, `docs/roadmap.md` and `docs/development.md`, which are CC BY-SA 4.0:

UNLICENSED © Valentín Liñeiro
