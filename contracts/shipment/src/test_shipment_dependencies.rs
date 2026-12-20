//! Tests for issue #1370: `add_shipment_dependency` ownership, self-dependency,
//! cycle detection (direct and indirect), the `InTransit` gate, and the
//! observability added alongside — the `shipment_dependency_added` event and
//! the `get_shipment_prerequisites` getter.
//!
//! Before this test file, nothing in the crate called `add_shipment_dependency`
//! at all, so none of its ownership checks, cycle detection, or the
//! `update_status` gate were exercised by any test.

#![cfg(test)]

use super::test_helpers::*;

fn new_company_shipment(
    env: &Env,
    client: &NavinShipmentClient<'static>,
    admin: &Address,
    company: &Address,
    carrier: &Address,
    seed: u8,
) -> u64 {
    let receiver = Address::generate(env);
    let data_hash = BytesN::from_array(env, &[seed; 32]);
    let deadline = env.ledger().timestamp() + 86_400;
    client.create_shipment(
        company,
        &receiver,
        carrier,
        &data_hash,
        &soroban_sdk::Vec::new(env),
        &deadline,
    )
}

#[test]
fn test_add_dependency_rejects_self_dependency() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let company = Address::generate(&env);
    let carrier = Address::generate(&env);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let id = new_company_shipment(&env, &client, &admin, &company, &carrier, 1);

    let result = client.try_add_shipment_dependency(&company, &id, &id);
    assert_eq!(result, Err(Ok(NavinError::CircularDependency)));
}

#[test]
fn test_add_dependency_rejects_non_owned_dependent() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let company_a = Address::generate(&env);
    let company_b = Address::generate(&env);
    let carrier = Address::generate(&env);
    client.add_company(&admin, &company_a);
    client.add_company(&admin, &company_b);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &company_a, &carrier);
    crate::test_utils::allow_carrier(&client, &company_b, &carrier);

    let dependent = new_company_shipment(&env, &client, &admin, &company_a, &carrier, 2);
    let prereq = new_company_shipment(&env, &client, &admin, &company_b, &carrier, 3);

    // company_b does not own `dependent`, so it cannot chain it behind its own shipment.
    let result = client.try_add_shipment_dependency(&company_b, &dependent, &prereq);
    assert_eq!(result, Err(Ok(NavinError::Unauthorized)));
}

#[test]
fn test_add_dependency_rejects_non_owned_prereq() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let company_a = Address::generate(&env);
    let company_b = Address::generate(&env);
    let carrier = Address::generate(&env);
    client.add_company(&admin, &company_a);
    client.add_company(&admin, &company_b);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &company_a, &carrier);
    crate::test_utils::allow_carrier(&client, &company_b, &carrier);

    let dependent = new_company_shipment(&env, &client, &admin, &company_a, &carrier, 4);
    let prereq = new_company_shipment(&env, &client, &admin, &company_b, &carrier, 5);

    // company_a owns `dependent` but not `prereq` — chaining behind a
    // stranger's shipment would leak that shipment's delivery state.
    let result = client.try_add_shipment_dependency(&company_a, &dependent, &prereq);
    assert_eq!(result, Err(Ok(NavinError::Unauthorized)));
}

#[test]
fn test_add_dependency_rejects_direct_cycle() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let company = Address::generate(&env);
    let carrier = Address::generate(&env);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let a = new_company_shipment(&env, &client, &admin, &company, &carrier, 6);
    let b = new_company_shipment(&env, &client, &admin, &company, &carrier, 7);

    client.add_shipment_dependency(&company, &a, &b);

    // b -> a would close a direct cycle: a depends on b, b depends on a.
    let result = client.try_add_shipment_dependency(&company, &b, &a);
    assert_eq!(result, Err(Ok(NavinError::CircularDependency)));
}

#[test]
fn test_add_dependency_rejects_indirect_cycle() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let company = Address::generate(&env);
    let carrier = Address::generate(&env);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let a = new_company_shipment(&env, &client, &admin, &company, &carrier, 8);
    let b = new_company_shipment(&env, &client, &admin, &company, &carrier, 9);
    let c = new_company_shipment(&env, &client, &admin, &company, &carrier, 10);

    // Chain: a depends on b, b depends on c.
    client.add_shipment_dependency(&company, &a, &b);
    client.add_shipment_dependency(&company, &b, &c);

    // c -> a would close an indirect cycle through b.
    let result = client.try_add_shipment_dependency(&company, &c, &a);
    assert_eq!(result, Err(Ok(NavinError::CircularDependency)));
}

#[test]
fn test_add_dependency_succeeds_emits_event_and_getter_returns_it() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let company = Address::generate(&env);
    let carrier = Address::generate(&env);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let dependent = new_company_shipment(&env, &client, &admin, &company, &carrier, 11);
    let prereq = new_company_shipment(&env, &client, &admin, &company, &carrier, 12);

    assert_eq!(
        client.get_shipment_prerequisites(&dependent).len(),
        0,
        "no prerequisites before add_shipment_dependency is called"
    );

    client.add_shipment_dependency(&company, &dependent, &prereq);

    // Check events() right after the call that emits it — env.events().all()
    // only reflects the most recent top-level invocation, so a later call
    // (even a read-only getter) would otherwise wipe out this assertion.
    use soroban_sdk::testutils::Events as _;
    let mut found = false;
    for (_contract, topics, _data) in env.events().all().into_iter() {
        if let Some(sym) = topics.get(0).and_then(|v| Symbol::try_from_val(&env, &v).ok()) {
            if sym == Symbol::new(&env, crate::event_topics::SHIPMENT_DEPENDENCY_ADDED) {
                found = true;
                break;
            }
        }
    }
    assert!(found, "shipment_dependency_added event must be emitted");

    let prereqs = client.get_shipment_prerequisites(&dependent);
    assert_eq!(prereqs.len(), 1);
    assert_eq!(prereqs.get(0).unwrap(), prereq);
}

#[test]
fn test_get_shipment_prerequisites_rejects_unknown_shipment() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let result = client.try_get_shipment_prerequisites(&9999u64);
    assert_eq!(result, Err(Ok(NavinError::ShipmentNotFound)));
}

#[test]
fn test_intransit_gate_blocks_until_prereq_delivered() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let company = Address::generate(&env);
    let carrier = Address::generate(&env);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let dependent = new_company_shipment(&env, &client, &admin, &company, &carrier, 13);
    let prereq = new_company_shipment(&env, &client, &admin, &company, &carrier, 14);
    client.add_shipment_dependency(&company, &dependent, &prereq);

    // The prerequisite hasn't delivered yet — dependent can't go InTransit.
    crate::test_utils::advance_past_rate_limit(&env);
    let data_hash = BytesN::from_array(&env, &[0x20u8; 32]);
    let result = client.try_update_status(
        &carrier,
        &dependent,
        &crate::types::ShipmentStatus::InTransit,
        &data_hash,
    );
    assert_eq!(result, Err(Ok(NavinError::DependenciesNotMet)));
    assert_eq!(
        client.get_shipment(&dependent).status,
        crate::types::ShipmentStatus::Created,
        "a blocked update_status call must not change the dependent's status"
    );
}

#[test]
fn test_intransit_gate_allows_once_prereq_delivered() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let company = Address::generate(&env);
    let carrier = Address::generate(&env);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let receiver = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[0x21u8; 32]);
    let dependent_data_hash = BytesN::from_array(&env, &[0x22u8; 32]);
    let deadline = env.ledger().timestamp() + 86_400;

    let prereq = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    let dependent = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &dependent_data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    client.add_shipment_dependency(&company, &dependent, &prereq);

    crate::test_utils::advance_past_rate_limit(&env);
    client.update_status(
        &carrier,
        &prereq,
        &crate::types::ShipmentStatus::InTransit,
        &data_hash,
    );
    client.confirm_delivery(&receiver, &prereq, &data_hash);
    assert_eq!(
        client.get_shipment(&prereq).status,
        crate::types::ShipmentStatus::Delivered
    );

    // Now the dependent shipment may advance to InTransit.
    crate::test_utils::advance_past_rate_limit(&env);
    client.update_status(
        &carrier,
        &dependent,
        &crate::types::ShipmentStatus::InTransit,
        &data_hash,
    );
    assert_eq!(
        client.get_shipment(&dependent).status,
        crate::types::ShipmentStatus::InTransit
    );
}

