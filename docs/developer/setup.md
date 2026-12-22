# Setup and environment

## Tools

| Tool | Version |
|---|---|
| Rust | 1.91 or later (`rust-version` in `Cargo.toml`) |
| Wasm target | `wasm32v1-none` |
| stellar-cli | 30 for Wasm builds (soroban-sdk 30) |

```sh
rustup target add wasm32v1-none
export STELLAR_CLI_VERSION=30.0.0
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
stellar contract build
```

`STELLAR_CLI_VERSION` is read by the soroban-sdk build step. If the stellar-cli on your machine is older than 30, build the Wasm with `cargo build --release --target wasm32v1-none` and the variable set, or install a current stellar-cli.

On Windows, if the GNU toolchain fails to link the tests, run them with the MSVC toolchain.

## Environment variables

Names only are in `.env.example`; values stay outside the repository.

| Variable | Use |
|---|---|
| `STELLAR_RPC_URL` | RPC endpoint for deploy and invoke |
| `STELLAR_NETWORK_PASSPHRASE` | Network passphrase |
| `SOURCE_SECRET_ENV` | Name of the variable that holds the signing key |
| `KEYHOLE_SOURCE_SECRET` | The signing key itself (testnet only) |
