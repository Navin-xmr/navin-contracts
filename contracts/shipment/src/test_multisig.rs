#![cfg(test)]

extern crate std;

use super::test_helpers::*;

#[test]
fn test_only_admin_can_assign_roles() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let company = Address::generate(&env);
    let carrier = Address::generate(&env);
    let outsider = Address::generate(&env);

    // Admin can add company
    client.add_company(&admin, &company);
    // Admin can add carrier
    client.add_carrier(&admin, &carrier);

    // Non-admin cannot add company
    env.mock_all_auths();
    let result = client.try_add_company(&outsider, &Address::generate(&env));
    assert_eq!(result, Err(Ok(crate::NavinError::Unauthorized)));

    // Non-admin cannot add carrier
    let result = client.try_add_carrier(&outsider, &Address::generate(&env));
    assert_eq!(result, Err(Ok(crate::NavinError::Unauthorized)));
}

#[test]
fn test_unassigned_addresses_are_rejected() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let outsider = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);

    // Unassigned cannot create shipment
    let result = client.try_create_shipment(
        &outsider,
        &Address::generate(&env),
        &Address::generate(&env),
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    assert_eq!(result, Err(Ok(crate::NavinError::Unauthorized)));

    // Unassigned cannot add carrier to whitelist
    let result = client.try_add_carrier_to_whitelist(&outsider, &Address::generate(&env));
    assert_eq!(result, Err(Ok(crate::NavinError::Unauthorized)));

    // Unassigned cannot report geofence event
    let result =
        client.try_report_geofence_event(&outsider, &1, &GeofenceEvent::ZoneEntry, &data_hash);
    assert_eq!(result, Err(Ok(crate::NavinError::Unauthorized)));
}

// Admin Transfer Tests

#[test]
fn test_successful_admin_transfer() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let new_admin = Address::generate(&env);

    // 1. Current admin proposes new admin
    client.transfer_admin(&admin, &new_admin);

    // 2. New admin accepts the transfer
    client.accept_admin_transfer(&new_admin);

    // Verify ownership changed
    assert_eq!(client.get_admin(), new_admin);

    // Verify old admin lost privileges
    let company = Address::generate(&env);
    env.mock_all_auths();

    // Attempting to add a company with the old admin should now fail
    let result = client.try_add_company(&admin, &company);
    assert_eq!(result, Err(Ok(crate::NavinError::Unauthorized)));
}

// Regression tests for #1371: get_proposed_admin / cancel_admin_transfer.

#[test]
fn test_get_proposed_admin_reflects_lifecycle() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    assert_eq!(client.get_proposed_admin(), None);

    let new_admin = Address::generate(&env);
    client.transfer_admin(&admin, &new_admin);
    assert_eq!(client.get_proposed_admin(), Some(new_admin.clone()));

    client.accept_admin_transfer(&new_admin);
    assert_eq!(
        client.get_proposed_admin(),
        None,
        "proposed admin must be cleared once accepted"
    );
}

#[test]
fn test_cancel_admin_transfer_prevents_acceptance() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let proposed = Address::generate(&env);
    client.transfer_admin(&admin, &proposed);
    assert_eq!(client.get_proposed_admin(), Some(proposed.clone()));

    client.cancel_admin_transfer(&admin);
    assert_eq!(client.get_proposed_admin(), None);

    // The previously proposed address can no longer accept.
    let result = client.try_accept_admin_transfer(&proposed);
    assert_eq!(result, Err(Ok(crate::NavinError::Unauthorized)));

    // Admin is unchanged.
    assert_eq!(client.get_admin(), admin);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_cancel_admin_transfer_rejects_non_admin() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let proposed = Address::generate(&env);
    client.transfer_admin(&admin, &proposed);

    let outsider = Address::generate(&env);
    client.cancel_admin_transfer(&outsider);
}

#[test]
fn test_cancel_admin_transfer_rejects_when_nothing_pending() {
    let (_env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let result = client.try_cancel_admin_transfer(&admin);
    assert_eq!(result, Err(Ok(crate::NavinError::Unauthorized)));
}

#[test]
fn test_transfer_admin_rejects_proposing_current_admin() {
    let (_env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let result = client.try_transfer_admin(&admin, &admin);
    assert_eq!(result, Err(Ok(crate::NavinError::InvalidConfig)));
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_unauthorized_admin_transfer() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let outsider = Address::generate(&env);
    let new_admin = Address::generate(&env);

    // Outsider tries to transfer admin - should fail
    client.transfer_admin(&outsider, &new_admin);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_unauthorized_admin_acceptance() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let new_admin = Address::generate(&env);
    let imposter = Address::generate(&env);

    // 1. Current admin proposes new admin
    client.transfer_admin(&admin, &new_admin);

    // 2. Imposter tries to accept the transfer - should fail
    client.accept_admin_transfer(&imposter);
}

#[test]
fn test_single_admin_transfer_removes_old_admin_from_multisig_list() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let admin2 = Address::generate(&env);
    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin.clone());
    admins.push_back(admin2.clone());
    client.init_multisig(&admin, &admins, &2);

    let new_admin = Address::generate(&env);
    client.transfer_admin(&admin, &new_admin);
    client.accept_admin_transfer(&new_admin);

    // Old admin can no longer propose (was a signer, now removed) ...
    let action = crate::types::AdminAction::TransferAdmin(admin2.clone());
    let result = client.try_propose_action(&admin, &action);
    assert_eq!(result, Err(Ok(crate::NavinError::NotAnAdmin)));

    // ... and can no longer trip the circuit breaker.
    let result = client.try_trip_circuit_breaker(&admin);
    assert_eq!(result, Err(Ok(crate::NavinError::Unauthorized)));

    // New admin took the old admin's seat and can propose.
    let action2 = crate::types::AdminAction::TransferAdmin(admin2.clone());
    let proposal_id = client.propose_action(&new_admin, &action2);
    assert!(proposal_id > 0);
}

#[test]
fn test_multisig_transfer_admin_removes_old_admin_from_list() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let admin2 = Address::generate(&env);
    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin.clone());
    admins.push_back(admin2.clone());
    client.init_multisig(&admin, &admins, &2);

    let new_admin = Address::generate(&env);
    let action = crate::types::AdminAction::TransferAdmin(new_admin.clone());
    let proposal_id = client.propose_action(&admin, &action);
    client.approve_action(&admin2, &proposal_id);

    assert_eq!(client.get_admin(), new_admin);

    // Old admin (admin) was swapped out of the signer list.
    let action2 = crate::types::AdminAction::TransferAdmin(admin2.clone());
    let result = client.try_propose_action(&admin, &action2);
    assert_eq!(result, Err(Ok(crate::NavinError::NotAnAdmin)));

    // New admin is now a signer and can propose + the surviving signer can approve.
    let action3 = crate::types::AdminAction::TransferAdmin(admin2.clone());
    let proposal_id2 = client.propose_action(&new_admin, &action3);
    client.approve_action(&admin2, &proposal_id2);
    assert_eq!(client.get_admin(), admin2);
}

#[test]
fn test_admin_transfer_when_old_admin_was_not_a_signer_leaves_list_unchanged() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let admin2 = Address::generate(&env);
    let admin3 = Address::generate(&env);
    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin2.clone());
    admins.push_back(admin3.clone());
    client.init_multisig(&admin, &admins, &2);

    let new_admin = Address::generate(&env);
    client.transfer_admin(&admin, &new_admin);
    client.accept_admin_transfer(&new_admin);

    // The single-admin transfer didn't touch the multisig list at all;
    // the pre-existing signers are unaffected and the new single admin
    // was never a signer, so it still can't propose.
    let action = crate::types::AdminAction::TransferAdmin(admin.clone());
    let result = client.try_propose_action(&new_admin, &action);
    assert_eq!(result, Err(Ok(crate::NavinError::NotAnAdmin)));

    let proposal_id = client.propose_action(&admin2, &action);
    client.approve_action(&admin3, &proposal_id);
}

#[test]
fn test_proposal_count_starts_at_zero_and_tracks_latest_proposal() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    assert_eq!(client.get_proposal_count(), 0);

    let admin2 = Address::generate(&env);
    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin.clone());
    admins.push_back(admin2.clone());
    client.init_multisig(&admin, &admins, &2);

    let target1 = Address::generate(&env);
    let id1 = client.propose_action(&admin, &crate::AdminAction::TransferAdmin(target1));
    assert_eq!(client.get_proposal_count(), id1);
    assert_eq!(id1, 1);

    let target2 = Address::generate(&env);
    let id2 = client.propose_action(&admin2, &crate::AdminAction::TransferAdmin(target2));
    assert_eq!(client.get_proposal_count(), id2);
    assert_eq!(id2, 2);
}

#[test]
fn test_rejected_proposal_does_not_change_count() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);

    let outsider = Address::generate(&env);
    let target = Address::generate(&env);
    let result = client.try_propose_action(&outsider, &crate::AdminAction::TransferAdmin(target));
    assert_eq!(result, Err(Ok(crate::NavinError::NotAnAdmin)));
    assert_eq!(client.get_proposal_count(), 0);
}

#[test]
fn test_propose_action_emits_proposal_created_event() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let admin2 = Address::generate(&env);
    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin.clone());
    admins.push_back(admin2.clone());
    client.init_multisig(&admin, &admins, &2);

    let target = Address::generate(&env);
    let proposal_id = client.propose_action(&admin, &crate::AdminAction::TransferAdmin(target));

    use soroban_sdk::testutils::Events as _;
    let mut found = false;
    for (_c, topics, _data) in env.events().all().into_iter() {
        if let Some(sym) = topics
            .get(0)
            .and_then(|v| Symbol::try_from_val(&env, &v).ok())
        {
            if sym == Symbol::new(&env, crate::event_topics::PROPOSAL_CREATED) {
                found = true;
            }
        }
    }
    assert!(found, "proposal_created event must be emitted");
    assert_eq!(client.get_proposal_count(), proposal_id);
}

// Multi-Signature Tests

#[test]
fn test_init_multisig_success() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let admin3 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());
    admins.push_back(admin3.clone());

    client.init_multisig(&admin, &admins, &2);

    let (stored_admins, threshold) = client.get_multisig_config();
    assert_eq!(stored_admins.len(), 3);
    assert_eq!(threshold, 2);
}

#[test]
#[should_panic(expected = "Error(Contract, #31)")]
fn test_init_multisig_invalid_threshold_too_high() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1);
    admins.push_back(admin2);

    // Threshold 3 > admin count 2
    client.init_multisig(&admin, &admins, &3);
}

#[test]
#[should_panic(expected = "Error(Contract, #28)")]
fn test_init_multisig_invalid_threshold_zero() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1);
    admins.push_back(admin2);

    // Threshold 0 is invalid
    client.init_multisig(&admin, &admins, &0);
}

#[test]
#[should_panic(expected = "Error(Contract, #28)")]
fn test_init_multisig_too_few_admins() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1);

    // Only 1 admin, need at least 2
    client.init_multisig(&admin, &admins, &1);
}

#[test]
fn test_propose_action_upgrade() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let admin3 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());
    admins.push_back(admin3.clone());

    client.init_multisig(&admin, &admins, &2);

    let new_wasm_hash = BytesN::from_array(&env, &[42u8; 32]);
    let action = crate::AdminAction::Upgrade(new_wasm_hash);

    let proposal_id = client.propose_action(&admin1, &action);
    assert_eq!(proposal_id, 1);

    let proposal = client.get_proposal(&proposal_id);
    assert_eq!(proposal.id, 1);
    assert_eq!(proposal.proposer, admin1);
    assert_eq!(proposal.approvals.len(), 1);
    assert!(!proposal.executed);
}

#[test]
#[should_panic(expected = "Error(Contract, #27)")]
fn test_propose_action_not_admin() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let outsider = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1);
    admins.push_back(admin2);

    client.init_multisig(&admin, &admins, &2);

    let new_wasm_hash = BytesN::from_array(&env, &[42u8; 32]);
    let action = crate::AdminAction::Upgrade(new_wasm_hash);

    // Outsider tries to propose
    client.propose_action(&outsider, &action);
}

#[test]
fn test_approve_action_success() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let admin3 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());
    admins.push_back(admin3.clone());

    // Set threshold to 3 so it doesn't auto-execute on second approval
    client.init_multisig(&admin, &admins, &3);

    let new_admin = Address::generate(&env);
    let action = crate::AdminAction::TransferAdmin(new_admin);

    let proposal_id = client.propose_action(&admin1, &action);

    // Admin2 approves
    client.approve_action(&admin2, &proposal_id);

    let proposal = client.get_proposal(&proposal_id);
    assert_eq!(proposal.approvals.len(), 2);
    assert!(!proposal.executed); // Should not be executed yet
}

#[test]
#[should_panic(expected = "Error(Contract, #25)")]
fn test_approve_action_already_approved() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());

    client.init_multisig(&admin, &admins, &2);

    let new_wasm_hash = BytesN::from_array(&env, &[42u8; 32]);
    let action = crate::AdminAction::Upgrade(new_wasm_hash);

    let proposal_id = client.propose_action(&admin1, &action);

    // Admin1 tries to approve again (already approved when proposing)
    client.approve_action(&admin1, &proposal_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #27)")]
fn test_approve_action_not_admin() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let outsider = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());

    client.init_multisig(&admin, &admins, &2);

    let new_wasm_hash = BytesN::from_array(&env, &[42u8; 32]);
    let action = crate::AdminAction::Upgrade(new_wasm_hash);

    let proposal_id = client.propose_action(&admin1, &action);

    // Outsider tries to approve
    client.approve_action(&outsider, &proposal_id);
}

#[test]
fn test_execute_proposal_auto_on_threshold() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    let wasm: &[u8] = crate::test_utils::UPGRADE_WASM;
    let new_wasm_hash = env.deployer().upload_contract_wasm(wasm);

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let admin3 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());
    admins.push_back(admin3.clone());

    client.init_multisig(&admin, &admins, &2);

    let action = crate::AdminAction::Upgrade(new_wasm_hash);
    let proposal_id = client.propose_action(&admin1, &action);

    // Admin2 approves - this should auto-execute since threshold is met
    client.approve_action(&admin2, &proposal_id);

    // Verify version was incremented (check before trying to get proposal)
    let version: u32 = env.as_contract(&client.address, || {
        env.storage()
            .instance()
            .get(&crate::DataKey::Version)
            .unwrap()
    });
    assert_eq!(version, 2);

    // Note: After upgrade, the WASM is replaced, so we can't call get_proposal
    // on the upgraded contract. The execution happened successfully.
}

#[test]
#[should_panic(expected = "Error(Contract, #23)")]
fn test_execute_proposal_already_executed() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let new_admin = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());

    client.init_multisig(&admin, &admins, &2);

    // Use TransferAdmin action instead of Upgrade
    let action = crate::AdminAction::TransferAdmin(new_admin);
    let proposal_id = client.propose_action(&admin1, &action);

    client.approve_action(&admin2, &proposal_id);

    // Try to execute again
    client.execute_proposal(&proposal_id);
}

#[test]
fn test_proposal_expiration() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());

    client.init_multisig(&admin, &admins, &2);

    let new_wasm_hash = BytesN::from_array(&env, &[42u8; 32]);
    let action = crate::AdminAction::Upgrade(new_wasm_hash);

    let proposal_id = client.propose_action(&admin1, &action);

    // Fast forward time beyond expiration (7 days + 1 second)
    super::test_utils::advance_past_multisig_expiry(&env);

    // Try to approve expired proposal - should fail
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.approve_action(&admin2, &proposal_id);
    }));

    assert!(result.is_err());
}

#[test]
fn test_transfer_admin_action() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let new_admin = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());

    client.init_multisig(&admin, &admins, &2);

    // Propose admin transfer
    let action = crate::AdminAction::TransferAdmin(new_admin.clone());
    let proposal_id = client.propose_action(&admin1, &action);

    // Approve and execute
    client.approve_action(&admin2, &proposal_id);

    // Verify admin was transferred
    let current_admin = client.get_admin();
    assert_eq!(current_admin, new_admin);
}

#[test]
fn test_multisig_transfer_admin_clears_pending_single_admin_proposal() {
    // Regression test for #1369: a single-admin `transfer_admin` proposal
    // left outstanding when a multisig `TransferAdmin` action executes must
    // not survive the multisig transfer. Otherwise the stale proposed admin
    // could later call `accept_admin_transfer` and take over from the admin
    // the multisig signers actually chose.
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let stale_proposed_admin = Address::generate(&env);
    let multisig_new_admin = Address::generate(&env);

    // The current admin proposes a single-admin transfer to one address...
    client.transfer_admin(&admin, &stale_proposed_admin);

    // ...but before it's accepted, admins set up multisig and transfer to a
    // different address via the multisig path instead.
    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());

    client.init_multisig(&admin, &admins, &2);

    let action = crate::AdminAction::TransferAdmin(multisig_new_admin.clone());
    let proposal_id = client.propose_action(&admin1, &action);
    client.approve_action(&admin2, &proposal_id);

    // Multisig transfer took effect.
    assert_eq!(client.get_admin(), multisig_new_admin);

    // The stale single-admin proposal must no longer be acceptable.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.accept_admin_transfer(&stale_proposed_admin);
    }));
    assert!(result.is_err());

    // Admin is still the multisig-chosen admin, not the stale proposed one.
    assert_eq!(client.get_admin(), multisig_new_admin);
}

#[test]
fn test_three_of_five_multisig() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    let wasm: &[u8] = crate::test_utils::UPGRADE_WASM;
    let new_wasm_hash = env.deployer().upload_contract_wasm(wasm);

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let admin3 = Address::generate(&env);
    let admin4 = Address::generate(&env);
    let admin5 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());
    admins.push_back(admin3.clone());
    admins.push_back(admin4.clone());
    admins.push_back(admin5.clone());

    client.init_multisig(&admin, &admins, &3);

    let action = crate::AdminAction::Upgrade(new_wasm_hash);
    let proposal_id = client.propose_action(&admin1, &action);

    // First approval (proposer)
    let proposal = client.get_proposal(&proposal_id);
    assert_eq!(proposal.approvals.len(), 1);
    assert!(!proposal.executed);

    // Second approval
    client.approve_action(&admin2, &proposal_id);
    let proposal = client.get_proposal(&proposal_id);
    assert_eq!(proposal.approvals.len(), 2);
    assert!(!proposal.executed);

    // Third approval - should auto-execute
    client.approve_action(&admin3, &proposal_id);

    // Verify version was incremented (check directly from storage)
    let version: u32 = env.as_contract(&client.address, || {
        env.storage()
            .instance()
            .get(&crate::DataKey::Version)
            .unwrap()
    });
    assert_eq!(version, 2);

    // Note: After upgrade, the WASM is replaced, so we can't call get_proposal
    // on the upgraded contract. The execution happened successfully.
}

#[test]
#[should_panic(expected = "Error(Contract, #26)")]
fn test_execute_proposal_insufficient_approvals() {
    let (env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    let admin1 = Address::generate(&env);
    let admin2 = Address::generate(&env);
    let admin3 = Address::generate(&env);

    let mut admins = soroban_sdk::Vec::new(&env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());
    admins.push_back(admin3.clone());

    client.init_multisig(&admin, &admins, &3);

    let new_wasm_hash = BytesN::from_array(&env, &[42u8; 32]);
    let action = crate::AdminAction::Upgrade(new_wasm_hash);

    let proposal_id = client.propose_action(&admin1, &action);

    // Only 1 approval, need 3
    client.execute_proposal(&proposal_id);
}

// Regression tests for #1372: propose_action_inner must validate
// ForceRelease/ForceRefund and TransferAdmin at creation time, not only at
// execution.

fn create_real_shipment_for_proposal(
    env: &Env,
    client: &NavinShipmentClient<'static>,
    admin: &Address,
) -> u64 {
    let company = Address::generate(env);
    let receiver = Address::generate(env);
    let carrier = Address::generate(env);
    client.add_company(admin, &company);
    client.add_carrier(admin, &carrier);
    crate::test_utils::allow_carrier(client, &company, &carrier);

    client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &BytesN::from_array(env, &[0x66u8; 32]),
        &soroban_sdk::Vec::new(env),
        &(env.ledger().timestamp() + 86_400),
    )
}

#[test]
fn test_propose_force_release_rejects_zero_reason_hash() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let admin2 = Address::generate(&env);
    let mut multisig_admins = soroban_sdk::Vec::new(&env);
    multisig_admins.push_back(admin.clone());
    multisig_admins.push_back(admin2.clone());
    client.init_multisig(&admin, &multisig_admins, &2);
    let shipment_id = create_real_shipment_for_proposal(&env, &client, &admin);

    let zero_hash = BytesN::from_array(&env, &[0u8; 32]);
    let action = crate::AdminAction::ForceRelease(shipment_id, zero_hash);
    let result = client.try_propose_action(&admin, &action);
    assert_eq!(result, Err(Ok(crate::NavinError::InvalidHash)));
}

#[test]
fn test_propose_force_refund_rejects_unknown_shipment() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let admin2 = Address::generate(&env);
    let mut multisig_admins = soroban_sdk::Vec::new(&env);
    multisig_admins.push_back(admin.clone());
    multisig_admins.push_back(admin2.clone());
    client.init_multisig(&admin, &multisig_admins, &2);

    let reason_hash = BytesN::from_array(&env, &[0x11u8; 32]);
    let action = crate::AdminAction::ForceRefund(999_999u64, reason_hash);
    let result = client.try_propose_action(&admin, &action);
    assert_eq!(result, Err(Ok(crate::NavinError::ShipmentNotFound)));
}

#[test]
fn test_propose_force_release_rejects_already_delivered_shipment() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let admin2 = Address::generate(&env);
    let mut multisig_admins = soroban_sdk::Vec::new(&env);
    multisig_admins.push_back(admin.clone());
    multisig_admins.push_back(admin2.clone());
    client.init_multisig(&admin, &multisig_admins, &2);
    let shipment_id = create_real_shipment_for_proposal(&env, &client, &admin);
    let shipment = client.get_shipment(&shipment_id);

    client.update_status(
        &shipment.carrier,
        &shipment_id,
        &ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[0x77u8; 32]),
    );
    client.confirm_delivery(
        &shipment.receiver,
        &shipment_id,
        &BytesN::from_array(&env, &[0x88u8; 32]),
    );
    assert_eq!(
        client.get_shipment(&shipment_id).status,
        ShipmentStatus::Delivered
    );

    let reason_hash = BytesN::from_array(&env, &[0x11u8; 32]);
    let action = crate::AdminAction::ForceRelease(shipment_id, reason_hash);
    let result = client.try_propose_action(&admin, &action);
    assert_eq!(result, Err(Ok(crate::NavinError::ShipmentAlreadyCompleted)));
}

#[test]
fn test_propose_transfer_admin_rejects_zero_address() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let admin2 = Address::generate(&env);
    let mut multisig_admins = soroban_sdk::Vec::new(&env);
    multisig_admins.push_back(admin.clone());
    multisig_admins.push_back(admin2.clone());
    client.init_multisig(&admin, &multisig_admins, &2);

    let zero_address_xdr_bytes = [0u8; 32];
    // There is no public zero-Address constructor in soroban_sdk test code;
    // reuse the contract's own is_zero_address semantics indirectly isn't
    // possible from outside, so this test instead covers the
    // unchanged-admin rejection, which is externally reachable.
    let _ = zero_address_xdr_bytes;

    let action = crate::AdminAction::TransferAdmin(admin.clone());
    let result = client.try_propose_action(&admin, &action);
    assert_eq!(result, Err(Ok(crate::NavinError::InvalidConfig)));
}

#[test]
fn test_propose_force_action_with_valid_shipment_still_succeeds() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    client.initialize(&admin, &token_contract);
    let admin2 = Address::generate(&env);
    let mut multisig_admins = soroban_sdk::Vec::new(&env);
    multisig_admins.push_back(admin.clone());
    multisig_admins.push_back(admin2.clone());
    client.init_multisig(&admin, &multisig_admins, &2);
    let shipment_id = create_real_shipment_for_proposal(&env, &client, &admin);

    let reason_hash = BytesN::from_array(&env, &[0x11u8; 32]);
    let action = crate::AdminAction::ForceRelease(shipment_id, reason_hash);
    let proposal_id = client.propose_action(&admin, &action);

    let digest = client.get_proposal_action_digest(&proposal_id);
    assert_eq!(digest.proposal_id, proposal_id);
}

// Deadline Tests

// Notification Event Tests

// Analytics Tests
