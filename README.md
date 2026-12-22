# Keyhole Contract

Soroban registry of scoped, time-limited disclosure grants for confidential tokens.

[![CI](https://github.com/Keyhole90/keyhole-contract/actions/workflows/ci.yml/badge.svg)](https://github.com/Keyhole90/keyhole-contract/actions/workflows/ci.yml)

## Why it matters for Stellar

Confidential Soroban tokens hide balances and transfer amounts. Auditors still need a bounded window of activity. This contract records **who** granted access, for **which commitment**, and **until when** — without ever seeing plaintext balances, openings, or encryption keys.

Pair it with [`keyhole-sdk`](https://github.com/Keyhole90/keyhole-sdk) (TypeScript, not yet published to npm) to seal records off-chain and verify the on-chain grant before opening.

This is a **Stellar Wave** drop-in contract ([drips.network/wave](https://drips.network/wave/stellar)): integrators bring their own RPC, keys, and network. Keyhole does not host infrastructure.

## Status

Version 0.1.0 (unreleased). `grant`, `get`, `revoke`, `bump` and `max_lifetime` are implemented with owner authorization, duplicate-ID rejection, exact-second expiry, revocation that outlasts expiry, and TTL handling. The local ledger tests (`cargo test`) cover real owner authorization, unauthorized revocation, duplicate IDs, the exact expiry boundary, the event contents, TTL across the supported lifetime and restoration of archived records. The contract has not been audited. See [Limitations](#limitations).

## Install / build

Requires Rust matching `rust-version` in `Cargo.toml` and the Wasm target:

```sh
rustup target add wasm32v1-none
# soroban-sdk 30 needs stellar-cli major >= 30 when building Wasm:
export STELLAR_CLI_VERSION=30.0.0   # PowerShell: $env:STELLAR_CLI_VERSION='30.0.0'
cargo test --locked
stellar contract build              # or: cargo build --target wasm32v1-none --release
```

## 5-minute quick start

1. Build the Wasm (`stellar contract build`).
2. Deploy with a maximum grant lifetime (seconds), for example one year:

```sh
stellar contract deploy \
  --wasm target/wasm32v1-none/release/keyhole_contract.wasm \
  --source-account $SOURCE \
  --network testnet \
  -- --max_lifetime_secs 31536000
```

3. Register a grant (commitment is a 32-byte hex digest from the SDK):

```sh
stellar contract invoke \
  --id $REGISTRY \
  --source-account $HOLDER \
  --network testnet \
  -- grant \
  --owner $HOLDER \
  --id $GRANT_ID_BYTES \
  --commitment $COMMITMENT_BYTES \
  --expires_at $UNIX_EXPIRY
```

4. Read status (`Active` / `Expired` / `Revoked`) or revoke:

```sh
stellar contract invoke --id $REGISTRY --network testnet -- get --id $GRANT_ID_BYTES
stellar contract invoke --id $REGISTRY --source-account $HOLDER --network testnet -- revoke --owner $HOLDER --id $GRANT_ID_BYTES
```

Use the TypeScript SDK for descriptors, sealing, and auditor verification. Deploy only on testnet or local networks while evaluating.

## API reference

| Method | Auth | Behaviour |
|---|---|---|
| `__constructor(max_lifetime_secs)` | deployer | Rejects `0`. Caps `expires_at - now` for every grant. |
| `grant(owner, id, commitment, expires_at)` | `owner` | Rejects duplicate IDs, all-zero commitment, expiry ≤ now, lifetime over the cap. Stores public metadata and emits `granted`. |
| `get(id)` | none | Returns owner, commitment, expiry, `revoked`, and derived `status`. Does not extend TTL. |
| `revoke(owner, id)` | stored `owner` | Marks revoked (idempotent). Revoked stays revoked after expiry. Emits `revoked` once. |
| `bump(id)` | none | Anyone may pay to keep the grant entry live until expiry (+ margin). |
| `max_lifetime()` | none | Configured maximum lifetime in seconds. |

### Status rules

- `Expired` when `now >= expires_at` and not revoked.
- `Revoked` takes precedence over expiry.
- Encoded on the wire as `Vec[Symbol("Active"|"Expired"|"Revoked")]`.

### Errors

| Code | Name | When |
|---|---|---|
| 1 | `DuplicateId` | ID already registered |
| 2 | `InvalidCommitment` | Commitment is 32 zero bytes |
| 3 | `ExpiryInPast` | `expires_at <= now` |
| 4 | `LifetimeTooLong` | Past configured max |
| 5 | `NotFound` | No grant was ever registered with this ID |
| 6 | `NotOwner` | Caller is not the stored owner |
| 7 | `InvalidConfig` | Constructor got `max_lifetime_secs == 0` |

## Public metadata and security

**On ledger / in events:** grant ID, owner address, 32-byte commitment, expiry timestamp, revocation flag. Creation is also implied by the ledger close time of the `granted` event.

**Never stored:** plaintext balances, transfer openings, auditor private keys, envelope ciphertext, scope fields (ledger range, record IDs), or descriptor salt. Those live only in the off-chain sealed bundle.

An auditor who already received plaintext may retain it after expiry or revocation. Expiry and revocation constrain future cooperative delivery and SDK checks, not past possession.

## TTL and archival

On `grant` / `revoke` / `bump`, the contract extends the persistent grant entry to cover remaining lifetime (assuming ~4 s/ledger) plus a margin of 17 280 ledgers, clamped to the network max TTL. The contract instance is also extended. A record whose TTL lapses is archived, not deleted. Since Protocol 23 (CAP-0066) an invocation that touches it restores it automatically and pays the restoration fee, so its owner, commitment and revocation survive and its ID stays taken. `cargo test` covers this with the test host's emulated restoration; an opt-in test against a local network is listed in [docs/wave-issues.md](docs/wave-issues.md). Call `bump` before expiry if you need the record to stay live.

## Compatibility

| Component | Version |
|---|---|
| soroban-sdk | 30.0.0 |
| Protocol | 30 |
| Rust | `rust-version` in `Cargo.toml` (CI uses stable with rustfmt/clippy) |

## Limitations

- No on-chain binding of auditor identity beyond the off-chain commitment.
- Scope and record selection are entirely off-chain (SDK descriptor).
- No upstream confidential-token integration is part of this repository.
- The 4-seconds-per-ledger TTL assumption is a constant; a faster network needs `bump` earlier.

## Testnet verification

A 0.1.0 Wasm build was deployed to Stellar testnet (protocol 30) through the JavaScript SDK (upload plus create with the constructor argument), and `grant`, `get` and `revoke` were exercised through the [keyhole-sdk](https://github.com/Keyhole90/keyhole-sdk) testnet script. That run did not use the `stellar contract deploy` and `invoke` commands from the quick start. Use stellar-cli 30 or later for them, as soroban-sdk 30 requires; CI builds the Wasm with stellar-cli 30.0.1.

## Related projects

The [OpenZeppelin confidential token for Stellar](https://docs.openzeppelin.com/stellar-contracts/tokens/confidential/confidential) gives each account an auditor key and a zero-knowledge selective disclosure flow. Keyhole is complementary: it records a time-limited, revocable permission for sealed bundles of records, and the SDK checks it before an auditor opens a bundle. Registering a Keyhole grant makes the holder, the commitment and the expiry public, while OpenZeppelin disclosures are designed to leave no on-chain trace and prove the disclosed value. Choose Keyhole when a public, revocable authorization record is what you need.

## Documentation

GitBook-ready docs live in [docs/](docs/README.md) (table of contents: [docs/SUMMARY.md](docs/SUMMARY.md)).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Open work is in [docs/wave-issues.md](docs/wave-issues.md).

## Maintainer

Maintained by [Keyhole90](https://github.com/Keyhole90).

<a href="https://github.com/Keyhole90/keyhole-contract/graphs/contributors"><img src="https://contrib.rocks/image?repo=Keyhole90/keyhole-contract" alt="Contributors" /></a>

## License

Apache-2.0. See [LICENSE](LICENSE).
