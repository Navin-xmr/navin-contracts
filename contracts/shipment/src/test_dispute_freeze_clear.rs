#![cfg(test)]

use super::test_helpers::*;
use crate::types::{AdminAction, DisputeResolution, EscrowFreezeReason, ShipmentStatus};
use soroban_sdk::{vec, Address, BytesN, Vec};

fn setup_disputed_shipment(
    env: &soroban_sdk::Env,
    client: &crate::NavinShipmentClient<'_>,
    admin: &Address,
) -> (u64, Address, Address) {
    let company = Address::generate(env);
    let carrier = Address::generate(env);
    let receiver = Address::generate(env);
    let hash = BytesN::from_array(env, &[7u8; 32]);
    let deadline = env.ledger().timestamp() + 86_400;

    client.add_company(admin, &company);
    client.add_carrier(admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &hash,
        &Vec::new(env),
        &deadline,
    );

    // No escrow deposit needed: freeze reason must clear on resolution regardless.

    client.update_status(
        &carrier,
        &id,
        &ShipmentStatus::InTransit,
        &BytesN::from_array(env, &[2u8; 32]),
    );
    client.raise_dispute(&company, &id, &BytesN::from_array(env, &[8u8; 32]));

    assert_eq!(
        client.get_escrow_freeze_reason(&id),
        Some(EscrowFreezeReason::DisputeRaised)
    );
    (id, company, carrier)
}

#[test]
fn test_resolve_dispute_clears_freeze_reason_for_all_resolutions() {
    for resolution in [
        DisputeResolution::ReleaseToCarrier,
        DisputeResolution::RefundToCompany,
        DisputeResolution::PartialRefund,
    ] {
        let (env, client, admin, _token) = setup_initialized_shipment_env();
        let (id, _company, _carrier) = setup_disputed_shipment(&env, &client, &admin);

        client.resolve_dispute(
            &admin,
            &id,
            &resolution,
            &BytesN::from_array(&env, &[9u8; 32]),
        );

        assert_eq!(client.get_escrow_freeze_reason(&id), None);
    }
}

#[test]
fn test_force_cancel_clears_freeze_reason() {
    let (env, client, admin, _token) = setup_initialized_shipment_env();
    let (id, _company, _carrier) = setup_disputed_shipment(&env, &client, &admin);

    client.force_cancel_shipment(&admin, &id, &BytesN::from_array(&env, &[5u8; 32]));
    assert_eq!(client.get_escrow_freeze_reason(&id), None);
    assert_eq!(client.get_shipment_status(&id), ShipmentStatus::Cancelled);
}

#[test]
fn test_multisig_force_refund_clears_freeze_reason() {
    let (env, client, admin, _token) = setup_initialized_shipment_env();
    let (id, _company, _carrier) = setup_disputed_shipment(&env, &client, &admin);

    let admin2 = Address::generate(&env);
    let admins = vec![&env, admin.clone(), admin2.clone()];
    client.init_multisig(&admin, &admins, &2u32);

    let proposal_id = client.propose_action(
        &admin,
        &AdminAction::ForceRefund(id, BytesN::from_array(&env, &[6u8; 32])),
    );
    client.approve_action(&admin2, &proposal_id); // reaches threshold and auto-executes

    assert_eq!(client.get_escrow_freeze_reason(&id), None);
    assert_eq!(client.get_shipment_status(&id), ShipmentStatus::Cancelled);
}
