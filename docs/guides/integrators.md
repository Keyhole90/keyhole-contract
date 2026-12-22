# Integrators and operators

## Keeping records alive

`grant`, `revoke` and `bump` extend the grant record and the contract instance. If a record's TTL lapses it is archived. The next invocation that touches it restores it automatically (Protocol 23, CAP-0066) and pays the restoration fee; a `RestoreFootprint` operation also works. Schedule `bump` before the end of long grants, and run it for any grant you still need to show as `Expired` or `Revoked` later.

## Events

| Topic | Fields | When |
|---|---|---|
| `granted` | topics: ID, owner. data: commitment, expires_at | A grant is registered |
| `revoked` | topics: ID, owner | The first revocation only |

Events carry only public metadata. Index them by ID if you want a history of grants for an owner.

## Choosing the maximum lifetime

The constructor takes `max_lifetime_secs`. It caps `expires_at - now` for every grant and cannot be changed later. Pick a value that matches how long your auditors need access, and read the [storage lifetime numbers](../concepts.md#storage-lifetime) before choosing a year.

## Networks

Use testnet or a local network. Provide the RPC URL and secrets through your own configuration; the repository's `.env.example` lists the names only.
