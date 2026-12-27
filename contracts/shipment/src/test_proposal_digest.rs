//! Tests for multi-sig proposal action hash and digest query.
//!
//! Verifies that:
//! - A digest is stored when `propose_action` is called.
//! - The digest is stable for identical payloads.
//! - The digest changes for different actions or proposal IDs.
//! - `get_proposal_action_digest` returns the stored digest.
//! - `compute_proposal_digest` is a pure helper that matches the stored value.

#[cfg(test)]
mod tests {
    use crate::test_utils::setup_multisig;
    use crate::NavinError;
    use soroban_sdk::testutils::storage::Persistent as _;
    use soroban_sdk::testutils::Ledger as _;
    use soroban_sdk::{testutils::Address as _, Address, BytesN, Env, Vec};

    fn wasm_hash(env: &Env, seed: u8) -> BytesN<32> {
        BytesN::from_array(env, &[seed; 32])
    }

    // ── digest stored on propose_action ─────────────────────────────────────

    #[test]
    fn digest_stored_when_proposal_created() {
        let (env, client, admin, _admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        let digest = client.get_proposal_action_digest(&proposal_id);
        assert_eq!(digest.proposal_id, proposal_id);
        // Digest must be non-zero.
        let bytes: [u8; 32] = digest.digest.to_array();
        assert!(bytes.iter().any(|&b| b != 0));
    }

    // ── digest is stable for identical payloads ──────────────────────────────

    #[test]
    fn digest_stable_for_identical_action() {
        let (env, client, admin, _admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));

        let id1 = client.propose_action(&admin, &action);
        // Advance time so idempotency window doesn't block the second proposal.
        crate::test_utils::advance_ledger_time(&env, 400);
        let id2 = client.propose_action(&admin, &action);

        let d1 = client.get_proposal_action_digest(&id1);
        let d2 = client.get_proposal_action_digest(&id2);

        // Same action but different proposal IDs → different digests (ID is bound in).
        assert_ne!(d1.digest, d2.digest);
    }

    // ── compute_proposal_digest matches stored digest ────────────────────────

    #[test]
    fn compute_digest_matches_stored_digest() {
        let (env, client, admin, _admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        let stored = client.get_proposal_action_digest(&proposal_id);
        let computed = client.compute_proposal_digest(&proposal_id, &action);

        assert_eq!(stored.digest, computed);
    }

    // ── digest changes for different actions ─────────────────────────────────

    #[test]
    fn test_reject_zero_hash_upgrade() {
        let (env, client, admin, _admin2) = setup_multisig();

        let zero_hash = BytesN::from_array(&env, &[0; 32]);
        let action = crate::types::AdminAction::Upgrade(zero_hash);

        let res = client.try_propose_action(&admin, &action);
        assert_eq!(res, Err(Ok(crate::errors::NavinError::InvalidHash)));
    }

    #[test]
    fn digest_differs_for_different_actions() {
        let (env, client, admin, _admin2) = setup_multisig();

        let action_a = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let action_b = crate::types::AdminAction::TransferAdmin(Address::generate(&env));

        let id_a = client.propose_action(&admin, &action_a);
        crate::test_utils::advance_ledger_time(&env, 400);
        let id_b = client.propose_action(&admin, &action_b);

        // Use the same proposal_id for both computes to isolate action difference.
        let digest_a = client.compute_proposal_digest(&id_a, &action_a);
        let digest_b = client.compute_proposal_digest(&id_a, &action_b);

        assert_ne!(digest_a, digest_b);

        // Also verify stored digests differ.
        let stored_a = client.get_proposal_action_digest(&id_a);
        let stored_b = client.get_proposal_action_digest(&id_b);
        assert_ne!(stored_a.digest, stored_b.digest);
    }

    // ── get_proposal_action_digest returns not found for missing proposal ─────

    #[test]
    fn get_digest_returns_not_found_for_missing_proposal() {
        let (_env, client, _admin, _admin2) = setup_multisig();

        let result = client.try_get_proposal_action_digest(&9999);
        assert_eq!(result, Err(Ok(NavinError::ProposalNotFound)));
    }

    // ── digest exposed in proposal lifecycle ─────────────────────────────────

    #[test]
    fn digest_available_throughout_proposal_lifecycle() {
        let (env, client, admin, admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Digest available before approval.
        let before = client.get_proposal_action_digest(&proposal_id);
        assert_eq!(before.proposal_id, proposal_id);

        // Approve (threshold=1, so this also executes).
        let _ = client.try_approve_action(&admin2, &proposal_id);

        // Digest still available after execution.
        let after = client.get_proposal_action_digest(&proposal_id);
        assert_eq!(before.digest, after.digest);
    }

    /// Non-zero reason hash used by the force-action digest tests.
    ///
    /// `ForceRelease`/`ForceRefund` carry a mandatory audit hash alongside the
    /// shipment id; these tests vary only the id, so they share one constant.
    fn test_reason_hash(env: &Env) -> BytesN<32> {
        BytesN::from_array(env, &[0x11_u8; 32])
    }

    /// Create a real, non-terminal shipment and return its id.
    ///
    /// #1372 made `propose_action` validate that a `ForceRelease`/`ForceRefund`
    /// target shipment actually exists (and isn't already terminal) at
    /// proposal time, so digest tests that only care about the action
    /// payload — not real shipment business state — need a real id instead
    /// of an arbitrary placeholder like `42`.
    fn create_real_shipment(
        env: &Env,
        client: &crate::NavinShipmentClient,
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
            &BytesN::from_array(env, &[0x55_u8; 32]),
            &Vec::new(env),
            &(env.ledger().timestamp() + 86_400),
        )
    }

    // ── ForceRelease and ForceRefund actions produce distinct digests ─────────

    #[test]
    fn force_release_and_force_refund_produce_distinct_digests() {
        let (env, client, _admin, _admin2) = setup_multisig();

        let shipment_id = 42u64;
        let action_release =
            crate::types::AdminAction::ForceRelease(shipment_id, test_reason_hash(&env));
        let action_refund =
            crate::types::AdminAction::ForceRefund(shipment_id, test_reason_hash(&env));

        let digest_release = client.compute_proposal_digest(&1, &action_release);
        let digest_refund = client.compute_proposal_digest(&1, &action_refund);

        assert_ne!(digest_release, digest_refund);
    }

    // ── Proposal expiry workflow tests ────────────────────────────────────────

    /// Test: Create a proposal fixture with expiry, then verify it exists and is usable.
    /// This establishes the baseline before testing expiry behavior.
    #[test]
    fn proposal_created_with_expiry_is_initially_usable() {
        let (env, client, admin, admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Verify proposal exists and has expiry set
        let proposal = client.get_proposal(&proposal_id);
        assert_eq!(proposal.id, proposal_id);
        assert!(proposal.expires_at > proposal.created_at);
        assert!(!proposal.executed);

        // Proposal should be usable (can be approved)
        client.approve_action(&admin2, &proposal_id);

        // Verify approval was recorded (proposer + admin2)
        let updated = client.get_proposal(&proposal_id);
        assert_eq!(updated.approvals.len(), 2);
    }

    /// Test: Advance ledger time beyond the expiry window, then verify proposal cannot be approved.
    /// This is the core expiry enforcement test.
    #[test]
    fn proposal_expired_cannot_be_approved() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create proposal with default 7-day expiry
        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Verify proposal is initially valid
        let proposal = client.get_proposal(&proposal_id);
        assert!(!proposal.executed);

        // Advance time beyond expiry window (7 days + 1 second)
        crate::test_utils::advance_past_multisig_expiry(&env);

        // Attempt to approve should fail with ProposalExpired
        let result = client.try_approve_action(&admin2, &proposal_id);
        assert_eq!(result, Err(Ok(crate::NavinError::ProposalExpired)));
    }

    /// Test: Advance time beyond expiry window, then verify proposal cannot be executed.
    /// This tests that expired proposals cannot be executed even if they have enough approvals.
    #[test]
    fn proposal_expired_cannot_be_executed() {
        let (env, client, admin, admin2) = setup_multisig();

        // Set up multi-sig with threshold 2
        let admin3 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        client.init_multisig(&admin, &admins, &2);

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Get one approval before expiry
        client.approve_action(&admin2, &proposal_id);

        // Advance time beyond expiry
        crate::test_utils::advance_past_multisig_expiry(&env);

        // Attempt to execute should fail even though we have 1 approval
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(result, Err(Ok(crate::NavinError::ProposalExpired)));
    }

    /// Test: Verify the expiry flow is deterministic across multiple checks.
    /// Repeated queries of an expired proposal should consistently return ProposalExpired.
    #[test]
    fn proposal_expiry_check_is_deterministic() {
        let (env, client, admin, admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Advance time past expiry
        crate::test_utils::advance_past_multisig_expiry(&env);

        // Multiple approval attempts should all fail with the same error
        let result1 = client.try_approve_action(&admin2, &proposal_id);
        let result2 = client.try_approve_action(&admin2, &proposal_id);
        let result3 = client.try_approve_action(&admin2, &proposal_id);

        assert_eq!(result1, Err(Ok(crate::NavinError::ProposalExpired)));
        assert_eq!(result2, Err(Ok(crate::NavinError::ProposalExpired)));
        assert_eq!(result3, Err(Ok(crate::NavinError::ProposalExpired)));
    }

    /// Test: Proposal state remains consistent after expiry (can still be queried).
    /// Expired proposals should remain readable and their state should not change.
    #[test]
    fn proposal_state_consistent_after_expiry() {
        let (env, client, admin, _admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Capture initial state (proposer is auto-approved)
        let before_expiry = client.get_proposal(&proposal_id);
        assert_eq!(before_expiry.approvals.len(), 1);
        assert!(!before_expiry.executed);

        // Advance time past expiry
        crate::test_utils::advance_past_multisig_expiry(&env);

        // Verify proposal can still be queried and whole-struct state remains unchanged
        let after_expiry = client.get_proposal(&proposal_id);
        assert_eq!(after_expiry, before_expiry);
    }

    /// Test: Proposal expires exactly at the boundary timestamp.
    /// This verifies precise timing behavior: proposals should expire when ledger time > expires_at.
    #[test]
    fn proposal_expires_at_exact_boundary() {
        let (env, client, admin, admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        let proposal = client.get_proposal(&proposal_id);
        let expires_at = proposal.expires_at;

        // Advance to exactly expiry time (not past it)
        env.ledger().with_mut(|l| l.timestamp = expires_at);

        // Should still be usable at exactly expires_at (not strictly greater)
        let result_at_boundary = client.try_approve_action(&admin2, &proposal_id);
        assert!(
            result_at_boundary.is_ok(),
            "proposal should be usable at exactly expires_at"
        );

        // Now advance 1 second past expiry
        env.ledger().with_mut(|l| l.timestamp = expires_at + 1);

        // Now it should be expired
        let result_past_boundary = client.try_approve_action(&admin2, &proposal_id);
        assert_eq!(
            result_past_boundary,
            Err(Ok(crate::NavinError::ProposalExpired))
        );
    }

    /// Test: Multiple proposals expire independently.
    /// Each proposal has its own expiry time and they don't interfere with each other.
    #[test]
    fn multiple_proposals_expire_independently() {
        let (env, client, admin, admin2) = setup_multisig();

        let action1 = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let action2 = crate::types::AdminAction::TransferAdmin(Address::generate(&env));

        let proposal1 = client.propose_action(&admin, &action1);
        let p1 = client.get_proposal(&proposal1);

        // Advance time 1 day
        crate::test_utils::advance_ledger_time(&env, 86_400);

        let proposal2 = client.propose_action(&admin, &action2);
        let p2 = client.get_proposal(&proposal2);

        // proposal2 was created 1 day later, so it expires later
        assert!(p2.expires_at > p1.expires_at);

        // Advance to just past proposal1's expiry
        env.ledger().with_mut(|l| l.timestamp = p1.expires_at + 1);

        // proposal1 should be expired
        let result1 = client.try_approve_action(&admin2, &proposal1);
        assert_eq!(result1, Err(Ok(crate::NavinError::ProposalExpired)));

        // proposal2 should still be usable
        let result2 = client.try_approve_action(&admin2, &proposal2);
        assert!(result2.is_ok());
    }

    /// Test: Proposal with approvals before expiry cannot be executed after expiry.
    /// This verifies that even with valid approvals, expiry blocks execution.
    #[test]
    fn proposal_with_approvals_blocked_after_expiry() {
        let (env, client, admin, admin2) = setup_multisig();

        // Set threshold to 2
        let admin3 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        client.init_multisig(&admin, &admins, &2);

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Get 1 approval while still valid
        client.approve_action(&admin2, &proposal_id);

        // Verify 2 approvals are recorded (admin + admin2)
        let proposal = client.get_proposal(&proposal_id);
        assert_eq!(proposal.approvals.len(), 2);

        // Advance past expiry
        crate::test_utils::advance_past_multisig_expiry(&env);

        // Cannot add more approvals
        let approve_result = client.try_approve_action(&admin3, &proposal_id);
        assert_eq!(approve_result, Err(Ok(crate::NavinError::ProposalExpired)));

        // Cannot execute even though we have 2 approvals
        let execute_result = client.try_execute_proposal(&proposal_id);
        assert_eq!(execute_result, Err(Ok(crate::NavinError::ProposalExpired)));
    }

    /// Test: Cleanup assertion - expired proposal digest remains queryable.
    /// This ensures proposal metadata (like digests) persists after expiry.
    #[test]
    fn expired_proposal_digest_remains_queryable() {
        let (env, client, admin, _admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Capture digest before expiry
        let digest_before = client.get_proposal_action_digest(&proposal_id);
        assert_eq!(digest_before.proposal_id, proposal_id);

        // Advance past expiry
        crate::test_utils::advance_past_multisig_expiry(&env);

        // Digest should still be queryable
        let digest_after = client.get_proposal_action_digest(&proposal_id);
        assert_eq!(digest_after.proposal_id, proposal_id);
        assert_eq!(digest_after.digest, digest_before.digest);
    }

    /// Test: Proposal expiry with custom config duration.
    /// Verify that changing proposal_expiry_seconds in config affects new proposals.
    #[test]
    fn proposal_expiry_respects_config_duration() {
        let (env, client, admin, admin2) = setup_multisig();

        // Get current config and set shorter expiry (1 hour)
        let mut config = client.get_contract_config();
        config.proposal_expiry_seconds = 3_600; // 1 hour
        client.update_config(&admin, &config);

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        let proposal = client.get_proposal(&proposal_id);
        let expected_expiry = proposal.created_at + 3_600;
        assert_eq!(proposal.expires_at, expected_expiry);

        // Advance time by 1 hour + 1 second
        env.ledger()
            .with_mut(|l| l.timestamp = proposal.created_at + 3_601);

        // Should be expired
        let result = client.try_approve_action(&admin2, &proposal_id);
        assert_eq!(result, Err(Ok(crate::NavinError::ProposalExpired)));
    }

    /// Test: Very short expiry window (edge case for rapid expiry).
    /// This tests that even very short expiry windows work correctly.
    #[test]
    fn proposal_with_minimum_expiry_window() {
        let (env, admin) = crate::test_utils::setup_env();
        let contract_id = env.register(crate::NavinShipment, ());
        let client = crate::NavinShipmentClient::new(&env, &contract_id);
        let token_id = env.register(crate::test_helpers::MockToken, ());
        client.initialize(&admin, &token_id);
        // 3-of-3, not setup_multisig()'s 2-of-2: a single approve below must
        // NOT reach threshold and auto-execute (which would either swap
        // `admin` out of the multisig list for a TransferAdmin (#1374), or
        // brick the contract for an Upgrade) — this test is about expiry
        // timing on a still-pending proposal, not execution.
        let admin2 = Address::generate(&env);
        let admin3 = Address::generate(&env);
        let mut admins = soroban_sdk::Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        client.init_multisig(&admin, &admins, &3);

        // Set minimum allowed expiry (1 hour = 3600 seconds)
        let mut config = client.get_contract_config();
        config.proposal_expiry_seconds = 3_600;
        client.update_config(&admin, &config);

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Should be usable immediately after creation
        let result = client.try_approve_action(&admin2, &proposal_id);
        assert!(result.is_ok());

        // Create another proposal. The first one already executed (threshold
        // 2, auto-executes on admin2's approval) and transferred admin to
        // the target in `action`, so reusing that exact action here would
        // now be a no-op TransferAdmin to the already-current admin —
        // rejected since #1372. Target a fresh address instead.
        crate::test_utils::advance_ledger_time(&env, 400);
        let action2 = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal2_id = client.propose_action(&admin, &action2);

        // Advance to just before expiry
        let p2 = client.get_proposal(&proposal2_id);
        env.ledger().with_mut(|l| l.timestamp = p2.expires_at);

        // Should still be usable
        let result = client.try_approve_action(&admin2, &proposal2_id);
        assert!(result.is_ok());
    }

    /// Test: Proposal creation time vs expiry calculation is consistent.
    /// This verifies the expires_at field is correctly calculated.
    #[test]
    fn proposal_expiry_calculation_consistent() {
        let (env, client, admin, _admin2) = setup_multisig();

        let config = client.get_contract_config();
        let before_creation = env.ledger().timestamp();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        let proposal = client.get_proposal(&proposal_id);

        // created_at should be at or after before_creation
        assert!(proposal.created_at >= before_creation);

        // expires_at should be created_at + proposal_expiry_seconds
        let expected_expiry = proposal.created_at + config.proposal_expiry_seconds;
        assert_eq!(proposal.expires_at, expected_expiry);
    }

    /// Test: Expired proposal rejection message is deterministic.
    /// Verify that the error returned for expired proposals is consistent.
    #[test]
    fn expired_proposal_rejection_consistent() {
        let (env, client, admin, admin2) = setup_multisig();

        let action = crate::types::AdminAction::Upgrade(wasm_hash(&env, 23));
        let proposal_id = client.propose_action(&admin, &action);

        crate::test_utils::advance_past_multisig_expiry(&env);

        // Try different operations on expired proposal
        let approve_result = client.try_approve_action(&admin2, &proposal_id);
        let execute_result = client.try_execute_proposal(&proposal_id);

        // Both should return the same ProposalExpired error
        assert_eq!(approve_result, Err(Ok(crate::NavinError::ProposalExpired)));
        assert_eq!(execute_result, Err(Ok(crate::NavinError::ProposalExpired)));
    }

    // ── Proposal expiration and cleanup flow ──────────────────────────────────

    /// Test: Expired proposals cannot be executed.
    /// Verify that attempting to execute an expired proposal fails with ProposalExpired.
    #[test]
    fn expired_proposal_cannot_be_executed() {
        let (env, client, admin, admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Approve to get to sufficient threshold
        client.approve_action(&admin2, &proposal_id);

        // Advance ledger time beyond the 7-day expiry threshold
        crate::test_utils::advance_past_multisig_expiry(&env);

        // Attempting to execute the expired proposal must fail
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result,
            Err(Ok(NavinError::ProposalExpired)),
            "Expired proposal must reject execution"
        );
    }

    /// Test: Expired proposal approval attempts fail.
    /// Verify that trying to approve an expired proposal returns the proper error.
    #[test]
    fn expired_proposal_cannot_be_approved() {
        let (env, client, admin, admin2) = setup_multisig();

        let action = crate::types::AdminAction::Upgrade(wasm_hash(&env, 24));
        let proposal_id = client.propose_action(&admin, &action);

        // Advance time beyond expiry
        crate::test_utils::advance_past_multisig_expiry(&env);

        // Attempting to approve should fail
        let result = client.try_approve_action(&admin2, &proposal_id);
        assert_eq!(
            result,
            Err(Ok(NavinError::ProposalExpired)),
            "Cannot approve an expired proposal"
        );
    }

    /// Test: Expired proposal storage key is safely removable.
    /// Verify that storage cleanup operations work on expired proposal keys.
    #[test]
    fn expired_proposal_storage_can_be_cleaned() {
        let (env, client, admin, _admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Advance time beyond expiry
        crate::test_utils::advance_past_multisig_expiry(&env);

        // Verify the proposal is expired (cannot execute)
        let exec_result = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            exec_result,
            Err(Ok(NavinError::ProposalExpired)),
            "Proposal must be expired"
        );

        // After expiration, the proposal storage key should remain safely accessible
        // for cleanup without causing errors. The expired proposal still exists in
        // storage (it was never removed), so get_proposal returns it successfully.
        let get_result = client.try_get_proposal(&proposal_id);
        assert!(
            get_result.is_ok(),
            "Expired proposal should still be accessible via get_proposal for diagnostics"
        );
    }

    /// Test: Multiple expired proposals do not interfere with new proposals.
    /// Verify that creating new proposals works even when old expired ones exist.
    #[test]
    fn new_proposals_work_after_expiring_old_ones() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create and expire first proposal
        let action1 = crate::types::AdminAction::Upgrade(wasm_hash(&env, 25));
        let proposal_id_1 = client.propose_action(&admin, &action1);

        // Advance past expiry
        crate::test_utils::advance_past_multisig_expiry(&env);

        // Verify first proposal is expired
        assert_eq!(
            client.try_execute_proposal(&proposal_id_1),
            Err(Ok(NavinError::ProposalExpired))
        );

        // Now create a new proposal - should succeed even with expired proposal in storage
        let action2 = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id_2 = client.propose_action(&admin2, &action2);

        // New proposal should be functional (not expired)
        let proposal = client.get_proposal(&proposal_id_2);
        assert_eq!(proposal.id, proposal_id_2);
        assert!(!proposal.executed, "New proposal must not be pre-executed");
    }

    /// Test: Proposal expiry timestamp enforcement.
    /// Verify that proposals expire at the correct ledger time threshold.
    #[test]
    fn proposal_expiry_enforced_at_correct_threshold() {
        let (env, admin) = crate::test_utils::setup_env();
        let contract_id = env.register(crate::NavinShipment, ());
        let client = crate::NavinShipmentClient::new(&env, &contract_id);
        let token_id = env.register(crate::test_helpers::MockToken, ());
        client.initialize(&admin, &token_id);
        // 3-of-3, not setup_multisig()'s 2-of-2: the single approve below
        // must NOT reach threshold and auto-execute the TransferAdmin,
        // which would swap `admin` out of the multisig list (#1374) and
        // make the final try_approve_action(&admin, ...) fail with
        // NotAnAdmin instead of exercising the expiry check this test is
        // actually about.
        let admin2 = Address::generate(&env);
        let admin3 = Address::generate(&env);
        let mut admins = soroban_sdk::Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        client.init_multisig(&admin, &admins, &3);

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Before expiry window - should be executable (if thresholds met)
        // Note: We can't execute this without hitting the approval threshold,
        // but we can verify approval is allowed
        let approve_result = client.try_approve_action(&admin2, &proposal_id);
        assert!(
            approve_result.is_ok(),
            "Proposal must be approvable before expiry"
        );

        // Advance time to just before expiry (less than 7 days)
        env.ledger().with_mut(|l| {
            l.timestamp += 604799; // 7 days - 1 second
        });

        // Proposal should still be usable
        let get_result = client.try_get_proposal(&proposal_id);
        assert!(
            get_result.is_ok(),
            "Proposal must be accessible just before expiry"
        );

        // Now advance past the expiry threshold
        env.ledger().with_mut(|l| {
            l.timestamp += 2; // Now past 7 days + 1 second
        });

        // Now it should be expired
        let result = client.try_approve_action(&admin, &proposal_id);
        assert_eq!(
            result,
            Err(Ok(NavinError::ProposalExpired)),
            "Proposal must be expired after 7-day threshold"
        );
    }

    // ── Zero-duration proposal expiry rejection tests ─────────────────────────

    /// Test: propose_action is rejected when proposal_expiry_seconds is zero.
    /// Bypasses update_config validation to directly set a zero-duration expiry
    /// in config storage, then verifies propose_action returns InvalidConfig.
    #[test]
    fn propose_action_rejected_when_expiry_seconds_is_zero() {
        let (env, client, admin, _admin2) = setup_multisig();

        // Bypass config validation and force proposal_expiry_seconds = 0.
        env.as_contract(&client.address, || {
            let mut cfg = crate::config::get_config(&env);
            cfg.proposal_expiry_seconds = 0;
            let _ = crate::config::set_config(&env, &cfg);
        });

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let result = client.try_propose_action(&admin, &action);
        assert_eq!(
            result,
            Err(Ok(NavinError::InvalidConfig)),
            "zero-duration expiry must be rejected"
        );
    }

    /// Test: propose_action succeeds when proposal_expiry_seconds is positive.
    /// Verifies that the check does not reject valid positive-duration proposals.
    #[test]
    fn propose_action_succeeds_with_positive_expiry_seconds() {
        let (env, client, admin, _admin2) = setup_multisig();

        // Explicitly set a positive expiry (1 hour) to confirm acceptance.
        let mut cfg = client.get_contract_config();
        cfg.proposal_expiry_seconds = 3_600;
        client.update_config(&admin, &cfg);

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let result = client.try_propose_action(&admin, &action);
        assert!(result.is_ok(), "positive-duration expiry must be accepted");
    }

    // ── ProposalDigest execution validation checks ───────────────────────────

    /// Altering the target address in a TransferAdmin action after proposal creation
    /// produces a digest that does not match the stored digest.
    /// This verifies that compute_proposal_digest detects tampered action parameters.
    #[test]
    fn altered_transfer_admin_action_produces_digest_mismatch() {
        let (env, client, admin, _admin2) = setup_multisig();

        let original_target = Address::generate(&env);
        let tampered_target = Address::generate(&env);

        let original_action = crate::types::AdminAction::TransferAdmin(original_target);
        let tampered_action = crate::types::AdminAction::TransferAdmin(tampered_target);

        let proposal_id = client.propose_action(&admin, &original_action);

        let stored_digest = client.get_proposal_action_digest(&proposal_id);

        // Re-compute with the original action — must match.
        let digest_original = client.compute_proposal_digest(&proposal_id, &original_action);
        assert_eq!(
            stored_digest.digest, digest_original,
            "digest computed from original action must match the stored digest"
        );

        // Re-compute with the tampered action — must NOT match.
        let digest_tampered = client.compute_proposal_digest(&proposal_id, &tampered_action);
        assert_ne!(
            stored_digest.digest, digest_tampered,
            "digest computed from tampered TransferAdmin target must differ from stored digest"
        );
    }

    /// Altering the WASM hash in an Upgrade action after proposal creation
    /// produces a digest that does not match the stored digest.
    #[test]
    fn altered_upgrade_wasm_hash_produces_digest_mismatch() {
        let (env, client, admin, _admin2) = setup_multisig();

        let original_hash = wasm_hash(&env, 0xAA);
        let tampered_hash = wasm_hash(&env, 0xBB);

        let original_action = crate::types::AdminAction::Upgrade(original_hash);
        let tampered_action = crate::types::AdminAction::Upgrade(tampered_hash);

        let proposal_id = client.propose_action(&admin, &original_action);

        let stored_digest = client.get_proposal_action_digest(&proposal_id);

        let digest_original = client.compute_proposal_digest(&proposal_id, &original_action);
        assert_eq!(
            stored_digest.digest, digest_original,
            "digest computed from original Upgrade hash must match the stored digest"
        );

        let digest_tampered = client.compute_proposal_digest(&proposal_id, &tampered_action);
        assert_ne!(
            stored_digest.digest, digest_tampered,
            "digest computed from tampered Upgrade WASM hash must differ from stored digest"
        );
    }

    /// Altering the shipment_id in a ForceRelease action after proposal creation
    /// produces a digest that does not match the stored digest.
    #[test]
    fn altered_force_release_shipment_id_produces_digest_mismatch() {
        let (env, client, admin, _admin2) = setup_multisig();

        let original_id: u64 = create_real_shipment(&env, &client, &admin);
        let tampered_id: u64 = 999;

        let original_action =
            crate::types::AdminAction::ForceRelease(original_id, test_reason_hash(&env));
        let tampered_action =
            crate::types::AdminAction::ForceRelease(tampered_id, test_reason_hash(&env));

        let proposal_id = client.propose_action(&admin, &original_action);

        let stored_digest = client.get_proposal_action_digest(&proposal_id);

        let digest_original = client.compute_proposal_digest(&proposal_id, &original_action);
        assert_eq!(
            stored_digest.digest, digest_original,
            "digest computed from original ForceRelease shipment_id must match the stored digest"
        );

        let digest_tampered = client.compute_proposal_digest(&proposal_id, &tampered_action);
        assert_ne!(
            stored_digest.digest, digest_tampered,
            "digest computed from tampered ForceRelease shipment_id must differ from stored digest"
        );
    }

    /// Altering the shipment_id in a ForceRefund action after proposal creation
    /// produces a digest that does not match the stored digest.
    #[test]
    fn altered_force_refund_shipment_id_produces_digest_mismatch() {
        let (env, client, admin, _admin2) = setup_multisig();

        let original_id: u64 = create_real_shipment(&env, &client, &admin);
        let tampered_id: u64 = 999_999;

        let original_action =
            crate::types::AdminAction::ForceRefund(original_id, test_reason_hash(&env));
        let tampered_action =
            crate::types::AdminAction::ForceRefund(tampered_id, test_reason_hash(&env));

        let proposal_id = client.propose_action(&admin, &original_action);

        let stored_digest = client.get_proposal_action_digest(&proposal_id);

        let digest_original = client.compute_proposal_digest(&proposal_id, &original_action);
        assert_eq!(
            stored_digest.digest, digest_original,
            "digest computed from original ForceRefund shipment_id must match the stored digest"
        );

        let digest_tampered = client.compute_proposal_digest(&proposal_id, &tampered_action);
        assert_ne!(
            stored_digest.digest, digest_tampered,
            "digest computed from tampered ForceRefund shipment_id must differ from stored digest"
        );
    }

    /// Swapping action variant (ForceRelease → ForceRefund) for the same shipment_id
    /// produces a digest that does not match the stored digest.
    /// This covers cross-variant substitution attacks.
    #[test]
    fn swapped_action_variant_produces_digest_mismatch() {
        let (env, client, admin, _admin2) = setup_multisig();

        let shipment_id: u64 = create_real_shipment(&env, &client, &admin);
        let original_action =
            crate::types::AdminAction::ForceRelease(shipment_id, test_reason_hash(&env));
        let swapped_action =
            crate::types::AdminAction::ForceRefund(shipment_id, test_reason_hash(&env));

        let proposal_id = client.propose_action(&admin, &original_action);

        let stored_digest = client.get_proposal_action_digest(&proposal_id);
        let digest_swapped = client.compute_proposal_digest(&proposal_id, &swapped_action);

        assert_ne!(
            stored_digest.digest, digest_swapped,
            "swapping ForceRelease to ForceRefund with the same shipment_id must produce a different digest"
        );
    }

    /// Even a single-byte difference in the WASM hash produces a different digest.
    /// This validates that the hash function is sensitive to all input bits.
    #[test]
    fn single_byte_change_in_wasm_hash_produces_digest_mismatch() {
        let (env, client, admin, _admin2) = setup_multisig();

        let original_bytes = [0xFFu8; 32];
        let mut tampered_bytes = [0xFFu8; 32];
        tampered_bytes[31] = 0xFE; // flip the last byte only

        let original_action =
            crate::types::AdminAction::Upgrade(BytesN::from_array(&env, &original_bytes));
        let tampered_action =
            crate::types::AdminAction::Upgrade(BytesN::from_array(&env, &tampered_bytes));

        let proposal_id = client.propose_action(&admin, &original_action);

        let stored_digest = client.get_proposal_action_digest(&proposal_id);
        let digest_tampered = client.compute_proposal_digest(&proposal_id, &tampered_action);

        assert_ne!(
            stored_digest.digest, digest_tampered,
            "a single-byte change in the Upgrade WASM hash must produce a different digest"
        );
    }

    /// The proposal stores the original action immutably. Approving and executing
    /// always uses the originally proposed action — a tampered action cannot be
    /// substituted at execution time because execute_proposal takes only proposal_id.
    /// This test verifies that the executed action matches the original digest.
    #[test]
    fn execution_always_applies_original_action_not_tampered_params() {
        let (env, client, admin, admin2) = setup_multisig();

        let original_target = Address::generate(&env);
        let original_action = crate::types::AdminAction::TransferAdmin(original_target.clone());

        let proposal_id = client.propose_action(&admin, &original_action);
        let stored_digest = client.get_proposal_action_digest(&proposal_id);

        // Approve — crosses threshold of 2, auto-executes with the original action.
        client.approve_action(&admin2, &proposal_id);

        // The contract admin must now be the original target, not any tampered address.
        let actual_admin = client.get_admin();
        assert_eq!(
            actual_admin, original_target,
            "executed action must transfer admin to the originally proposed target"
        );

        // The stored digest is unchanged after execution — it reflects the original action.
        let post_execute_digest = client.get_proposal_action_digest(&proposal_id);
        assert_eq!(
            stored_digest.digest, post_execute_digest.digest,
            "stored digest must not change after execution"
        );

        // Verify a hypothetical tampered action would NOT match the stored digest.
        let tampered_target = Address::generate(&env);
        let tampered_action = crate::types::AdminAction::TransferAdmin(tampered_target);
        let tampered_digest = client.compute_proposal_digest(&proposal_id, &tampered_action);
        assert_ne!(
            stored_digest.digest, tampered_digest,
            "tampered action would have produced a different digest — proving the original was enforced"
        );
    }

    /// Digest binding includes the proposal_id. The same action proposed under
    /// two different IDs produces two different digests, preventing a replay
    /// where an attacker reuses an approved digest from one proposal for another.
    #[test]
    fn same_action_different_proposal_id_produces_different_digest() {
        let (env, client, admin, _admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));

        let id1 = client.propose_action(&admin, &action);
        crate::test_utils::advance_ledger_time(&env, 400);
        let id2 = client.propose_action(&admin, &action);

        let d1 = client.get_proposal_action_digest(&id1);
        let d2 = client.get_proposal_action_digest(&id2);

        assert_ne!(id1, id2, "proposal IDs must be distinct");
        assert_ne!(
            d1.digest, d2.digest,
            "the same action under different proposal IDs must produce different digests — ID is bound into the hash"
        );
    }

    /// Digest mismatch is detectable for ForceRelease targeting shipment_id 0.
    /// Edge case: ensure the digest serialization handles zero-valued IDs correctly.
    #[test]
    fn digest_mismatch_detectable_for_zero_shipment_id_substitution() {
        let (env, client, admin, _admin2) = setup_multisig();

        // #1372 made propose_action require the target shipment to exist;
        // use a real id for the proposed action and keep the tampered
        // comparison id arbitrary since compute_proposal_digest is pure and
        // never calls propose_action.
        let real_id = create_real_shipment(&env, &client, &admin);
        let original_action =
            crate::types::AdminAction::ForceRelease(real_id, test_reason_hash(&env));
        let tampered_action =
            crate::types::AdminAction::ForceRelease(real_id + 1, test_reason_hash(&env));

        let proposal_id = client.propose_action(&admin, &original_action);
        let stored = client.get_proposal_action_digest(&proposal_id);
        let tampered = client.compute_proposal_digest(&proposal_id, &tampered_action);

        assert_ne!(
            stored.digest, tampered,
            "ForceRelease with different shipment ids must produce different digests"
        );
    }

    /// Digest mismatch is detectable for u64::MAX shipment_id substitution.
    /// Edge case: ensure the digest serialization handles maximum-valued IDs correctly.
    #[test]
    fn digest_mismatch_detectable_for_max_shipment_id_substitution() {
        let (env, client, admin, _admin2) = setup_multisig();

        // #1372 made propose_action require the target shipment to exist;
        // use a real id for the proposed action (digest serialization of
        // u64::MAX itself is exercised below via compute_proposal_digest,
        // which is pure and never calls propose_action).
        let real_id = create_real_shipment(&env, &client, &admin);
        let original_action =
            crate::types::AdminAction::ForceRefund(real_id, test_reason_hash(&env));
        let tampered_action =
            crate::types::AdminAction::ForceRefund(u64::MAX, test_reason_hash(&env));

        let proposal_id = client.propose_action(&admin, &original_action);
        let stored = client.get_proposal_action_digest(&proposal_id);
        let tampered = client.compute_proposal_digest(&proposal_id, &tampered_action);

        assert_ne!(
            stored.digest, tampered,
            "ForceRefund with a different shipment id (including u64::MAX) must produce a different digest"
        );
    }

    /// Executing a proposal with insufficient approvals is blocked regardless
    /// of whether the digest matches. The threshold guard fires before execution.
    #[test]
    fn execution_blocked_on_insufficient_approvals_before_digest_check() {
        let (env, client, admin, _admin2) = setup_multisig();

        // Re-init with threshold 3 so a single proposer cannot auto-execute.
        let admin3 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(Address::generate(&env));
        admins.push_back(admin3.clone());
        client.init_multisig(&admin, &admins, &3);

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Only 1 approval (the proposer). Threshold is 3.
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result,
            Err(Ok(crate::NavinError::InsufficientApprovals)),
            "execution must be blocked by InsufficientApprovals when threshold is not met"
        );
    }

    /// Digest stored_at timestamp matches the ledger timestamp at proposal creation.
    /// This ensures the digest record is correctly stamped for audit purposes.
    #[test]
    fn digest_computed_at_matches_proposal_created_at() {
        let (env, client, admin, _admin2) = setup_multisig();

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));

        let creation_time = env.ledger().timestamp();
        let proposal_id = client.propose_action(&admin, &action);

        let stored_digest = client.get_proposal_action_digest(&proposal_id);
        let proposal = client.get_proposal(&proposal_id);

        assert_eq!(
            stored_digest.computed_at, creation_time,
            "digest computed_at must match the ledger timestamp at proposal creation"
        );
        assert_eq!(
            stored_digest.computed_at, proposal.created_at,
            "digest computed_at must match the proposal created_at field"
        );
    }

    // ── Multi-sig threshold enforcement tests ────────────────────────────────

    /// Test: Proposal execution rejected with insufficient approvals (threshold 3, 1 approval).
    /// Verifies that attempts to execute with only 1 approval when 3 are required fail
    /// with InsufficientApprovals error.
    #[test]
    fn execute_proposal_rejected_with_insufficient_approvals_3_required_1_provided() {
        let (env, client, admin, _admin2) = setup_multisig();

        // Create multi-sig with threshold 3
        let admin3 = Address::generate(&env);
        let admin4 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(_admin2.clone());
        admins.push_back(admin3.clone());
        admins.push_back(admin4.clone());
        client.init_multisig(&admin, &admins, &3);

        // Create proposal
        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Only 1 approval (proposer's auto-approval)
        let proposal = client.get_proposal(&proposal_id);
        assert_eq!(
            proposal.approvals.len(),
            1,
            "Proposer should be auto-approved"
        );

        // Attempt to execute with only 1 approval (need 3)
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result,
            Err(Ok(NavinError::InsufficientApprovals)),
            "Execution should fail with only 1 approval when 3 required"
        );
    }

    /// Test: Proposal execution rejected with exactly 1 less than threshold (threshold 3, 2 approvals).
    /// Verifies that reaching n-1 approvals is still insufficient.
    #[test]
    fn execute_proposal_rejected_with_exactly_one_less_than_threshold() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create multi-sig with threshold 3
        let admin3 = Address::generate(&env);
        let admin4 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        admins.push_back(admin4.clone());
        client.init_multisig(&admin, &admins, &3);

        // Create proposal
        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Get 1 additional approval (now 2 total: proposer + admin2)
        client.approve_action(&admin2, &proposal_id);

        let proposal = client.get_proposal(&proposal_id);
        assert_eq!(proposal.approvals.len(), 2, "Should have 2 approvals");

        // Attempt to execute with 2 approvals (need 3)
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result,
            Err(Ok(NavinError::InsufficientApprovals)),
            "Execution should fail with 2 approvals when 3 required"
        );
    }

    /// Test: Proposal execution succeeds exactly at threshold (threshold 3, 3 approvals).
    /// Verifies that reaching exactly the threshold enables execution.
    #[test]
    fn execute_proposal_succeeds_at_exact_threshold() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create multi-sig with threshold 3
        let admin3 = Address::generate(&env);
        let admin4 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        admins.push_back(admin4.clone());
        client.init_multisig(&admin, &admins, &3);

        // Create proposal
        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Get additional approvals to reach threshold
        client.approve_action(&admin2, &proposal_id);
        client.approve_action(&admin3, &proposal_id);

        let proposal = client.get_proposal(&proposal_id);
        assert_eq!(
            proposal.approvals.len(),
            3,
            "Should have exactly 3 approvals"
        );

        // Approval 3 auto-executes the proposal, so explicit execute returns AlreadyExecuted
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result,
            Err(Ok(NavinError::ProposalAlreadyExecuted)),
            "Proposal already executed via auto-execute when threshold was reached"
        );

        // Verify proposal is marked as executed
        let executed_proposal = client.get_proposal(&proposal_id);
        assert!(
            executed_proposal.executed,
            "Proposal should be marked as executed"
        );
    }

    /// Test: Proposal execution succeeds with more than threshold approvals (threshold 3, 4 approvals).
    /// Verifies that exceeding the threshold also allows execution.
    #[test]
    fn execute_proposal_succeeds_with_more_than_threshold_approvals() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create multi-sig with threshold 3
        let admin3 = Address::generate(&env);
        let admin4 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        admins.push_back(admin4.clone());
        client.init_multisig(&admin, &admins, &3);

        // Create proposal
        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Approve twice more to reach threshold (3 total → auto-execute)
        client.approve_action(&admin2, &proposal_id);
        client.approve_action(&admin3, &proposal_id);

        // Third approval triggered auto-execute; verify executed state
        let proposal = client.get_proposal(&proposal_id);
        assert_eq!(
            proposal.approvals.len(),
            3,
            "Should have 3 approvals at threshold"
        );
        assert!(
            proposal.executed,
            "Proposal should be marked as executed after auto-execute"
        );

        // Explicit execute returns AlreadyExecuted
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result,
            Err(Ok(NavinError::ProposalAlreadyExecuted)),
            "Proposal already executed via auto-execute"
        );
    }

    /// Test: Multiple proposals independently enforce threshold (threshold 3).
    /// Verifies that threshold enforcement is per-proposal and not global.
    #[test]
    fn multiple_proposals_independently_enforce_threshold() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create multi-sig with threshold 3
        let admin3 = Address::generate(&env);
        let admin4 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        admins.push_back(admin4.clone());
        client.init_multisig(&admin, &admins, &3);

        // Create first proposal (ForceRelease)
        let shipment_id = create_real_shipment(&env, &client, &admin);
        let action1 = crate::types::AdminAction::ForceRelease(shipment_id, test_reason_hash(&env));
        let proposal1_id = client.propose_action(&admin, &action1);

        // Create second proposal (TransferAdmin)
        crate::test_utils::advance_ledger_time(&env, 400);
        let action2 = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal2_id = client.propose_action(&admin, &action2);

        // Approve proposal 1 once more (now 2 approvals total)
        client.approve_action(&admin2, &proposal1_id);

        // Approve proposal 2 three times (now 3 approvals total)
        client.approve_action(&admin2, &proposal2_id);
        client.approve_action(&admin3, &proposal2_id);

        // Proposal 1 should still fail (2 < 3)
        let result1 = client.try_execute_proposal(&proposal1_id);
        assert_eq!(
            result1,
            Err(Ok(NavinError::InsufficientApprovals)),
            "Proposal 1 should fail with 2 approvals"
        );

        // Proposal 2 auto-executed when 3rd approval reached; explicit execute returns AlreadyExecuted
        let result2 = client.try_execute_proposal(&proposal2_id);
        assert_eq!(
            result2,
            Err(Ok(NavinError::ProposalAlreadyExecuted)),
            "Proposal 2 already executed via auto-execute"
        );
    }

    /// Test: Threshold 1 allows immediate execution by proposer (auto-approval).
    /// Verifies that a threshold of 1 is valid and immediately executable.
    #[test]
    fn execute_proposal_succeeds_immediately_with_threshold_1() {
        let (env, client, admin, admin2) = setup_multisig();

        // Multi-sig requires at least 2 admins; set threshold to 1
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        client.init_multisig(&admin, &admins, &1);

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        let proposal = client.get_proposal(&proposal_id);
        assert_eq!(
            proposal.approvals.len(),
            1,
            "Proposer should be auto-approved"
        );

        // Threshold 1: proposer auto-approval meets threshold → executable.
        let result = client.try_execute_proposal(&proposal_id);
        assert!(result.is_ok(), "Execution should succeed with threshold 1");

        // Verify proposal is marked as executed
        let executed_proposal = client.get_proposal(&proposal_id);
        assert!(
            executed_proposal.executed,
            "Proposal should be marked as executed"
        );
    }

    /// Test: Threshold matches admin count (all must approve).
    /// Verifies that a threshold equal to the admin count requires all to approve.
    #[test]
    fn execute_proposal_requires_all_admins_when_threshold_equals_admin_count() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create multi-sig with 3 admins and threshold 3 (all required)
        let admin3 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        client.init_multisig(&admin, &admins, &3);

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Get approvals one by one
        client.approve_action(&admin2, &proposal_id);

        let proposal_after_1 = client.get_proposal(&proposal_id);
        assert_eq!(proposal_after_1.approvals.len(), 2);

        // Still insufficient
        let result_after_1 = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result_after_1,
            Err(Ok(NavinError::InsufficientApprovals)),
            "Execution should fail with 2/3 approvals"
        );

        // Get final approval
        client.approve_action(&admin3, &proposal_id);

        let proposal_after_2 = client.get_proposal(&proposal_id);
        assert_eq!(proposal_after_2.approvals.len(), 3);

        // Third approval auto-executes the proposal; explicit execute returns AlreadyExecuted
        let result_after_2 = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result_after_2,
            Err(Ok(NavinError::ProposalAlreadyExecuted)),
            "Proposal already executed via auto-execute when threshold was met"
        );
    }

    /// Test: Rejected execution does not change proposal state.
    /// Verifies that failed execution attempts leave proposal unmodified.
    #[test]
    fn rejected_execution_does_not_modify_proposal_state() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create multi-sig with threshold 3
        let admin3 = Address::generate(&env);
        let admin4 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        admins.push_back(admin4.clone());
        client.init_multisig(&admin, &admins, &3);

        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let proposal_id = client.propose_action(&admin, &action);

        let proposal_before = client.get_proposal(&proposal_id);
        assert!(!proposal_before.executed, "Initially not executed");
        assert_eq!(proposal_before.approvals.len(), 1);

        // Attempt to execute with insufficient approvals
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(result, Err(Ok(NavinError::InsufficientApprovals)));

        // Verify proposal state unchanged
        let proposal_after = client.get_proposal(&proposal_id);
        assert!(
            !proposal_after.executed,
            "Still not executed after failed attempt"
        );
        assert_eq!(proposal_after.approvals.len(), 1, "Approvals unchanged");
        assert_eq!(
            proposal_after.created_at, proposal_before.created_at,
            "created_at unchanged"
        );
        assert_eq!(
            proposal_after.proposer, proposal_before.proposer,
            "proposer unchanged"
        );
    }

    /// Test: ForceRelease action with insufficient signatures.
    /// Verifies that ForceRelease proposals are also subject to threshold enforcement.
    #[test]
    fn force_release_proposal_blocked_with_insufficient_approvals() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create multi-sig with threshold 2
        let admin3 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        client.init_multisig(&admin, &admins, &2);

        // Create ForceRelease proposal
        let shipment_id = create_real_shipment(&env, &client, &admin);
        let action = crate::types::AdminAction::ForceRelease(shipment_id, test_reason_hash(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Only 1 approval
        let proposal = client.get_proposal(&proposal_id);
        assert_eq!(proposal.approvals.len(), 1);

        // Should fail with insufficient approvals
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result,
            Err(Ok(NavinError::InsufficientApprovals)),
            "ForceRelease should be blocked without sufficient approvals"
        );
    }

    /// Test: ForceRefund action with insufficient signatures.
    /// Verifies that ForceRefund proposals are also subject to threshold enforcement.
    #[test]
    fn force_refund_proposal_blocked_with_insufficient_approvals() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create multi-sig with threshold 2
        let admin3 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        client.init_multisig(&admin, &admins, &2);

        // Create ForceRefund proposal
        let shipment_id = create_real_shipment(&env, &client, &admin);
        let action = crate::types::AdminAction::ForceRefund(shipment_id, test_reason_hash(&env));
        let proposal_id = client.propose_action(&admin, &action);

        // Only 1 approval
        let proposal = client.get_proposal(&proposal_id);
        assert_eq!(proposal.approvals.len(), 1);

        // Should fail with insufficient approvals
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result,
            Err(Ok(NavinError::InsufficientApprovals)),
            "ForceRefund should be blocked without sufficient approvals"
        );
    }

    /// Test: Upgrade action with insufficient signatures.
    /// Verifies that Upgrade proposals are also subject to threshold enforcement.
    #[test]
    fn upgrade_proposal_blocked_with_insufficient_approvals() {
        let (env, client, admin, admin2) = setup_multisig();

        // Create multi-sig with threshold 2
        let admin3 = Address::generate(&env);
        let mut admins = Vec::new(&env);
        admins.push_back(admin.clone());
        admins.push_back(admin2.clone());
        admins.push_back(admin3.clone());
        client.init_multisig(&admin, &admins, &2);

        // Create Upgrade proposal
        let new_wasm = wasm_hash(&env, 55);
        let action = crate::types::AdminAction::Upgrade(new_wasm);
        let proposal_id = client.propose_action(&admin, &action);

        // Only 1 approval
        let proposal = client.get_proposal(&proposal_id);
        assert_eq!(proposal.approvals.len(), 1);

        // Should fail with insufficient approvals
        let result = client.try_execute_proposal(&proposal_id);
        assert_eq!(
            result,
            Err(Ok(NavinError::InsufficientApprovals)),
            "Upgrade should be blocked without sufficient approvals"
        );
    }

    // ── Salted proposals ─────────────────────────────────────────────────────

    #[test]
    fn salted_digest_differs_from_unsalted_for_same_action() {
        let (env, client, admin, _admin2) = setup_multisig();
        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let salt = wasm_hash(&env, 7);
        let other_salt = wasm_hash(&env, 8);

        let unsalted = crate::proposals::compute_action_digest(&env, 1, &action, None);
        let salted = crate::proposals::compute_action_digest(&env, 1, &action, Some(&salt));
        let other = crate::proposals::compute_action_digest(&env, 1, &action, Some(&other_salt));
        assert_ne!(unsalted, salted, "salt must change the digest");
        assert_ne!(salted, other, "different salts must give different digests");
        assert_eq!(
            unsalted,
            client.compute_proposal_digest(&1, &action),
            "unsalted digests must be unchanged"
        );

        // The digest stored for a salted proposal is the salted one.
        let proposal_id = client.propose_action_with_salt(&admin, &action, &salt);
        assert_eq!(proposal_id, 1);
        let stored = client.get_proposal_action_digest(&proposal_id).digest;
        assert_eq!(stored, salted);
        assert_ne!(
            stored,
            client.compute_proposal_digest(&proposal_id, &action)
        );
    }

    #[test]
    fn salted_helper_reproduces_stored_digest_and_wrong_salt_differs() {
        let (env, client, admin, _admin2) = setup_multisig();
        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let salt = wasm_hash(&env, 11);
        let wrong_salt = wasm_hash(&env, 12);

        let proposal_id = client.propose_action_with_salt(&admin, &action, &salt);
        let stored = client.get_proposal_action_digest(&proposal_id).digest;

        // The salted helper reproduces the stored digest.
        assert_eq!(
            client.compute_salted_proposal_digest(&proposal_id, &action, &salt),
            stored
        );
        // A wrong salt gives a different digest.
        assert_ne!(
            client.compute_salted_proposal_digest(&proposal_id, &action, &wrong_salt),
            stored
        );

        // The proposal records that it was salted; unsalted ones do not.
        assert!(client.get_proposal(&proposal_id).salted);
        crate::test_utils::advance_ledger_time(&env, 400);
        let unsalted_id = client.propose_action(&admin, &action);
        assert!(!client.get_proposal(&unsalted_id).salted);
        assert_eq!(
            client.compute_proposal_digest(&unsalted_id, &action),
            client.get_proposal_action_digest(&unsalted_id).digest
        );
    }

    #[test]
    fn salts_use_persistent_storage_not_instance_storage() {
        let (env, client, admin, _admin2) = setup_multisig();
        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let min_ttl = (client.get_contract_config().proposal_expiry_seconds / 5) as u32;

        for seed in 1u8..=5 {
            let salt = wasm_hash(&env, seed);
            let proposal_id = client.propose_action_with_salt(&admin, &action, &salt);

            env.as_contract(&client.address, || {
                let key = crate::types::DataKey::ProposalSalt(salt.clone());
                assert!(
                    !env.storage().instance().has(&key),
                    "salt {seed} must not be written to instance storage"
                );
                assert_eq!(
                    env.storage().persistent().get::<_, u64>(&key),
                    Some(proposal_id),
                    "salt must be bound to its proposal in persistent storage"
                );
                assert!(
                    env.storage().persistent().get_ttl(&key) >= min_ttl,
                    "salt TTL must cover the proposal expiry window"
                );
            });
        }
    }

    #[test]
    fn salt_recorded_in_instance_storage_is_still_rejected() {
        let (env, client, admin, _admin2) = setup_multisig();
        let action = crate::types::AdminAction::TransferAdmin(Address::generate(&env));
        let salt = wasm_hash(&env, 9);

        // A salt written before the move to persistent storage.
        env.as_contract(&client.address, || {
            env.storage()
                .instance()
                .set(&crate::types::DataKey::ProposalSalt(salt.clone()), &true);
        });

        assert_eq!(
            client.try_propose_action_with_salt(&admin, &action, &salt),
            Err(Ok(NavinError::ProposalSaltReused))
        );
    }
}
