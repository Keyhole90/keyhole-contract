# Concepts and worked numbers

## The problem

Confidential tokens hide balances and transfer amounts. An auditor can still need a specific transfer or a bounded period. Keyhole gives the holder a way to disclose selected records to one named auditor for a set time, and to show later whether that permission is still live.

## What is public and what is not

| On the ledger | Off chain only |
|---|---|
| Grant ID (32 random bytes) | Which records were disclosed |
| Holder address | Ledger range, record IDs, amounts |
| 32-byte commitment | The descriptor salt |
| Expiry (Unix seconds) | The sealed bundle (ciphertext) |
| Revoked flag | The auditor's keys |
| `granted` and `revoked` events | |

The commitment binds the descriptor and the ciphertext digest. A random grant ID and salt keep the private scope fields from being guessed from it. The holder and the creation time are public ledger metadata.

## Grant lifecycle

1. The holder calls `grant(owner, id, commitment, expires_at)`. The owner signs.
2. While `now < expires_at` and the grant is not revoked, the status is `Active`.
3. At `now >= expires_at` the status is `Expired`. The exact second counts as expired.
4. `revoke` marks the grant `Revoked`. A revoked grant stays `Revoked` after its expiry date.

Expiry and revocation constrain future cooperative delivery and SDK checks. An auditor who already holds the plaintext can keep it.

## Worked numbers

The deployment below uses `max_lifetime_secs = 31,536,000` (365 days). Ledger time in the example is `T0 = 1,700,000,000`.

| Call | Result | Why |
|---|---|---|
| `grant(..., expires_at = T0 + 100)` | accepted | 100 s is inside the 365-day cap |
| `grant(..., expires_at = T0 + 31,536,000)` | accepted | exactly the cap is allowed |
| `grant(..., expires_at = T0 + 31,536,001)` | `LifetimeTooLong` (4) | one second over the cap |
| `grant(..., expires_at = T0)` | `ExpiryInPast` (3) | expiry must be after ledger time |
| second `grant` with the same ID | `DuplicateId` (1) | IDs are first come, first served |
| `get` at `T0 + 99` | `Active` | `99 < 100` |
| `get` at `T0 + 100` | `Expired` | `100 >= 100` |
| `revoke` by a different address | `NotOwner` (6) | only the stored owner may revoke |

## Storage lifetime

The contract extends a grant's record to cover its remaining lifetime plus a margin. It assumes 4 seconds per ledger, which over-provisions slightly because ledgers close about every 5 seconds.

For a grant that expires in 100,000 s:

* 100,000 / 4 = 25,000 ledgers
* plus a 17,280-ledger margin (about a day)
* TTL target = 42,280 ledgers

The target is capped at the network's maximum entry TTL. The local test environment uses 6,312,000 ledgers; check the real network's value in its settings before relying on a long grant. A record whose TTL lapses is archived; the next invocation that touches it restores it automatically and pays the restoration fee. `bump` extends it again.
