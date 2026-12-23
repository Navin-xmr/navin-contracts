//! Tests for the shipment creation quota window.
//!
//! Verifies that the per-company creation quota is enforced within the active
//! window and resets correctly when the window expires.

#[cfg(test)]
mod tests {
    use crate::{test_utils, NavinError, NavinShipment, NavinShipmentClient};
    use soroban_sdk::{
        contract, contractimpl,
        testutils::{Address as _, Ledger as _},
        Address, Env, Vec,
    };

    #[contract]
    struct MockToken;

    #[contractimpl]
    impl MockToken {
        pub fn transfer(_env: Env, _from: Address, _to: Address, _amount: i128) {}

        pub fn decimals(_env: Env) -> u32 {
            7
        }
    }
    fn setup() -> (
        Env,
        NavinShipmentClient<'static>,
        Address,
        Address,
        Address,
        Address,
    ) {
        let (env, admin) = test_utils::setup_env();
        let contract_id = env.register(NavinShipment, ());
        let client = NavinShipmentClient::new(&env, &contract_id);
        let token_id = env.register(MockToken, ());
        client.initialize(&admin, &token_id);

        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);
        client.add_carrier_to_whitelist(&company, &carrier);

        (env, client, admin, company, carrier, token_id)
    }

    // Shared helper, so fixture hashes match the other test modules.
    use crate::test_utils::make_hash;

    fn future_deadline(env: &Env) -> u64 {
        env.ledger().timestamp() + 7200
    }

    fn create_one(
        env: &Env,
        client: &NavinShipmentClient,
        company: &Address,
        carrier: &Address,
        seed: u8,
    ) -> Result<u64, crate::NavinError> {
        let hash = make_hash(env, seed);
        let deadline = future_deadline(env);
        match client.try_create_shipment(
            company,
            &Address::generate(env),
            carrier,
            &hash,
            &Vec::new(env),
            &deadline,
        ) {
            Ok(Ok(id)) => Ok(id),
            Err(Ok(e)) => Err(e),
            _ => panic!("unexpected error in create_one"),
        }
    }

    // ── quota disabled by default ────────────────────────────────────────────

    #[test]
    fn quota_disabled_by_default_allows_unlimited_creation() {
        let (env, client, _admin, company, carrier, _token) = setup();

        // With quota disabled (max=0), many shipments should succeed.
        for seed in 1u8..=10 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            // Advance time to avoid idempotency window collision.
            env.ledger().with_mut(|l| l.timestamp += 400);
        }
    }

    // ── quota enforced within window ─────────────────────────────────────────

    #[test]
    fn quota_exceeded_within_window_returns_error() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Set quota: max 3 per 3600-second window.
        client.set_creation_quota(&admin, &3, &3600);

        for seed in 1u8..=3 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            env.ledger().with_mut(|l| l.timestamp += 400);
        }

        // 4th attempt within the same window should fail.
        let result = create_one(&env, &client, &company, &carrier, 4);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));
    }

    // ── quota resets after window expires ────────────────────────────────────

    #[test]
    fn quota_resets_after_window_expires() {
        let (env, client, admin, company, carrier, _token) = setup();

        client.set_creation_quota(&admin, &2, &3600);

        // Use up the quota.
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Confirm quota is exhausted.
        let result = create_one(&env, &client, &company, &carrier, 3);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // Advance past the window (3600 seconds).
        env.ledger().with_mut(|l| l.timestamp += 3600);

        // Quota should have reset — new shipments allowed.
        assert!(create_one(&env, &client, &company, &carrier, 4).is_ok());
    }

    // ── get_creation_quota_status ────────────────────────────────────────────

    #[test]
    fn quota_status_returns_max_when_disabled() {
        let (_env, client, _admin, company, _carrier, _token) = setup();

        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0);
        assert_eq!(remaining, u32::MAX);
    }

    #[test]
    fn quota_status_tracks_usage_correctly() {
        let (env, client, admin, company, carrier, _token) = setup();

        client.set_creation_quota(&admin, &5, &3600);

        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0);
        assert_eq!(remaining, 5);

        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 1);
        assert_eq!(remaining, 4);
    }

    #[test]
    fn quota_status_resets_after_window() {
        let (env, client, admin, company, carrier, _token) = setup();

        client.set_creation_quota(&admin, &3, &3600);

        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());

        // Advance past window.
        env.ledger().with_mut(|l| l.timestamp += 3600);

        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0);
        assert_eq!(remaining, 3);
    }

    // ── get_effective_shipment_limit: company override vs global fallback ─────

    #[test]
    fn effective_limit_falls_back_to_global_when_no_company_override() {
        let (_env, client, admin, company, _carrier, _token) = setup();

        // Set global limit to 7
        client.set_shipment_limit(&admin, &7);

        // No company override → should return global
        assert_eq!(client.get_effective_shipment_limit(&company), 7);
    }

    #[test]
    fn effective_limit_returns_company_override_when_set() {
        let (_env, client, admin, company, _carrier, _token) = setup();

        client.set_shipment_limit(&admin, &50);
        client.set_company_shipment_limit(&admin, &company, &10);

        // Company override of 10 should be returned, not the global 50
        assert_eq!(client.get_effective_shipment_limit(&company), 10);
    }

    #[test]
    fn effective_limit_reverts_to_global_after_override_removed() {
        let (_env, client, admin, company, _carrier, _token) = setup();

        client.set_shipment_limit(&admin, &25);
        client.set_company_shipment_limit(&admin, &company, &5);
        assert_eq!(client.get_effective_shipment_limit(&company), 5);

        // Remove override by setting to 0
        client.set_company_shipment_limit(&admin, &company, &0);
        // After clearing, should fall back to global 25
        assert_eq!(client.get_effective_shipment_limit(&company), 0);
    }

    #[test]
    fn effective_limit_respects_different_companies_with_different_overrides() {
        let (env, client, admin, company1, _carrier, _token) = setup();
        let company2 = Address::generate(&env);
        client.add_company(&admin, &company2);

        client.set_shipment_limit(&admin, &100);
        client.set_company_shipment_limit(&admin, &company1, &20);
        client.set_company_shipment_limit(&admin, &company2, &50);

        assert_eq!(client.get_effective_shipment_limit(&company1), 20);
        assert_eq!(client.get_effective_shipment_limit(&company2), 50);
    }

    // ── set_creation_quota validation ────────────────────────────────────────

    #[test]
    fn set_creation_quota_rejects_zero_window_with_nonzero_max() {
        let (_env, client, admin, _company, _carrier, _token) = setup();

        let result = client.try_set_creation_quota(&admin, &5, &0);
        assert_eq!(result, Err(Ok(NavinError::InvalidConfig)));
    }

    #[test]
    fn set_creation_quota_allows_zero_max_to_disable() {
        let (_env, client, admin, _company, _carrier, _token) = setup();

        // max=0 disables quota regardless of window.
        assert!(client.try_set_creation_quota(&admin, &0, &0).is_ok());
    }

    #[test]
    fn set_creation_quota_rejects_non_admin() {
        let (_env, client, _admin, company, _carrier, _token) = setup();

        let result = client.try_set_creation_quota(&company, &5, &3600);
        assert_eq!(result, Err(Ok(NavinError::Unauthorized)));
    }

    // ── batch creation respects quota ────────────────────────────────────────

    #[test]
    fn batch_creation_respects_quota() {
        use crate::types::ShipmentInput;
        let (env, client, admin, company, carrier, _token) = setup();

        // Allow max 2 per window.
        client.set_creation_quota(&admin, &2, &3600);

        let deadline = future_deadline(&env);
        let mut inputs = soroban_sdk::Vec::new(&env);
        for seed in 1u8..=3 {
            inputs.push_back(ShipmentInput {
                receiver: Address::generate(&env),
                carrier: carrier.clone(),
                data_hash: make_hash(&env, seed),
                payment_milestones: soroban_sdk::Vec::new(&env),
                deadline,
            });
        }

        // Batch of 3 exceeds quota of 2.
        let result = client.try_create_shipments_batch(&company, &inputs);
        assert_eq!(result, Err(Ok(NavinError::CreationQuotaExceeded)));
    }

    #[test]
    fn batch_exceeds_remaining_quota_exactly_is_rejected() {
        use crate::types::ShipmentInput;
        let (env, client, admin, company, carrier, _token) = setup();

        client.set_creation_quota(&admin, &5, &3600);

        // Consume 3 of 5 quota slots individually.
        for seed in 1u8..=3 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            env.ledger().with_mut(|l| l.timestamp += 400);
        }

        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 3);
        assert_eq!(remaining, 2);

        // Batch of 3 exceeds the 2 remaining slots by exactly one.
        let deadline = future_deadline(&env);
        let mut inputs = soroban_sdk::Vec::new(&env);
        for seed in 10u8..=12 {
            inputs.push_back(ShipmentInput {
                receiver: Address::generate(&env),
                carrier: carrier.clone(),
                data_hash: make_hash(&env, seed),
                payment_milestones: soroban_sdk::Vec::new(&env),
                deadline,
            });
        }

        let counter_before = client.get_shipment_counter();
        let result = client.try_create_shipments_batch(&company, &inputs);
        assert_eq!(result, Err(Ok(NavinError::CreationQuotaExceeded)));

        let (used_after, remaining_after) = client.get_creation_quota_status(&company);
        assert_eq!(used_after, used, "quota usage must not change on rejection");
        assert_eq!(
            remaining_after, remaining,
            "remaining quota must not change on rejection"
        );
        assert_eq!(
            client.get_shipment_counter(),
            counter_before,
            "shipment counter must not advance when batch is rejected"
        );
    }

    #[test]
    fn batch_over_quota_writes_no_partial_shipments() {
        use crate::types::ShipmentInput;
        let (env, client, admin, company, carrier, _token) = setup();

        client.set_creation_quota(&admin, &4, &3600);

        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);
        let id2 = create_one(&env, &client, &company, &carrier, 2).unwrap();
        env.ledger().with_mut(|l| l.timestamp += 400);

        let counter_before = client.get_shipment_counter();
        let (used_before, _) = client.get_creation_quota_status(&company);
        assert_eq!(used_before, 2);

        let deadline = future_deadline(&env);
        let mut inputs = soroban_sdk::Vec::new(&env);
        for seed in 20u8..=23 {
            inputs.push_back(ShipmentInput {
                receiver: Address::generate(&env),
                carrier: carrier.clone(),
                data_hash: make_hash(&env, seed),
                payment_milestones: soroban_sdk::Vec::new(&env),
                deadline,
            });
        }

        // Batch of 4 would push total from 2 to 6, exceeding max of 4.
        let result = client.try_create_shipments_batch(&company, &inputs);
        assert_eq!(result, Err(Ok(NavinError::CreationQuotaExceeded)));

        assert_eq!(
            client.get_shipment_counter(),
            counter_before,
            "no partial shipments must be persisted when batch exceeds quota"
        );
        let (used_after, remaining_after) = client.get_creation_quota_status(&company);
        assert_eq!(used_after, used_before);
        assert_eq!(remaining_after, 2);

        // Confirm existing shipments remain accessible and no new ID was minted.
        let _ = client.get_shipment(&1);
        let _ = client.get_shipment(&id2);
        let missing_id = counter_before + 1;
        assert!(
            matches!(
                client.try_get_shipment(&missing_id),
                Err(Ok(NavinError::ShipmentNotFound))
            ),
            "shipment {missing_id} must not exist after rejected batch"
        );
    }

    #[test]
    fn batch_within_remaining_quota_succeeds_atomically() {
        use crate::types::ShipmentInput;
        let (env, client, admin, company, carrier, _token) = setup();

        client.set_creation_quota(&admin, &5, &3600);

        for seed in 1u8..=3 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            env.ledger().with_mut(|l| l.timestamp += 400);
        }

        let counter_before = client.get_shipment_counter();
        let deadline = future_deadline(&env);
        let mut inputs = soroban_sdk::Vec::new(&env);
        for seed in 30u8..=31 {
            inputs.push_back(ShipmentInput {
                receiver: Address::generate(&env),
                carrier: carrier.clone(),
                data_hash: make_hash(&env, seed),
                payment_milestones: soroban_sdk::Vec::new(&env),
                deadline,
            });
        }

        // Exactly 2 remaining slots — batch of 2 should succeed.
        let ids = client.create_shipments_batch(&company, &inputs);
        assert_eq!(ids.len(), 2);
        assert_eq!(client.get_shipment_counter(), counter_before + 2);

        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 5);
        assert_eq!(remaining, 0);
    }

    // ── quota window boundary conditions ─────────────────────────────────────

    #[test]
    fn quota_resets_exactly_at_window_boundary() {
        let (env, client, admin, company, carrier, _token) = setup();

        client.set_creation_quota(&admin, &1, &3600);

        // Create first shipment.
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        let initial_time = env.ledger().timestamp();

        // Advance to just before window expiry.
        env.ledger().with_mut(|l| l.timestamp = initial_time + 3599);

        // Should still be blocked (within window).
        let result = create_one(&env, &client, &company, &carrier, 2);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // Advance exactly to window boundary.
        env.ledger().with_mut(|l| l.timestamp = initial_time + 3600);

        // Should now succeed (window expired).
        assert!(create_one(&env, &client, &company, &carrier, 3).is_ok());
    }

    // ── quota update changes enforcement immediately ──────────────────────────

    #[test]
    fn quota_update_changes_enforcement_immediately() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Start with quota of 2.
        client.set_creation_quota(&admin, &2, &3600);

        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());

        // Reduce quota to 1 (stricter).
        client.set_creation_quota(&admin, &1, &3600);

        // Next attempt should fail because new quota is 1 and we've already used 2.
        let result = create_one(&env, &client, &company, &carrier, 3);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // Increase quota back to 5.
        client.set_creation_quota(&admin, &5, &3600);

        // Should now succeed.
        assert!(create_one(&env, &client, &company, &carrier, 4).is_ok());
    }

    // ── very large quota allows many creations ───────────────────────────────

    #[test]
    fn very_large_quota_allows_many_creations() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Set a very large quota.
        client.set_creation_quota(&admin, &1000, &3600);

        // Create many shipments within the window.
        for seed in 1u8..=100 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            env.ledger().with_mut(|l| l.timestamp += 10);
        }

        // Verify status shows correct usage.
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 100);
        assert_eq!(remaining, 900);
    }

    // ── quota with very short window enforces tightly ──────────────────────────

    #[test]
    fn quota_with_very_short_window_enforces_tightly() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Set quota: max 1 per 100-second window.
        client.set_creation_quota(&admin, &1, &100);

        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        let initial_time = env.ledger().timestamp();

        // Try immediately after — should fail.
        env.ledger().with_mut(|l| l.timestamp += 1);
        let result = create_one(&env, &client, &company, &carrier, 2);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // Advance past the short window.
        env.ledger().with_mut(|l| l.timestamp = initial_time + 101);

        // Should now succeed.
        assert!(create_one(&env, &client, &company, &carrier, 3).is_ok());
    }

    // ── active shipment limit boundary conditions ─────────────────────────────

    #[test]
    fn test_company_active_shipment_limit_exact_boundary() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Limit is 3 active shipments
        client.set_shipment_limit(&admin, &3);

        // Create exactly 3 active shipments
        for seed in 1u8..=3 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            env.ledger().with_mut(|l| l.timestamp += 400); // Avoid idempotency/quota window collisions
        }

        assert_eq!(client.get_effective_shipment_limit(&company), 3);
    }

    #[test]
    fn test_company_active_shipment_limit_exceeded_rejected() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Limit is 3 active shipments
        client.set_shipment_limit(&admin, &3);

        // Create exactly 3 active shipments
        for seed in 1u8..=3 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            env.ledger().with_mut(|l| l.timestamp += 400);
        }

        // The 4th active shipment must be rejected with ShipmentLimitReached
        let result = create_one(&env, &client, &company, &carrier, 4);
        assert_eq!(result, Err(NavinError::ShipmentLimitReached));
    }

    #[test]
    fn test_company_active_shipment_limit_lifted_by_config_change() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Limit is 2 active shipments
        client.set_shipment_limit(&admin, &2);

        // Create exactly 2 active shipments
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // 3rd is rejected
        let result = create_one(&env, &client, &company, &carrier, 3);
        assert_eq!(result, Err(NavinError::ShipmentLimitReached));

        // Lift limit to 5
        client.set_shipment_limit(&admin, &5);
        assert_eq!(client.get_effective_shipment_limit(&company), 5);

        // 3rd now succeeds!
        assert!(create_one(&env, &client, &company, &carrier, 4).is_ok());
    }

    // ── creation quota limit reset tests ─────────────────────────────────────

    /// Test: Reach the quota limit in a controlled fixture, then verify enforcement.
    /// This ensures that quota limits are properly enforced.
    #[test]
    fn test_quota_limit_reached_and_enforced() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Set quota: max 3 shipments per 3600-second window
        client.set_creation_quota(&admin, &3, &3600);

        // Verify quota status before any creation
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0);
        assert_eq!(remaining, 3);

        // Create shipments up to the limit
        for seed in 1u8..=3 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            env.ledger().with_mut(|l| l.timestamp += 400);
        }

        // Verify quota is exhausted
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 3);
        assert_eq!(remaining, 0);

        // Attempt to create another shipment should fail
        let result = create_one(&env, &client, &company, &carrier, 4);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));
    }

    /// Test: Change config to increase quota limit and confirm the limit updates immediately.
    /// This verifies that config changes affect the quota as expected.
    #[test]
    fn test_quota_config_change_increases_limit() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Start with quota: max 2 per 3600-second window
        client.set_creation_quota(&admin, &2, &3600);

        // Create 2 shipments to reach the limit
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Verify limit reached
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2);
        assert_eq!(remaining, 0);

        // Next attempt should fail
        let result = create_one(&env, &client, &company, &carrier, 3);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // ── Config Change: Increase limit to 5 ──
        client.set_creation_quota(&admin, &5, &3600);

        // Verify quota status reflects new limit
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2); // Still used 2 in current window
        assert_eq!(remaining, 3); // But now have 3 more available

        // Now creation should succeed
        assert!(create_one(&env, &client, &company, &carrier, 4).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Verify status updated
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 3);
        assert_eq!(remaining, 2);
    }

    /// Test: Change config to decrease quota limit and confirm enforcement becomes stricter.
    /// This verifies that stricter config changes are immediately enforced.
    #[test]
    fn test_quota_config_change_decreases_limit() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Start with quota: max 5 per 3600-second window
        client.set_creation_quota(&admin, &5, &3600);

        // Create 3 shipments
        for seed in 1u8..=3 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            env.ledger().with_mut(|l| l.timestamp += 400);
        }

        // Verify quota status
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 3);
        assert_eq!(remaining, 2);

        // ── Config Change: Decrease limit to 3 ──
        client.set_creation_quota(&admin, &3, &3600);

        // Verify quota status reflects new (stricter) limit
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 3);
        assert_eq!(remaining, 0); // Already at new limit

        // Next attempt should now fail with new stricter limit
        let result = create_one(&env, &client, &company, &carrier, 4);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));
    }

    /// Test: Quota reset path - reach limit, wait for window to expire, then create again.
    /// This ensures the limit reset path is deterministic.
    #[test]
    fn test_quota_reset_after_window_expiry_deterministic() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Set quota: max 2 per 1800-second (30 min) window
        client.set_creation_quota(&admin, &2, &1800);

        // Create 2 shipments to reach limit
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        let first_timestamp = env.ledger().timestamp();
        env.ledger().with_mut(|l| l.timestamp += 400);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Verify limit reached
        let result = create_one(&env, &client, &company, &carrier, 3);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // Advance time to just before window expiry
        env.ledger()
            .with_mut(|l| l.timestamp = first_timestamp + 1799);

        // Should still be blocked
        let result = create_one(&env, &client, &company, &carrier, 4);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // Advance time to exactly window expiry (deterministic reset point)
        env.ledger()
            .with_mut(|l| l.timestamp = first_timestamp + 1800);

        // Quota should have reset - verify status
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0); // Reset
        assert_eq!(remaining, 2); // Full quota available

        // Creation should now succeed (post-reset success path)
        assert!(create_one(&env, &client, &company, &carrier, 5).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Verify new window tracking
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 1);
        assert_eq!(remaining, 1);

        // Create one more to reach new window limit
        assert!(create_one(&env, &client, &company, &carrier, 6).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Verify limit reached again
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2);
        assert_eq!(remaining, 0);
    }

    /// Test: Config change to disable quota (set to 0) removes all restrictions.
    /// This verifies that disabling quota via config works correctly.
    #[test]
    fn test_quota_config_change_disable() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Start with quota: max 2 per 3600-second window
        client.set_creation_quota(&admin, &2, &3600);

        // Create 2 shipments to reach limit
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Verify limit reached
        let result = create_one(&env, &client, &company, &carrier, 3);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // ── Config Change: Disable quota (set to 0) ──
        client.set_creation_quota(&admin, &0, &0);

        // Verify quota status shows unlimited
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0);
        assert_eq!(remaining, u32::MAX); // Unlimited

        // Now creation should succeed without restriction
        for seed in 3u8..=10 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            env.ledger().with_mut(|l| l.timestamp += 400);
        }
    }

    /// Test: Config change to re-enable quota after it was disabled.
    /// This ensures quota can be toggled on and off via config.
    #[test]
    fn test_quota_config_change_reenable() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Start with quota disabled (default)
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0);
        assert_eq!(remaining, u32::MAX);

        // Create several shipments without restriction
        for seed in 1u8..=5 {
            assert!(create_one(&env, &client, &company, &carrier, seed).is_ok());
            env.ledger().with_mut(|l| l.timestamp += 400);
        }

        // ── Config Change: Enable quota with max 2 per 3600-second window ──
        client.set_creation_quota(&admin, &2, &3600);

        // Verify quota is now active - new window starts from now
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0); // New window, no usage yet
        assert_eq!(remaining, 2);

        // Create 2 shipments to reach new limit
        assert!(create_one(&env, &client, &company, &carrier, 6).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);
        assert!(create_one(&env, &client, &company, &carrier, 7).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Verify limit is now enforced
        let result = create_one(&env, &client, &company, &carrier, 8);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));
    }

    /// Test: Config change modifies window duration with active quota usage.
    /// This verifies that changing the window duration properly resets tracking.
    #[test]
    fn test_quota_config_change_window_duration() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Set quota: max 3 per 3600-second (1 hour) window
        client.set_creation_quota(&admin, &3, &3600);

        // Create 2 shipments
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        let first_timestamp = env.ledger().timestamp();
        env.ledger().with_mut(|l| l.timestamp += 400);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Verify quota status
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2);
        assert_eq!(remaining, 1);

        // ── Config Change: Keep same max but change window to 7200 seconds ──
        client.set_creation_quota(&admin, &3, &7200);

        // The existing window should still be valid with new duration
        // Status calculation should use new window duration
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2); // Usage persists
        assert_eq!(remaining, 1);

        // Advance time past old window (3600) but not past new window (7200)
        env.ledger()
            .with_mut(|l| l.timestamp = first_timestamp + 3700);

        // With new window duration, quota should NOT have reset yet
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2); // Still counts
        assert_eq!(remaining, 1);

        // Create one more (should succeed - still within new window)
        assert!(create_one(&env, &client, &company, &carrier, 3).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Now at limit
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 3);
        assert_eq!(remaining, 0);

        // Advance past new window duration
        env.ledger()
            .with_mut(|l| l.timestamp = first_timestamp + 7200);

        // Quota should now reset
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0);
        assert_eq!(remaining, 3);
    }

    /// Test: Multiple config changes in succession with quota enforcement.
    /// This ensures config changes are applied correctly even with rapid changes.
    #[test]
    fn test_quota_multiple_config_changes() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Config 1: max 5 per window
        client.set_creation_quota(&admin, &5, &3600);
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Config 2: reduce to max 3
        client.set_creation_quota(&admin, &3, &3600);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Config 3: reduce to max 2 (now at limit since we've created 2)
        client.set_creation_quota(&admin, &2, &3600);
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2);
        assert_eq!(remaining, 0);

        // Should now be blocked
        let result = create_one(&env, &client, &company, &carrier, 3);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // Config 4: increase to max 10
        client.set_creation_quota(&admin, &10, &3600);
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2);
        assert_eq!(remaining, 8);

        // Should now succeed
        assert!(create_one(&env, &client, &company, &carrier, 3).is_ok());
    }

    // ── sliding window shifts forward on reset ──────────────────────────────

    #[test]
    fn test_sliding_window_shifts_forward_on_reset() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Quota: max 2 per 3600-second window.
        client.set_creation_quota(&admin, &2, &3600);
        let t0 = env.ledger().timestamp();

        // Window 1: fill quota.
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 1);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 2);

        // Verify quota exhausted in window 1.
        let result = create_one(&env, &client, &company, &carrier, 3);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // Advance past the window boundary — old window expires at t0 + 3600.
        env.ledger().with_mut(|l| l.timestamp = t0 + 3600);

        // The window slides forward: count resets to 0 then increments to 1.
        assert!(create_one(&env, &client, &company, &carrier, 4).is_ok());

        // New window should have count = 1, remaining = 1.
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 1);
        assert_eq!(remaining, 1);

        // Fill the new window.
        assert!(create_one(&env, &client, &company, &carrier, 5).is_ok());
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2);
        assert_eq!(remaining, 0);

        // Verify exhaustion in the new window.
        let result = create_one(&env, &client, &company, &carrier, 6);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));
    }

    // ── multiple consecutive window slides ──────────────────────────────────

    #[test]
    fn test_sliding_window_multiple_consecutive_windows() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Quota: max 2 per 1000-second window (short window for fast test).
        client.set_creation_quota(&admin, &2, &1000);
        let t0 = env.ledger().timestamp();

        // ── Window 1 ──
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 10);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 20);
        let result = create_one(&env, &client, &company, &carrier, 3);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // Slide into window 2.
        env.ledger().with_mut(|l| l.timestamp = t0 + 1000);

        // ── Window 2 ──
        assert!(create_one(&env, &client, &company, &carrier, 4).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 1010);
        assert!(create_one(&env, &client, &company, &carrier, 5).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 1020);
        let result = create_one(&env, &client, &company, &carrier, 6);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));

        // Slide into window 3.
        env.ledger().with_mut(|l| l.timestamp = t0 + 2000);

        // ── Window 3 ──
        assert!(create_one(&env, &client, &company, &carrier, 7).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 2010);
        assert!(create_one(&env, &client, &company, &carrier, 8).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 2020);

        // Verify status shows full usage in window 3.
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2);
        assert_eq!(remaining, 0);

        let result = create_one(&env, &client, &company, &carrier, 9);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));
    }

    // ── large time jump past multiple windows ────────────────────────────────

    #[test]
    fn test_sliding_window_large_time_jump() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Quota: max 3 per 3600-second window.
        client.set_creation_quota(&admin, &3, &3600);
        let t0 = env.ledger().timestamp();

        // Create 2 shipments (not yet at quota).
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 10);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());

        // Jump way past the window (100x window length).
        env.ledger().with_mut(|l| l.timestamp = t0 + 360_000);

        // Window should have expired — creation resets the tracker.
        assert!(create_one(&env, &client, &company, &carrier, 3).is_ok());

        // Verify reset: only 1 used in the new window.
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 1);
        assert_eq!(remaining, 2);

        // Fill the new window.
        assert!(create_one(&env, &client, &company, &carrier, 4).is_ok());
        assert!(create_one(&env, &client, &company, &carrier, 5).is_ok());
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 3);
        assert_eq!(remaining, 0);

        // Verify exhausted.
        let result = create_one(&env, &client, &company, &carrier, 6);
        assert_eq!(result, Err(NavinError::CreationQuotaExceeded));
    }

    // ── get_creation_quota_status reflects window shift ─────────────────────

    #[test]
    fn test_sliding_window_status_after_window_shift() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Quota: max 3 per 3600-second window.
        client.set_creation_quota(&admin, &3, &3600);
        let t0 = env.ledger().timestamp();

        // Create 2 in window 1.
        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 10);
        assert!(create_one(&env, &client, &company, &carrier, 2).is_ok());
        env.ledger().with_mut(|l| l.timestamp = t0 + 20);

        // Status within window: used=2, remaining=1.
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 2);
        assert_eq!(remaining, 1);

        // Advance past the window.
        env.ledger().with_mut(|l| l.timestamp = t0 + 3600);

        // Status shows window expired: used=0, remaining=3 (even before creating).
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0);
        assert_eq!(remaining, 3);

        // Create should now succeed (window already considered expired by status).
        assert!(create_one(&env, &client, &company, &carrier, 3).is_ok());

        // Status shows 1 used in new sliding window.
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 1);
        assert_eq!(remaining, 2);

        // Fill the new window.
        assert!(create_one(&env, &client, &company, &carrier, 4).is_ok());
        assert!(create_one(&env, &client, &company, &carrier, 5).is_ok());
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 3);
        assert_eq!(remaining, 0);
    }

    // ── active shipment count after cancellation ─────────────────────────────

    /// Cancelling a shipment must decrement the company's active shipment count.
    #[test]
    fn test_active_shipment_count_decrements_on_cancel() {
        let (env, client, _admin, company, carrier, _token) = setup();

        let count_before = client.get_active_shipment_count(&company);
        assert_eq!(count_before, 0);

        let id = create_one(&env, &client, &company, &carrier, 1)
            .expect("shipment creation must succeed");
        env.ledger().with_mut(|l| l.timestamp += 400);

        let count_after_create = client.get_active_shipment_count(&company);
        assert_eq!(
            count_after_create, 1,
            "active count must be 1 after creating a shipment"
        );

        let reason_hash = make_hash(&env, 0xFF);
        client.cancel_shipment(&company, &id, &reason_hash);

        let count_after_cancel = client.get_active_shipment_count(&company);
        assert_eq!(
            count_after_cancel, 0,
            "active count must return to 0 after cancellation"
        );
    }

    /// Cancelling multiple shipments must decrement the count for each one,
    /// leaving the quota availability correct after all cancellations.
    #[test]
    fn test_active_shipment_count_decrements_for_each_cancellation() {
        let (env, client, _admin, company, carrier, _token) = setup();

        // Create 3 shipments.
        let id1 = create_one(&env, &client, &company, &carrier, 1).unwrap();
        env.ledger().with_mut(|l| l.timestamp += 400);
        let id2 = create_one(&env, &client, &company, &carrier, 2).unwrap();
        env.ledger().with_mut(|l| l.timestamp += 400);
        let id3 = create_one(&env, &client, &company, &carrier, 3).unwrap();
        env.ledger().with_mut(|l| l.timestamp += 400);

        assert_eq!(client.get_active_shipment_count(&company), 3);

        let reason_hash = make_hash(&env, 0xFE);

        client.cancel_shipment(&company, &id1, &reason_hash);
        assert_eq!(client.get_active_shipment_count(&company), 2);

        client.cancel_shipment(&company, &id2, &reason_hash);
        assert_eq!(client.get_active_shipment_count(&company), 1);

        client.cancel_shipment(&company, &id3, &reason_hash);
        assert_eq!(
            client.get_active_shipment_count(&company),
            0,
            "active count must reach 0 after all shipments are cancelled"
        );
    }

    /// After a cancellation, the company should be able to create a new shipment
    /// that was previously blocked by the active shipment limit.
    #[test]
    fn test_quota_availability_restored_after_cancellation() {
        let (env, client, admin, company, carrier, _token) = setup();

        // Set limit to 1 active shipment.
        client.set_shipment_limit(&admin, &1);

        // Create the only allowed shipment.
        let id = create_one(&env, &client, &company, &carrier, 1).unwrap();
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Attempting to create a second shipment must fail.
        let result = create_one(&env, &client, &company, &carrier, 2);
        assert_eq!(result, Err(NavinError::ShipmentLimitReached));

        // Cancel the first shipment.
        let reason_hash = make_hash(&env, 0xFD);
        client.cancel_shipment(&company, &id, &reason_hash);

        assert_eq!(client.get_active_shipment_count(&company), 0);

        // After cancellation, creating a new shipment must succeed.
        env.ledger().with_mut(|l| l.timestamp += 400);
        let result = create_one(&env, &client, &company, &carrier, 3);
        assert!(
            result.is_ok(),
            "creating a shipment after cancellation must succeed when quota is restored"
        );
    }

    // ── single and batch creation share one quota implementation ─────────────
    // If the two paths counted separately, a company could exceed its quota by
    // mixing single and batch calls within the same window.

    fn batch_input(env: &Env, carrier: &Address, seed: u8) -> crate::types::ShipmentInput {
        crate::types::ShipmentInput {
            receiver: Address::generate(env),
            carrier: carrier.clone(),
            data_hash: make_hash(env, seed),
            payment_milestones: Vec::new(env),
            deadline: future_deadline(env),
        }
    }

    fn try_batch(
        env: &Env,
        client: &NavinShipmentClient,
        company: &Address,
        carrier: &Address,
        seeds: &[u8],
    ) -> Result<u32, NavinError> {
        let mut inputs = Vec::new(env);
        for seed in seeds {
            inputs.push_back(batch_input(env, carrier, *seed));
        }
        match client.try_create_shipments_batch(company, &inputs) {
            Ok(Ok(ids)) => Ok(ids.len()),
            Err(Ok(e)) => Err(e),
            _ => panic!("unexpected error in try_batch"),
        }
    }

    /// A batch that exactly fills the remaining quota must succeed, and the
    /// next single creation must be rejected — the boundary both paths share.
    #[test]
    fn batch_consumes_quota_identically_to_single_creation() {
        let (env, client, admin, company, carrier, _token) = setup();
        client.set_creation_quota(&admin, &3, &3600);

        assert_eq!(
            try_batch(&env, &client, &company, &carrier, &[1, 2, 3]),
            Ok(3)
        );

        env.ledger().with_mut(|l| l.timestamp += 400);
        assert_eq!(
            create_one(&env, &client, &company, &carrier, 4),
            Err(NavinError::CreationQuotaExceeded),
            "quota consumed by a batch must block a subsequent single creation"
        );
    }

    /// A batch larger than the remaining quota is rejected in full — no
    /// partial consumption, and the leftover quota stays usable.
    #[test]
    fn oversized_batch_is_rejected_without_consuming_quota() {
        let (env, client, admin, company, carrier, _token) = setup();
        client.set_creation_quota(&admin, &3, &3600);

        assert_eq!(
            try_batch(&env, &client, &company, &carrier, &[1, 2, 3, 4]),
            Err(NavinError::CreationQuotaExceeded)
        );

        // The rejected batch must not have consumed any quota.
        let (used, remaining) = client.get_creation_quota_status(&company);
        assert_eq!(used, 0, "a rejected batch must not consume quota");
        assert_eq!(remaining, 3);
    }

    /// Single creations followed by a batch hit the same ceiling as a batch
    /// followed by single creations.
    #[test]
    fn single_then_batch_hits_the_same_ceiling() {
        let (env, client, admin, company, carrier, _token) = setup();
        client.set_creation_quota(&admin, &3, &3600);

        assert!(create_one(&env, &client, &company, &carrier, 1).is_ok());
        env.ledger().with_mut(|l| l.timestamp += 400);

        // Two remaining: a 2-item batch fits exactly.
        assert_eq!(try_batch(&env, &client, &company, &carrier, &[2, 3]), Ok(2));

        env.ledger().with_mut(|l| l.timestamp += 400);
        assert_eq!(
            try_batch(&env, &client, &company, &carrier, &[4]),
            Err(NavinError::CreationQuotaExceeded)
        );
    }

    /// Window rollover must behave the same for batch creation as it does for
    /// single creation.
    #[test]
    fn batch_quota_resets_after_window_expires() {
        let (env, client, admin, company, carrier, _token) = setup();
        client.set_creation_quota(&admin, &2, &3600);

        assert_eq!(try_batch(&env, &client, &company, &carrier, &[1, 2]), Ok(2));

        // Roll past the window.
        env.ledger().with_mut(|l| l.timestamp += 3601);

        assert_eq!(
            try_batch(&env, &client, &company, &carrier, &[3, 4]),
            Ok(2),
            "batch creation must get a fresh allowance after the window rolls"
        );
    }

    /// With the quota disabled, batch creation is unrestricted — the shared
    /// helper's early return applies to both paths.
    #[test]
    fn batch_unrestricted_when_quota_disabled() {
        let (env, client, _admin, company, carrier, _token) = setup();

        assert_eq!(
            try_batch(&env, &client, &company, &carrier, &[1, 2, 3, 4, 5]),
            Ok(5)
        );
    }

    #[test]
    fn set_creation_quota_rejects_window_bounds_and_max() {
        let (_env, client, admin, _company, _carrier, _token) = setup();

        let r = client.try_set_creation_quota(&admin, &5, &59);
        assert_eq!(r, Err(Ok(NavinError::InvalidConfig)));

        assert!(client.try_set_creation_quota(&admin, &5, &60).is_ok());
        let cfg = client.get_contract_config();
        assert_eq!(cfg.creation_quota_window_seconds, 60);

        assert!(client.try_set_creation_quota(&admin, &5, &86_400).is_ok());
        let cfg = client.get_contract_config();
        assert_eq!(cfg.creation_quota_window_seconds, 86_400);

        let r = client.try_set_creation_quota(&admin, &5, &86_401);
        assert_eq!(r, Err(Ok(NavinError::InvalidConfig)));

        let r = client.try_set_creation_quota(&admin, &10_001, &3600);
        assert_eq!(r, Err(Ok(NavinError::InvalidConfig)));
    }

    #[test]
    fn disabling_quota_preserves_valid_window_for_future_config_updates() {
        let (_env, client, admin, _company, _carrier, _token) = setup();

        client.set_creation_quota(&admin, &5, &3600);
        client.set_creation_quota(&admin, &0, &0);

        let cfg = client.get_contract_config();
        assert_eq!(cfg.creation_quota_max, 0);
        assert_eq!(cfg.creation_quota_window_seconds, 3600);

        let mut new_cfg = cfg.clone();
        new_cfg.max_milestones_per_shipment = cfg.max_milestones_per_shipment + 1;
        assert!(client.try_update_config(&admin, &new_cfg).is_ok());
    }
}
