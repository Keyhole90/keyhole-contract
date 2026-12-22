//! Status events. They carry only public metadata: no scope, records or keys.

use soroban_sdk::{contractevent, Address, BytesN};

/// Emitted when a grant is registered.
#[contractevent(topics = ["granted"])]
pub struct Granted {
    #[topic]
    pub id: BytesN<32>,
    #[topic]
    pub owner: Address,
    pub commitment: BytesN<32>,
    pub expires_at: u64,
}

/// Emitted the first time a grant is revoked.
#[contractevent(topics = ["revoked"])]
pub struct Revoked {
    #[topic]
    pub id: BytesN<32>,
    #[topic]
    pub owner: Address,
}
