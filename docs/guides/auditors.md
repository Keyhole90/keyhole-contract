# Auditors and verifiers

You receive a sealed bundle from a holder. Before opening it, check the grant on the registry.

## What to check

Call `get` with the grant ID from the bundle's descriptor. The result has:

| Field | Meaning |
|---|---|
| `owner` | The holder who authorized the grant. It must equal the holder you expect. |
| `commitment` | Must equal the commitment you compute from the descriptor and the ciphertext. |
| `expires_at` | Unix seconds. The grant is not valid from this instant on. |
| `revoked` | Whether the holder revoked it. |
| `status` | `Active`, `Expired` or `Revoked`, derived at the current ledger time. |

Open the bundle only when the status is `Active` and every other field matches. The Keyhole SDK does these checks for you in `verifyGrant` and `openDisclosure`.

## Reading the status on the wire

`status` is a one-element vector holding a symbol, for example `Vec[Symbol("Active")]`. Decode the symbol and compare it with the three names above.

## What the registry can and cannot show

* It shows that the holder authorized a commitment and when it expires.
* It does not show what was disclosed, and a partial disclosure says nothing about whether the account history is complete.
* `NotFound` means no grant was ever registered with that ID. An archived record is restored automatically when it is read; it is not reported as `NotFound`.
