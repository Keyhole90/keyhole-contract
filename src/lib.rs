//! Keyhole grant registry.
//!
//! Records that an owner granted a named auditor scoped, time-limited access to
//! disclosure data, bound by a 32-byte commitment. Disclosure contents and keys
//! never touch this contract. See the README for what is public.
#![no_std]

mod events;
mod grant;

pub use events::{Granted, Revoked};
pub use grant::{DataKey, Error, Grant, GrantView, Status};

use soroban_sdk::{contract, contractimpl, Address, BytesN, Env};

/// Seconds per ledger assumed when converting a grant lifetime into a TTL.
/// Ledgers close about every 5 seconds, so assuming 4 over-provisions by about a
/// quarter. If ledgers get faster, a grant can be archived before it expires;
/// archived entries are restorable (not lost) and `bump` extends them.
const ASSUMED_LEDGER_SECS: u64 = 4;
/// Extra ledgers kept past expiry so an expired status stays live for a while.
const TTL_MARGIN_LEDGERS: u32 = 17_280;
/// The contract instance is extended when its TTL drops below this many ledgers.
const INSTANCE_TTL_THRESHOLD: u32 = 30 * 17_280;
/// Ledgers the contract instance is extended to.
const INSTANCE_TTL_EXTEND_TO: u32 = 31 * 17_280;

#[contract]
pub struct Keyhole;

#[contractimpl]
impl Keyhole {
    /// `max_lifetime_secs` caps `expires_at - now` for every new grant.
    pub fn __constructor(env: Env, max_lifetime_secs: u64) -> Result<(), Error> {
        if max_lifetime_secs == 0 {
            return Err(Error::InvalidConfig);
        }
        env.storage()
            .instance()
            .set(&DataKey::MaxLifetime, &max_lifetime_secs);
        Ok(())
    }

    /// Register a grant. Requires `owner` authorization.
    ///
    /// IDs are global and first come, first served: pick 32 random bytes, and
    /// check `owner` and `commitment` on the stored record before relying on it.
    pub fn grant(
        env: Env,
        owner: Address,
        id: BytesN<32>,
        commitment: BytesN<32>,
        expires_at: u64,
    ) -> Result<(), Error> {
        owner.require_auth();
        if commitment == BytesN::from_array(&env, &[0u8; 32]) {
            return Err(Error::InvalidCommitment);
        }
        let now = env.ledger().timestamp();
        if expires_at <= now {
            return Err(Error::ExpiryInPast);
        }
        let max: u64 = env
            .storage()
            .instance()
            .get(&DataKey::MaxLifetime)
            .unwrap_or(0);
        if expires_at - now > max {
            return Err(Error::LifetimeTooLong);
        }
        let key = DataKey::Grant(id.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::DuplicateId);
        }
        env.storage().persistent().set(
            &key,
            &Grant {
                owner: owner.clone(),
                commitment: commitment.clone(),
                expires_at,
                revoked: false,
            },
        );
        Self::extend(&env, &key, expires_at - now);
        Granted {
            id,
            owner,
            commitment,
            expires_at,
        }
        .publish(&env);
        Ok(())
    }

    /// Read a grant with its derived status. Does not write or extend TTL.
    pub fn get(env: Env, id: BytesN<32>) -> Result<GrantView, Error> {
        let g = Self::load(&env, &id)?;
        let status = g.status_at(env.ledger().timestamp());
        Ok(GrantView {
            owner: g.owner,
            commitment: g.commitment,
            expires_at: g.expires_at,
            revoked: g.revoked,
            status,
        })
    }

    /// Revoke a grant. Requires the stored owner's authorization. Idempotent.
    pub fn revoke(env: Env, owner: Address, id: BytesN<32>) -> Result<(), Error> {
        owner.require_auth();
        let key = DataKey::Grant(id.clone());
        let mut g = Self::load(&env, &id)?;
        if g.owner != owner {
            return Err(Error::NotOwner);
        }
        if g.revoked {
            return Ok(());
        }
        g.revoked = true;
        env.storage().persistent().set(&key, &g);
        let now = env.ledger().timestamp();
        Self::extend(&env, &key, g.expires_at.saturating_sub(now));
        Revoked { id, owner }.publish(&env);
        Ok(())
    }

    /// Anyone may pay to keep a grant record alive until its expiry (plus a margin).
    pub fn bump(env: Env, id: BytesN<32>) -> Result<(), Error> {
        let g = Self::load(&env, &id)?;
        let now = env.ledger().timestamp();
        Self::extend(&env, &DataKey::Grant(id), g.expires_at.saturating_sub(now));
        Ok(())
    }

    /// The configured maximum grant lifetime in seconds.
    pub fn max_lifetime(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::MaxLifetime)
            .unwrap_or(0)
    }
}

impl Keyhole {
    fn load(env: &Env, id: &BytesN<32>) -> Result<Grant, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Grant(id.clone()))
            .ok_or(Error::NotFound)
    }

    /// Extend the grant TTL to cover `secs_remaining` plus a margin, clamped to the
    /// network maximum, and keep the contract instance and code alive.
    fn extend(env: &Env, key: &DataKey, secs_remaining: u64) {
        let max_ttl = env.storage().max_ttl();
        let ledgers = secs_remaining.div_ceil(ASSUMED_LEDGER_SECS);
        let target = u32::try_from(ledgers)
            .unwrap_or(u32::MAX)
            .saturating_add(TTL_MARGIN_LEDGERS)
            .min(max_ttl);
        env.storage().persistent().extend_ttl(key, target, target);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_TTL_THRESHOLD, INSTANCE_TTL_EXTEND_TO);
    }
}
