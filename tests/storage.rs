mod common;
use common::*;
use keyhole_contract::{Error, Status};
use soroban_sdk::testutils::storage::{Instance, Persistent};
use soroban_sdk::testutils::Ledger;

fn ttl_of(env: &soroban_sdk::Env, contract: &soroban_sdk::Address, id: u8) -> u32 {
    env.as_contract(contract, || {
        env.storage()
            .persistent()
            .get_ttl(&keyhole_contract::DataKey::Grant(b32(env, id)))
    })
}

#[test]
fn ttl_covers_full_supported_lifetime() {
    let (env, c) = setup();
    let o = addr(&env);
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + MAX_LIFETIME));
    let ttl = ttl_of(&env, &c.address, 1);
    let max = env.storage().max_ttl();
    // 365 days at 4 s per ledger is more ledgers than the maximum TTL, so it is clamped.
    assert_eq!(ttl, max);
}

#[test]
fn short_grant_ttl_covers_expiry_with_margin() {
    let (env, c) = setup();
    let o = addr(&env);
    // 100 000 s at 4 s per ledger is 25 000 ledgers, plus the 17 280 margin.
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + 100_000));
    assert_eq!(ttl_of(&env, &c.address, 1), 25_000 + 17_280);
}

#[test]
fn grant_extends_the_contract_instance() {
    let (env, c) = setup();
    let o = addr(&env);
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + 100));
    let ttl = env.as_contract(&c.address, || env.storage().instance().get_ttl());
    assert_eq!(ttl, 31 * 17_280);
}

#[test]
fn grant_readable_while_live_then_expired_status() {
    let (env, c) = setup();
    let o = addr(&env);
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + 1000));
    // Advance ledgers and time together to near expiry; entry must still be live.
    env.ledger().with_mut(|l| {
        l.sequence_number += 900;
        l.timestamp = T0 + 999;
    });
    assert_eq!(c.get(&b32(&env, 1)).status, Status::Active);
    env.ledger().with_mut(|l| {
        l.sequence_number += 2;
        l.timestamp = T0 + 1001;
    });
    assert_eq!(c.get(&b32(&env, 1)).status, Status::Expired);
}

/// The test host emulates the automatic restoration of Protocol 23 (CAP-0066):
/// an archived record keeps its contents, still blocks its ID and can be revoked.
#[test]
fn archived_grant_is_restored_with_its_state() {
    let (env, c) = setup();
    let o = addr(&env);
    let id = b32(&env, 1);
    c.grant(&o, &id, &b32(&env, 9), &(T0 + 100_000));
    let ttl = ttl_of(&env, &c.address, 1);
    // Ledgers pass faster than assumed: the TTL lapses while the grant is active.
    env.ledger().with_mut(|l| {
        l.sequence_number += ttl + 1;
        l.timestamp = T0 + 99_999;
    });
    let view = c.get(&id);
    assert_eq!(view.owner, o);
    assert_eq!(view.commitment, b32(&env, 9));
    assert_eq!(view.status, Status::Active);
    // The read restored an archived entry, so it wrote to the ledger.
    assert!(env.cost_estimate().resources().write_entries > 0);

    env.ledger().with_mut(|l| l.sequence_number += ttl + 1);
    assert_eq!(
        c.try_grant(&addr(&env), &id, &b32(&env, 8), &(T0 + 200_000))
            .unwrap_err()
            .unwrap(),
        Error::DuplicateId
    );
    env.ledger().with_mut(|l| l.sequence_number += ttl + 1);
    c.revoke(&o, &id);
    assert_eq!(c.get(&id).status, Status::Revoked);
}

#[test]
fn bump_extends_ttl_for_anyone() {
    let (env, c) = setup();
    let o = addr(&env);
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + 100_000));
    env.ledger().with_mut(|l| l.sequence_number += 50_000);
    let before = ttl_of(&env, &c.address, 1);
    c.bump(&b32(&env, 1));
    assert!(ttl_of(&env, &c.address, 1) > before);
}
