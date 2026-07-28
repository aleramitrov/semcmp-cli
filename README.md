# semcmp-cli

`semcmp-cli` compares two semantic versions and prints the one with higher precedence. It is a small Rust CLI for release tags such as `archive-2024.05.3`.

## Quick start

```sh
cargo run --quiet -- 1.2.3 1.10.0
```

```text
1.10.0
```

The exit status is `0` when both versions parse. Use it in scripts that need to pick the newest log archive tag.

## How it works

- Parses `MAJOR.MINOR.PATCH` with optional pre-release and build metadata.
- Applies Semantic Versioning 2.0.0 precedence rules.
- Ignores build metadata when deciding which version is greater.
- Prints the first argument when the two versions have equal precedence.

## Examples

Newer minor release:

```sh
cargo run --quiet -- 1.2.3 1.10.0
```

```text
1.10.0
```

Pre-release ordering:

```sh
cargo run --quiet -- 1.0.0-rc.1 1.0.0
```

```text
1.0.0
```

Equal precedence with different build metadata:

```sh
cargo run --quiet -- 2.4.1+linux 2.4.1+windows
```

```text
2.4.1+linux
```

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Both versions parsed and a result was printed |
| 1 | At least one version was invalid |
| 2 | Missing arguments or too many arguments |

## Project layout

```text
src/lib.rs            parser, ordering, and display
src/main.rs           argument handling and output
tests/precedence.rs   integration coverage
```

## Development

```sh
git clone https://github.com/aleramitrov/semcmp-cli
cd semcmp-cli
cargo test
```

Build the release binary with `cargo build --release`.

The comparator follows Semantic Versioning 2.0.0. Build metadata is validated and preserved in output, but it does not affect ordering.
