#![allow(dead_code)]
use keyhole_contract::{Keyhole, KeyholeClient};
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{Address, BytesN, Env};

pub const MAX_LIFETIME: u64 = 365 * 24 * 3600;
pub const T0: u64 = 1_700_000_000;

pub fn setup() -> (Env, KeyholeClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(T0);
    let id = env.register(Keyhole, (MAX_LIFETIME,));
    let client = KeyholeClient::new(&env, &id);
    (env, client)
}

pub fn addr(env: &Env) -> Address {
    Address::generate(env)
}

pub fn b32(env: &Env, byte: u8) -> BytesN<32> {
    BytesN::from_array(env, &[byte; 32])
}

pub fn set_time(env: &Env, ts: u64) {
    env.ledger().set_timestamp(ts);
}
