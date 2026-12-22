mod common;
use common::*;
use keyhole_contract::{Error, Granted, Revoked, Status};
use soroban_sdk::testutils::{
    Address as _, AuthorizedFunction, Events, Ledger as _, MockAuth, MockAuthInvoke,
};
use soroban_sdk::{vec, Address, Env, Event, IntoVal, Symbol, Val, Vec};

#[test]
fn grant_get_active() {
    let (env, c) = setup();
    let owner = addr(&env);
    c.grant(&owner, &b32(&env, 1), &b32(&env, 9), &(T0 + 100));
    let v = c.get(&b32(&env, 1));
    assert_eq!(v.owner, owner);
    assert_eq!(v.commitment, b32(&env, 9));
    assert_eq!(v.expires_at, T0 + 100);
    assert!(!v.revoked);
    assert_eq!(v.status, Status::Active);
}

#[test]
fn grant_requires_real_owner_auth() {
    let env = Env::default();
    env.ledger().set_timestamp(T0);
    let id = env.register(keyhole_contract::Keyhole, (MAX_LIFETIME,));
    let c = keyhole_contract::KeyholeClient::new(&env, &id);
    let owner = Address::generate(&env);
    // No auth mocked: the call must fail.
    assert!(c
        .try_grant(&owner, &b32(&env, 1), &b32(&env, 9), &(T0 + 100))
        .is_err());
    env.mock_all_auths();
    c.grant(&owner, &b32(&env, 1), &b32(&env, 9), &(T0 + 100));
    let auths = env.auths();
    assert_eq!(auths.len(), 1);
    assert_eq!(auths[0].0, owner);
    match &auths[0].1.function {
        AuthorizedFunction::Contract((addr, f, _)) => {
            assert_eq!(addr, &id);
            assert_eq!(*f, Symbol::new(&env, "grant"));
        }
        _ => panic!("unexpected auth"),
    }
}

#[test]
fn duplicate_id_rejected() {
    let (env, c) = setup();
    let owner = addr(&env);
    c.grant(&owner, &b32(&env, 1), &b32(&env, 9), &(T0 + 100));
    let other = addr(&env);
    assert_eq!(
        c.try_grant(&other, &b32(&env, 1), &b32(&env, 8), &(T0 + 50))
            .unwrap_err()
            .unwrap(),
        Error::DuplicateId
    );
}

#[test]
fn invalid_inputs_rejected() {
    let (env, c) = setup();
    let o = addr(&env);
    let zero = b32(&env, 0);
    assert_eq!(
        c.try_grant(&o, &b32(&env, 1), &zero, &(T0 + 5))
            .unwrap_err()
            .unwrap(),
        Error::InvalidCommitment
    );
    assert_eq!(
        c.try_grant(&o, &b32(&env, 1), &b32(&env, 2), &T0)
            .unwrap_err()
            .unwrap(),
        Error::ExpiryInPast
    );
    assert_eq!(
        c.try_grant(&o, &b32(&env, 1), &b32(&env, 2), &(T0 - 1))
            .unwrap_err()
            .unwrap(),
        Error::ExpiryInPast
    );
    assert_eq!(
        c.try_grant(&o, &b32(&env, 1), &b32(&env, 2), &(T0 + MAX_LIFETIME + 1))
            .unwrap_err()
            .unwrap(),
        Error::LifetimeTooLong
    );
    // Exactly the maximum is allowed.
    c.grant(&o, &b32(&env, 1), &b32(&env, 2), &(T0 + MAX_LIFETIME));
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")]
fn constructor_rejects_zero_lifetime() {
    let env = Env::default();
    env.register(keyhole_contract::Keyhole, (0u64,));
}

#[test]
fn exact_expiry_boundary() {
    let (env, c) = setup();
    let o = addr(&env);
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + 100));
    set_time(&env, T0 + 99);
    assert_eq!(c.get(&b32(&env, 1)).status, Status::Active);
    set_time(&env, T0 + 100);
    assert_eq!(c.get(&b32(&env, 1)).status, Status::Expired);
    set_time(&env, T0 + 101);
    assert_eq!(c.get(&b32(&env, 1)).status, Status::Expired);
}

#[test]
fn revoke_by_owner_and_idempotent() {
    let (env, c) = setup();
    let o = addr(&env);
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + 100));
    c.revoke(&o, &b32(&env, 1));
    assert_eq!(c.get(&b32(&env, 1)).status, Status::Revoked);
    c.revoke(&o, &b32(&env, 1));
    assert!(c.get(&b32(&env, 1)).revoked);
}

#[test]
fn revoked_stays_revoked_after_expiry() {
    let (env, c) = setup();
    let o = addr(&env);
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + 100));
    c.revoke(&o, &b32(&env, 1));
    set_time(&env, T0 + 500);
    assert_eq!(c.get(&b32(&env, 1)).status, Status::Revoked);
}

#[test]
fn revoke_by_non_owner_rejected() {
    let (env, c) = setup();
    let o = addr(&env);
    let attacker = addr(&env);
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + 100));
    assert_eq!(
        c.try_revoke(&attacker, &b32(&env, 1)).unwrap_err().unwrap(),
        Error::NotOwner
    );
    assert_eq!(c.get(&b32(&env, 1)).status, Status::Active);
}

#[test]
fn revoke_without_authorization_fails() {
    let (env, c) = setup();
    let o = addr(&env);
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + 100));
    // Drop the blanket mock: no authorization entry is supplied at all.
    env.set_auths(&[]);
    assert!(c.try_revoke(&o, &b32(&env, 1)).is_err());
    assert_eq!(c.get(&b32(&env, 1)).status, Status::Active);
}

#[test]
fn another_signer_cannot_revoke_for_the_owner() {
    let (env, c) = setup();
    let o = addr(&env);
    let attacker = addr(&env);
    let id = b32(&env, 1);
    c.grant(&o, &id, &b32(&env, 9), &(T0 + 100));
    // Only the attacker signs, while naming the real owner as `owner`.
    let result = c
        .mock_auths(&[MockAuth {
            address: &attacker,
            invoke: &MockAuthInvoke {
                contract: &c.address,
                fn_name: "revoke",
                args: (o.clone(), id.clone()).into_val(&env),
                sub_invokes: &[],
            },
        }])
        .try_revoke(&o, &id);
    assert!(result.is_err());
    assert_eq!(c.get(&id).status, Status::Active);
}

#[test]
fn revoke_records_owner_authorization() {
    let (env, c) = setup();
    let o = addr(&env);
    c.grant(&o, &b32(&env, 1), &b32(&env, 9), &(T0 + 100));
    c.revoke(&o, &b32(&env, 1));
    assert_eq!(env.auths()[0].0, o);
}

#[test]
fn unknown_grant_not_found() {
    let (env, c) = setup();
    assert_eq!(
        c.try_get(&b32(&env, 7)).unwrap_err().unwrap(),
        Error::NotFound
    );
    assert_eq!(
        c.try_revoke(&addr(&env), &b32(&env, 7))
            .unwrap_err()
            .unwrap(),
        Error::NotFound
    );
}

#[test]
fn events_carry_only_public_metadata() {
    let (env, c) = setup();
    let o = addr(&env);
    let id = b32(&env, 1);
    c.grant(&o, &id, &b32(&env, 9), &(T0 + 100));
    let granted = Granted {
        id: id.clone(),
        owner: o.clone(),
        commitment: b32(&env, 9),
        expires_at: T0 + 100,
    };
    assert_eq!(env.events().all(), [granted.to_xdr(&env, &c.address)]);

    c.revoke(&o, &id);
    let revoked = Revoked {
        id: id.clone(),
        owner: o.clone(),
    };
    assert_eq!(env.events().all(), [revoked.to_xdr(&env, &c.address)]);

    // A repeated revoke changes nothing and emits nothing.
    c.revoke(&o, &id);
    assert!(env.events().all().events().is_empty());
}

/// Clients decode `status` from the raw value, so its encoding must stay stable.
#[test]
fn status_wire_encoding_is_a_symbol_vector() {
    let env = Env::default();
    for (status, name) in [
        (Status::Active, "Active"),
        (Status::Expired, "Expired"),
        (Status::Revoked, "Revoked"),
    ] {
        let raw: Val = status.into_val(&env);
        let decoded: Vec<Symbol> = raw.into_val(&env);
        assert_eq!(decoded, vec![&env, Symbol::new(&env, name)]);
    }
}
