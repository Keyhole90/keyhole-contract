# Wave issues

Open tasks, each sized for one contributor in a one-week Wave sprint.
Points: Trivial 100, Medium 150, High 200.

Every task starts from the same setup and must keep CI green:

```sh
export STELLAR_CLI_VERSION=30.0.0
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

`scripts/create-issues.sh` turns each `## ` section of this page into a GitHub
issue, so keep the layout: a commit-style title, the `Complexity` and `Type`
lines, then `### Summary`, `### Acceptance Criteria` and `### Tech Stack`.

---

## test(storage): archive and restore a grant on a local network

- Complexity: High
- Type: test

### Summary

The unit tests rely on the test host's emulated restoration, so nothing yet shows
that a real network restores an archived grant and that `get` then returns the same record.

Add an opt-in integration test that runs against a local Quickstart network
(`docker run stellar/quickstart --local`). It deploys the Wasm, registers a
short grant, waits for the entry to archive, shows that `get` is served after
restoration (automatic restoration inside `InvokeHostFunction`, CAP-0066), and
documents the result and the fee it observed.

Affected files: `tests/quickstart.rs` (new), `.github/workflows/ci.yml`
(optional job), `README.md` (TTL and archival section).

Test command: `cargo test --locked -- --ignored quickstart`

### Acceptance Criteria

- [ ] The test is `#[ignore]` by default and skips with a clear message when no local RPC URL is set.
- [ ] It asserts the record is identical before and after restoration.
- [ ] The README states what was observed and which stellar-cli and Quickstart versions were used.
- [ ] No keys are committed; the test generates a funded account at run time.

### Tech Stack

Rust, `stellar-cli`, Stellar Quickstart, `RestoreFootprint`.

## feat(contract): get_many batch status read

- Complexity: Medium
- Type: feature

### Summary

An auditor who holds several envelopes checks each grant with its own
simulation. A batch read lets a client confirm many grants in one call.

Add `get_many(ids: Vec<BytesN<32>>) -> Vec<Option<GrantView>>` that returns
`None` for unknown IDs instead of failing the whole call, and caps the number
of IDs per call with a constant. It must not write storage or extend TTL.

Affected files: `src/lib.rs`, `src/grant.rs`, `tests/lifecycle.rs`, `README.md`.

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] Known, expired, revoked and unknown IDs are covered in one test.
- [ ] A call above the cap fails with a new documented error code appended after `InvalidConfig`.
- [ ] Existing error codes and `get` are unchanged.
- [ ] README API table and CHANGELOG are updated.

### Tech Stack

Rust, `soroban-sdk` 30, soroban `testutils`.

## feat(contract): let the owner remove an expired or revoked grant

- Complexity: Medium
- Type: feature

### Summary

Grant records stay in persistent storage until their TTL lapses. An owner who
no longer needs a record should be able to delete it and stop paying rent.

Add `remove(owner, id)`. It requires the stored owner's authorization and is
allowed only when the grant is `Revoked` or `Expired`. An `Active` grant is
rejected with a new error code. Emit a `removed` event with the ID and owner
only.

Affected files: `src/lib.rs`, `src/grant.rs`, `src/events.rs`, `tests/lifecycle.rs`.

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] Removing an active grant, a grant of another owner, and an unknown ID each fail with a distinct error.
- [ ] After removal `get` reports `NotFound` and the ID can be reused.
- [ ] The README states that a removed ID can be registered again and what that means for auditors.
- [ ] The event carries no scope, commitment or key data and a test asserts it.

### Tech Stack

Rust, `soroban-sdk` 30, soroban `testutils`.

## test(wasm): resource budget of grant, get and revoke on the compiled Wasm

- Complexity: Medium
- Type: test

### Summary

Native tests skip Wasm and VM costs, so the budget of each method is unknown.
Measure it on the compiled contract and fail CI when it grows unexpectedly.

Register the release Wasm in a test (`env.register_contract_wasm` /
`env.register` with the Wasm bytes), call each method and read
`env.cost_estimate().resources()` and `.budget()`. Check a documented upper
bound for CPU instructions, memory and read/write bytes, and publish the numbers
in the README.

Affected files: `tests/wasm.rs` (new), `.github/workflows/ci.yml`, `README.md`.

Test command: `cargo build --target wasm32v1-none --release --locked && cargo test --locked --release --test wasm`

### Acceptance Criteria

- [ ] The test reads the Wasm from `CARGO_TARGET_DIR` with a fallback to `target/`; no absolute path.
- [ ] Bounds leave headroom and are documented next to the measured values.
- [ ] CI builds the Wasm before running the test.
- [ ] The README lists the measured numbers and the stellar-cli version used.

### Tech Stack

Rust, `soroban-sdk` 30 `testutils`, `wasm32v1-none`.

## feat(bindings): generated TypeScript bindings checked in CI

- Complexity: Medium
- Type: feature

### Summary

Clients that do not use the Keyhole SDK still need typed access to the
registry. `stellar contract bindings typescript` generates it from the Wasm.

Add a script that builds the Wasm, generates the bindings into a temporary
directory, and compares the exported function and type names with the contract
spec. Add a CI step that runs it, and document how to generate and use the
bindings in `docs/reference`.

Affected files: `scripts/check-bindings.sh` (new), `.github/workflows/ci.yml`,
`docs/reference/contract.md`.

Test command: `bash scripts/check-bindings.sh`

### Acceptance Criteria

- [ ] The script fails when a method or type in the spec is missing from the bindings.
- [ ] It runs on a fresh Linux checkout with only stellar-cli 30 installed.
- [ ] The docs show one `get` call with the generated client.
- [ ] Generated files are not committed.

### Tech Stack

Bash, `stellar-cli` 30, `stellar contract bindings typescript`.

## test(lifecycle): property tests for status derivation

- Complexity: Trivial
- Type: test

### Summary

`Grant::status_at` is a small pure function with a sharp edge at
`now == expires_at`. Property tests guard it against future refactors.

Add `proptest` as a dev-dependency and check, for random `expires_at`, `now`
and `revoked`, that: a revoked grant is always `Revoked`; otherwise the status
is `Expired` exactly when `now >= expires_at`.

Affected files: `Cargo.toml`, `tests/status.rs` (new).

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] At least two properties, covering both rules above.
- [ ] `Cargo.lock` is updated and CI stays green.
- [ ] No change to contract code.

### Tech Stack

Rust, `proptest`.

## docs(reference): status decoding examples for TypeScript and Rust

- Complexity: Trivial
- Type: docs

### Summary

`get` returns `status` as a one-element vector holding a `Symbol`. Client
authors need a tested snippet to decode it correctly.

Add a section to `docs/reference/contract.md` with a short TypeScript snippet
(`@stellar/stellar-sdk`, `scValToNative`) and a Rust snippet (`soroban-sdk`), and
back each with a test or script that runs in CI so the examples cannot drift.

Affected files: `docs/reference/contract.md`, `tests/lifecycle.rs`.

Test command: `cargo test --locked`

### Acceptance Criteria

- [ ] Both snippets decode `Active`, `Expired` and `Revoked`.
- [ ] The Rust snippet is exercised by a test in `tests/`.
- [ ] The TypeScript snippet is run once by the contributor and the command is written in the PR.

### Tech Stack

Rust, TypeScript, `@stellar/stellar-sdk`.
