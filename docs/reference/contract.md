# Contract interface

Crate `keyhole-contract` 0.1.0, built with `soroban-sdk` 30.0.0.

## Methods

| Method | Auth | Behaviour |
|---|---|---|
| `__constructor(max_lifetime_secs: u64)` | deployer | Rejects `0` with `InvalidConfig`. Stores the cap. |
| `grant(owner, id, commitment, expires_at)` | `owner` | Rejects an all-zero commitment, `expires_at <= now`, a lifetime above the cap and a duplicate ID. Stores the record, extends TTL, emits `granted`. |
| `get(id) -> GrantView` | none | Returns the record and its derived status. Does not write or extend TTL. |
| `revoke(owner, id)` | stored owner | Marks the grant revoked. Repeating it is harmless and emits nothing the second time. |
| `bump(id)` | none | Extends the record to its remaining lifetime plus margin. Anyone may call it. |
| `max_lifetime() -> u64` | none | The configured cap in seconds. |

## Types

`GrantView` fields: `owner: Address`, `commitment: BytesN<32>`, `expires_at: u64`, `revoked: bool`, `status: Status`.

`Status` is `Active`, `Expired` or `Revoked`. On the wire it is a one-element vector holding the variant name as a `Symbol`.

## Errors

| Code | Name | When |
|---|---|---|
| 1 | `DuplicateId` | The ID is already registered |
| 2 | `InvalidCommitment` | The commitment is 32 zero bytes |
| 3 | `ExpiryInPast` | `expires_at <= now` |
| 4 | `LifetimeTooLong` | `expires_at - now` is above the cap |
| 5 | `NotFound` | No grant was registered with this ID |
| 6 | `NotOwner` | The caller is not the stored owner |
| 7 | `InvalidConfig` | The constructor got `0` |

## Events

`granted` (topics: `id`, `owner`; data: `commitment`, `expires_at`) and `revoked` (topics: `id`, `owner`).

## Constants

| Name | Value | Meaning |
|---|---|---|
| `ASSUMED_LEDGER_SECS` | 4 | Seconds per ledger used to size TTL |
| `TTL_MARGIN_LEDGERS` | 17,280 | Extra ledgers after expiry |
| `INSTANCE_TTL_THRESHOLD` | 30 x 17,280 | Instance is extended below this TTL |
| `INSTANCE_TTL_EXTEND_TO` | 31 x 17,280 | Instance TTL after extension |
