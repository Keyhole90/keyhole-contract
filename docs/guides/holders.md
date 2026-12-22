# Holders

A holder registers a grant, hands a sealed bundle to the auditor, and can revoke the grant.

## 1. Deploy a registry (testnet)

You need Rust, the `wasm32v1-none` target and `stellar-cli` 30 (soroban-sdk 30 builds Wasm only with stellar-cli 30 or later).

```sh
stellar contract build
stellar contract deploy \
  --wasm target/wasm32v1-none/release/keyhole_contract.wasm \
  --source-account <identity> \
  --network testnet \
  -- --max_lifetime_secs 31536000
```

The constructor argument is the longest lifetime in seconds that any grant may have. Use a testnet identity; never commit its secret.

## 2. Register a grant

The SDK produces the grant ID and the commitment (see the [SDK docs](https://github.com/Keyhole90/keyhole-sdk)). With the CLI:

```sh
stellar contract invoke --id <registry> --source-account <holder> --network testnet \
  -- grant --owner <holder> --id <grant-id-hex> --commitment <commitment-hex> --expires_at <unix-seconds>
```

## 3. Check or revoke

```sh
stellar contract invoke --id <registry> --network testnet -- get --id <grant-id-hex>
stellar contract invoke --id <registry> --source-account <holder> --network testnet \
  -- revoke --owner <holder> --id <grant-id-hex>
```

Revoking twice with the same owner is harmless and emits one event.

## What to remember

* Anything an auditor already decrypted can be kept.
* Choose a 32-byte random grant ID. IDs are global; verify the stored owner and commitment before relying on a record.
* The registry shows the holder, the commitment and the expiry to everyone.
