# Architecture and tests

## Files

| Path | Role |
|---|---|
| `src/lib.rs` | Contract entry points, TTL helper |
| `src/grant.rs` | `Grant`, `GrantView`, `Status`, `DataKey`, `Error`, pure status logic |
| `src/events.rs` | `granted` and `revoked` events |
| `tests/lifecycle.rs` | Authorization, duplicates, limits, expiry, revocation, events |
| `tests/storage.rs` | TTL sizing, the clamp for long grants, `bump` |
| `tests/common/mod.rs` | Shared setup |

## Storage

* Instance storage: the maximum lifetime.
* Persistent storage: one `Grant` per ID (`DataKey::Grant(id)`).

Writing instance storage makes every call conflict, so the contract writes it only in the constructor.

## What the tests prove

* `grant_requires_real_owner_auth` runs without mocked auth first, then checks the recorded authorization.
* `another_signer_cannot_revoke_for_the_owner` signs as a different address while naming the owner.
* `exact_expiry_boundary` checks `now = expires_at - 1`, `expires_at` and `expires_at + 1`.
* `events_carry_only_public_metadata` compares events to the expected values.
* `archived_grant_is_restored_with_its_state` lets the TTL lapse and checks that the record, its ID and revocation still work (the test host emulates automatic restoration).
* Storage tests check the TTL of a short grant (25,000 + 17,280 ledgers), the clamp for a maximum-lifetime grant and that `bump` extends a record.

Native tests do not run the Wasm VM. Measuring Wasm costs is an open [Wave issue](../wave-issues.md).
