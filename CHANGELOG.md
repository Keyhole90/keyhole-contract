# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-08

### Added

- `grant` / `get` / `revoke` / `bump` / `max_lifetime` registry with owner authorization.
- Status derivation: `Active`, `Expired` (at `now >= expires_at`), `Revoked` (sticky after expiry).
- Constructor `max_lifetime_secs` cap; reject duplicate IDs, zero commitments and past expiry.
- Persistent grant TTL sized to remaining lifetime plus margin; instance TTL extension.
- `granted` / `revoked` events carrying only public metadata.
- Lifecycle and storage tests via soroban `testutils` (auth, duplicates, expiry boundary, events, TTL, restoration).
