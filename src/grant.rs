//! Grant types, errors and pure status logic.

use soroban_sdk::{contracterror, contracttype, Address, BytesN};

/// Public lifecycle state of a grant.
///
/// `Revoked` takes precedence: a revoked grant stays revoked after its expiry.
/// Encoded on the wire as a one-element vector holding the variant name as a
/// `Symbol`, for example `Vec[Symbol("Active")]`.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Active,
    Expired,
    Revoked,
}

/// Stored grant record. Contains only public metadata.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grant {
    pub owner: Address,
    pub commitment: BytesN<32>,
    pub expires_at: u64,
    pub revoked: bool,
}

/// Grant plus its derived status, returned by `get`.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrantView {
    pub owner: Address,
    pub commitment: BytesN<32>,
    pub expires_at: u64,
    pub revoked: bool,
    pub status: Status,
}

/// Storage keys. Instance holds configuration; persistent holds grants.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    MaxLifetime,
    Grant(BytesN<32>),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// The grant ID is already registered.
    DuplicateId = 1,
    /// The commitment is invalid (all zero bytes).
    InvalidCommitment = 2,
    /// Expiry is at or before the current ledger time.
    ExpiryInPast = 3,
    /// Expiry is further away than the configured maximum lifetime.
    LifetimeTooLong = 4,
    /// No grant was ever registered with this ID. An archived grant is not
    /// reported this way: the network restores it when it is touched.
    NotFound = 5,
    /// The caller is not the stored owner of the grant.
    NotOwner = 6,
    /// The configured maximum lifetime is zero.
    InvalidConfig = 7,
}

impl Grant {
    /// Derive the status at ledger time `now` (seconds). Expired at `now >= expires_at`.
    pub fn status_at(&self, now: u64) -> Status {
        if self.revoked {
            Status::Revoked
        } else if now >= self.expires_at {
            Status::Expired
        } else {
            Status::Active
        }
    }
}
