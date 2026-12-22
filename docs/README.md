# Keyhole contract

Keyhole is a Soroban registry of scoped, time-limited disclosure grants for Stellar confidential tokens. A holder registers a grant for a named auditor. The registry stores who granted it, a 32-byte commitment and a public expiry. It never sees balances, record contents or keys.

The contract is one half of Keyhole. The other half is [`keyhole-sdk`](https://github.com/Keyhole90/keyhole-sdk), which builds the descriptor, seals the records to the auditor's key off chain and checks this registry before it opens a bundle.

## What it does

* `grant` records a grant after the holder authorizes it.
* `get` returns the grant and its status: `Active`, `Expired` or `Revoked`.
* `revoke` lets the holder end a grant early.
* `bump` lets anyone pay to keep a grant record alive.

## Status

Version 0.1.0 is unreleased. The contract has local ledger tests for authorization, duplicate IDs, the exact expiry second, revocation and TTL. It has not been audited. No testnet or mainnet deployment is published by this repository; see the [holder guide](guides/holders.md) to deploy your own on testnet.

## Where to start

| You are | Read |
|---|---|
| Learning the model | [Concepts and worked numbers](concepts.md) |
| A token holder | [Holders](guides/holders.md) |
| An auditor or verifier | [Auditors and verifiers](guides/auditors.md) |
| Running or integrating the registry | [Integrators and operators](guides/integrators.md) |
| Looking up a method or error | [Contract interface](reference/contract.md) |
| Contributing | [Setup](developer/setup.md), [Wave issues](wave-issues.md) |
