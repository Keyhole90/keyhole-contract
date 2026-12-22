# Contributing

## Setup

You need Rust matching `rust-version` in `Cargo.toml` and the Wasm target:

```sh
rustup target add wasm32v1-none
export STELLAR_CLI_VERSION=30.0.0   # PowerShell: $env:STELLAR_CLI_VERSION='30.0.0'
cargo test --locked
```

## Before opening a pull request

Run what CI runs (`.github/workflows/ci.yml`):

```sh
export STELLAR_CLI_VERSION=30.0.0
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
stellar contract build
```

## Guidelines

- One focused change per pull request, with [Conventional Commit](https://www.conventionalcommits.org) messages.
- Say `Closes #<issue>` in the pull request.
- Contract behaviour changes need a test under `tests/` using soroban `testutils` (real auth mocks, not hand-waved status).
- Keep plaintext balances, openings, private keys, and real audit records out of storage, events, fixtures, and logs.
- Document any new public metadata in the README.
- Never commit keys or `.env` files. Testnet and local networks only.

Open work is listed in [docs/wave-issues.md](docs/wave-issues.md). `scripts/create-issues.sh --dry-run` shows how that page maps to GitHub issues; maintainers run it without `--dry-run` to create them.
