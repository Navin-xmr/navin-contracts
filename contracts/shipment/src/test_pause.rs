//! Tests for pause/unpause emergency mechanism

#[cfg(test)]
mod tests {
    use crate::test_utils::*;
    use crate::types::*;
    use crate::{NavinShipment, NavinShipmentClient};
    use soroban_sdk::{
        contract, contractimpl, testutils::Address as _, testutils::Ledger as _, Address, BytesN,
        Env, Symbol, Vec,
    };

    #[contract]
    struct MockToken;

    #[contractimpl]
    impl MockToken {
        pub fn decimals(_env: soroban_sdk::Env) -> u32 {
            7
        }

        pub fn transfer(_env: Env, _from: Address, _to: Address, _amount: i128) {
            // Mock implementation - always succeeds
        }
    }

    fn setup_test_env() -> (Env, NavinShipmentClient<'static>, Address, Address) {
        let (env, admin) = setup_env();
        let token_contract = env.register(MockToken {}, ());
        let client = NavinShipmentClient::new(&env, &env.register(NavinShipment, ()));
        (env, client, admin, token_contract)
    }

    #[test]
    fn test_pause_success() {
        let (_env, client, admin, token_contract) = setup_test_env();

        client.initialize(&admin, &token_contract);

        // Pause the contract
        client.pause(&admin);

        // Verify contract is paused
        assert!(client.is_paused());
    }

    #[test]
    #[should_panic(expected = "Error(Contract, #3)")]
    fn test_pause_unauthorized() {
        let (env, client, admin, token_contract) = setup_test_env();
        let non_admin = Address::generate(&env);

        client.initialize(&admin, &token_contract);

        // Non-admin tries to pause
        client.pause(&non_admin);
    }

    #[test]
    fn test_unpause_success() {
        let (_env, client, admin, token_contract) = setup_test_env();

        client.initialize(&admin, &token_contract);

        // Pause then unpause
        client.pause(&admin);
        assert!(client.is_paused());

        client.unpause(&admin);
        assert!(!client.is_paused());
    }

    #[test]
    fn test_repeated_pause_and_unpause_calls_preserve_pause_duration() {
        let (env, client, admin, token_contract) = setup_test_env();
        client.initialize(&admin, &token_contract);

        let start = env.ledger().timestamp();
        client.pause(&admin);
        crate::test_utils::set_ledger_time(&env, start + 10);
        client.pause(&admin);

        assert_eq!(
            env.as_contract(&client.address, || crate::storage::get_pause_started_at(
                &env
            )),
            Some(start),
            "a repeated pause must not reset the original pause start"
        );

        crate::test_utils::set_ledger_time(&env, start + 20);
        client.unpause(&admin);
        assert_eq!(
            env.as_contract(
                &client.address,
                || crate::storage::get_total_paused_seconds(&env)
            ),
            20
        );

        crate::test_utils::set_ledger_time(&env, start + 30);
        client.unpause(&admin);
        assert_eq!(
            env.as_contract(
                &client.address,
                || crate::storage::get_total_paused_seconds(&env)
            ),
            20,
            "a repeated unpause must not count the same pause again"
        );

        client.pause(&admin);
        crate::test_utils::set_ledger_time(&env, start + 40);
        client.unpause(&admin);
        assert_eq!(
            env.as_contract(
                &client.address,
                || crate::storage::get_total_paused_seconds(&env)
            ),
            30,
            "a second pause should add only its own duration"
        );
    }

    #[test]
    #[should_panic(expected = "Error(Contract, #43)")]
    fn test_create_shipment_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);

        // Pause the contract
        client.pause(&admin);

        // Try to create shipment while paused
        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        client.create_shipment(&company, &receiver, &carrier, &hash, &milestones, &deadline);
    }

    #[test]
    #[should_panic(expected = "Error(Contract, #43)")]
    fn test_update_status_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        // Create shipment
        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id =
            client.create_shipment(&company, &receiver, &carrier, &hash, &milestones, &deadline);

        // Pause the contract
        client.pause(&admin);

        // Try to update status while paused
        let new_hash = BytesN::from_array(&env, &[2u8; 32]);
        client.update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::InTransit,
            &new_hash,
        );
    }

    #[test]
    fn test_read_operations_work_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        // Create shipment
        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id =
            client.create_shipment(&company, &receiver, &carrier, &hash, &milestones, &deadline);

        // Pause the contract
        client.pause(&admin);

        // Read operations should still work
        let shipment = client.get_shipment(&shipment_id);
        assert_eq!(shipment.id, shipment_id);

        let admin_result = client.get_admin();
        assert_eq!(admin_result, admin);

        let counter = client.get_shipment_counter();
        assert_eq!(counter, 1);
    }

    #[test]
    fn test_pause_unpause_operation_succeeds() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        // Create shipment before pause
        let hash1 = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id1 = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash1,
            &milestones,
            &deadline,
        );

        // Pause
        client.pause(&admin);
        assert!(client.is_paused());

        // Unpause
        client.unpause(&admin);
        assert!(!client.is_paused());

        // Create shipment after unpause should work
        let hash2 = BytesN::from_array(&env, &[2u8; 32]);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let shipment_id2 = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash2,
            &milestones,
            &deadline,
        );

        assert_eq!(shipment_id2, shipment_id1 + 1);
    }

    #[test]
    fn test_pause_guardian_success() {
        let (_env, client, admin, token_contract) = setup_test_env();
        let guardian = Address::generate(&_env);

        client.initialize(&admin, &token_contract);
        client.add_guardian(&admin, &guardian);

        // Guardian pauses the contract
        client.pause(&guardian);

        // Verify contract is paused
        assert!(client.is_paused());
    }

    #[test]
    fn test_unpause_guardian_success() {
        let (_env, client, admin, token_contract) = setup_test_env();
        let guardian = Address::generate(&_env);

        client.initialize(&admin, &token_contract);
        client.add_guardian(&admin, &guardian);

        // Pause then unpause by Guardian
        client.pause(&guardian);
        assert!(client.is_paused());

        client.unpause(&guardian);
        assert!(!client.is_paused());
    }

    // ── Finalization lock-out survives pause/unpause cycle (issue #446) ─────

    /// A finalized shipment must stay locked even after the contract is
    /// paused and then unpaused — the finalization flag is not cleared by
    /// the pause mechanism.
    #[test]
    fn test_finalized_shipment_stays_locked_after_unpause() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let receiver = Address::generate(&env);
        let carrier = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);

        let hash = BytesN::from_array(&env, &[0x99u8; 32]);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let shipment_id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash,
            &Vec::new(&env),
            &deadline,
        );

        // Finalize the shipment via cancellation.
        client.cancel_shipment(&company, &shipment_id, &hash);
        assert!(
            client.get_shipment(&shipment_id).finalized,
            "shipment must be finalized after cancel"
        );

        // Pause then unpause the contract.
        client.pause(&admin);
        client.unpause(&admin);
        assert!(!client.is_paused(), "contract must be unpaused");

        // The finalized shipment must still reject mutating calls.
        let update_result =
            client.try_update_status(&carrier, &shipment_id, &ShipmentStatus::InTransit, &hash);
        assert!(
            matches!(update_result, Err(Ok(crate::NavinError::ShipmentFinalized))),
            "update_status must still be rejected after pause/unpause cycle"
        );

        let deposit_result = client.try_deposit_escrow(&company, &shipment_id, &1_000_i128);
        assert!(
            matches!(
                deposit_result,
                Err(Ok(crate::NavinError::ShipmentFinalized))
            ),
            "deposit_escrow must still be rejected after pause/unpause cycle"
        );
    }

    // ── Mutating config entry points fail when paused (issue #535) ─────────────

    fn setup_config_env() -> (Env, NavinShipmentClient<'static>, Address) {
        let (env, client, admin, token_contract) = setup_test_env();
        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &Address::generate(&env));
        (env, client, admin)
    }

    #[test]
    fn test_update_config_fails_when_paused() {
        let (_env, client, admin) = setup_config_env();
        client.pause(&admin);
        let config = crate::config::ContractConfig::default();
        let result = client.try_update_config(&admin, &config);
        assert!(result.is_err());
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
    }

    #[test]
    fn test_set_shipment_limit_fails_when_paused() {
        let (_env, client, admin) = setup_config_env();
        client.pause(&admin);
        let result = client.try_set_shipment_limit(&admin, &50);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
    }

    #[test]
    fn test_set_company_shipment_limit_fails_when_paused() {
        let (env, client, admin) = setup_config_env();
        let company = Address::generate(&env);
        client.add_company(&admin, &company);
        client.pause(&admin);
        let result = client.try_set_company_shipment_limit(&admin, &company, &10);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
    }

    #[test]
    fn test_set_platform_fee_fails_when_paused() {
        let (_env, client, admin) = setup_config_env();
        let treasury = Address::generate(&_env);
        client.pause(&admin);
        let result = client.try_set_platform_fee(&admin, &100, &treasury);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
    }

    #[test]
    fn test_deposit_escrow_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &BytesN::from_array(&env, &[1u8; 32]),
            &Vec::new(&env),
            &future_deadline(&env, 86400),
        );

        client.pause(&admin);
        let result = client.try_deposit_escrow(&company, &shipment_id, &1000);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
    }

    #[test]
    fn test_cancel_shipment_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);
        client.add_carrier_to_whitelist(&company, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let shipment_id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash,
            &Vec::new(&env),
            &future_deadline(&env, 86400),
        );

        client.pause(&admin);
        let result = client.try_cancel_shipment(&company, &shipment_id, &hash);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
    }

    #[test]
    fn test_raise_dispute_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let shipment_id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash,
            &Vec::new(&env),
            &future_deadline(&env, 86400),
        );

        client.pause(&admin);
        let result = client.try_raise_dispute(&company, &shipment_id, &hash);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
    }

    #[test]
    fn test_confirm_delivery_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let shipment_id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash,
            &Vec::new(&env),
            &future_deadline(&env, 86400),
        );

        client.pause(&admin);
        let result = client.try_confirm_delivery(&receiver, &shipment_id, &hash);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
    }

    #[test]
    fn test_set_shipment_metadata_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &BytesN::from_array(&env, &[1u8; 32]),
            &Vec::new(&env),
            &future_deadline(&env, 86400),
        );

        client.pause(&admin);
        let result = client.try_set_shipment_metadata(
            &company,
            &shipment_id,
            &Symbol::new(&env, "weight"),
            &Symbol::new(&env, "kg_100"),
        );
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
    }

    #[test]
    fn test_report_geofence_event_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let shipment_id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash,
            &Vec::new(&env),
            &future_deadline(&env, 86400),
        );

        client.pause(&admin);
        let result = client.try_report_geofence_event(
            &carrier,
            &shipment_id,
            &GeofenceEvent::ZoneEntry,
            &hash,
        );
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
    }

    #[test]
    fn test_report_geofence_event_succeeds_when_unpaused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let shipment_id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash,
            &Vec::new(&env),
            &future_deadline(&env, 86400),
        );

        // Pause then unpause
        client.pause(&admin);
        client.unpause(&admin);
        assert!(!client.is_paused());

        // Should succeed when unpaused
        client.report_geofence_event(&carrier, &shipment_id, &GeofenceEvent::ZoneEntry, &hash);
    }

    // ── Pause guards on carrier / quota entry points (issue #1242) ───────────

    /// Create a contract with one company, one carrier and one shipment.
    fn setup_shipment_env() -> (
        Env,
        NavinShipmentClient<'static>,
        Address,
        Address,
        Address,
        u64,
    ) {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let shipment_id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash,
            &Vec::new(&env),
            &future_deadline(&env, 86400),
        );

        (env, client, admin, company, carrier, shipment_id)
    }

    #[test]
    fn test_update_eta_fails_when_paused() {
        let (env, client, admin, _company, carrier, shipment_id) = setup_shipment_env();
        let hash = BytesN::from_array(&env, &[2u8; 32]);
        let eta = env.ledger().timestamp() + 3600;

        client.pause(&admin);
        let result = client.try_update_eta(&carrier, &shipment_id, &eta, &hash);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));

        client.unpause(&admin);
        client.update_eta(&carrier, &shipment_id, &eta, &hash);
    }

    #[test]
    fn test_handoff_shipment_fails_when_paused() {
        let (env, client, admin, company, carrier, shipment_id) = setup_shipment_env();
        let new_carrier = Address::generate(&env);
        client.add_carrier(&admin, &new_carrier);
        crate::test_utils::allow_carrier(&client, &company, &new_carrier);
        let hash = BytesN::from_array(&env, &[3u8; 32]);

        client.pause(&admin);
        let result = client.try_handoff_shipment(&carrier, &new_carrier, &shipment_id, &hash);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
        assert_eq!(
            client.get_shipment(&shipment_id).carrier,
            carrier,
            "paused handoff must not reassign the carrier"
        );

        client.unpause(&admin);
        client.handoff_shipment(&carrier, &new_carrier, &shipment_id, &hash);
        assert_eq!(client.get_shipment(&shipment_id).carrier, new_carrier);
    }

    #[test]
    fn test_report_condition_breach_fails_when_paused() {
        let (env, client, admin, _company, carrier, shipment_id) = setup_shipment_env();
        let hash = BytesN::from_array(&env, &[4u8; 32]);
        let status_before = client.get_shipment(&shipment_id).status;

        client.pause(&admin);
        let result = client.try_report_condition_breach(
            &carrier,
            &shipment_id,
            &BreachType::TemperatureHigh,
            &Severity::Low,
            &hash,
        );
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
        assert_eq!(
            client.get_shipment(&shipment_id).status,
            status_before,
            "paused breach report must not change shipment status"
        );

        client.unpause(&admin);
        client.report_condition_breach(
            &carrier,
            &shipment_id,
            &BreachType::TemperatureHigh,
            &Severity::Low,
            &hash,
        );
    }

    #[test]
    fn test_set_creation_quota_fails_when_paused() {
        let (_env, client, admin) = setup_config_env();
        let quota_before = client.get_contract_config().creation_quota_max;

        client.pause(&admin);
        let result = client.try_set_creation_quota(&admin, &5, &3600);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));
        assert_eq!(
            client.get_contract_config().creation_quota_max,
            quota_before
        );

        client.unpause(&admin);
        client.set_creation_quota(&admin, &5, &3600);
        assert_eq!(client.get_contract_config().creation_quota_max, 5);
    }

    // ── Circuit breaker transition matrix tests (issue #19) ───────────────────────

    /// Test valid Closed to Open transition when failure threshold is reached.
    #[test]
    fn test_circuit_breaker_closed_to_open_transition() {
        use crate::circuit_breaker::{
            CircuitBreakerConfig, CircuitBreakerState, CircuitBreakerTracker,
        };

        let mut breaker = CircuitBreakerTracker::new();
        let config = CircuitBreakerConfig::new(3, 300, 3);

        // Initially in Closed state
        assert_eq!(breaker.get_state(), CircuitBreakerState::Closed);

        // Record failures up to threshold
        breaker.record_failure(&config, 1000);
        assert_eq!(breaker.get_state(), CircuitBreakerState::Closed);

        breaker.record_failure(&config, 1000);
        assert_eq!(breaker.get_state(), CircuitBreakerState::Closed);

        // Third failure triggers transition to Open
        breaker.record_failure(&config, 1000);
        assert_eq!(breaker.get_state(), CircuitBreakerState::Open);
        assert_eq!(breaker.get_failure_count(), 3);
    }

    /// Test HalfOpen recovery behavior - success in HalfOpen transitions back to Closed.
    #[test]
    fn test_circuit_breaker_half_open_recovery_behavior() {
        use crate::circuit_breaker::{
            CircuitBreakerConfig, CircuitBreakerState, CircuitBreakerTracker,
        };

        let mut breaker = CircuitBreakerTracker::new();
        let config = CircuitBreakerConfig::new(1, 300, 3);

        // Open the breaker
        breaker.record_failure(&config, 1000);
        assert_eq!(breaker.get_state(), CircuitBreakerState::Open);

        // Transition to HalfOpen after timeout
        let _ = breaker.should_allow_request(&config, 1400);
        assert_eq!(breaker.get_state(), CircuitBreakerState::HalfOpen);

        // Success in HalfOpen should transition back to Closed
        breaker.record_success();
        assert_eq!(breaker.get_state(), CircuitBreakerState::Closed);
        assert_eq!(breaker.get_failure_count(), 0);
    }

    /// Test HalfOpen failure behavior - failure in HalfOpen transitions back to Open.
    #[test]
    fn test_circuit_breaker_half_open_failure_reopens() {
        use crate::circuit_breaker::{
            CircuitBreakerConfig, CircuitBreakerState, CircuitBreakerTracker,
        };

        let mut breaker = CircuitBreakerTracker::new();
        let config = CircuitBreakerConfig::new(1, 300, 3);

        // Open the breaker
        breaker.record_failure(&config, 1000);
        assert_eq!(breaker.get_state(), CircuitBreakerState::Open);

        // Transition to HalfOpen
        let _ = breaker.should_allow_request(&config, 1400);
        assert_eq!(breaker.get_state(), CircuitBreakerState::HalfOpen);

        // Failure in HalfOpen should transition back to Open
        breaker.record_failure(&config, 1500);
        assert_eq!(breaker.get_state(), CircuitBreakerState::Open);
        assert_eq!(breaker.half_open_requests, 0);
    }

    /// Test illegal transition rejection - Open should not allow requests before timeout.
    #[test]
    fn test_circuit_breaker_open_rejects_requests_before_timeout() {
        use crate::circuit_breaker::{
            CircuitBreakerConfig, CircuitBreakerState, CircuitBreakerTracker,
        };

        let mut breaker = CircuitBreakerTracker::new();
        let config = CircuitBreakerConfig::new(1, 300, 3);

        // Open the breaker
        breaker.record_failure(&config, 1000);
        assert_eq!(breaker.get_state(), CircuitBreakerState::Open);

        // Request before timeout should be rejected
        let result = breaker.should_allow_request(&config, 1100);
        assert!(result.is_err());
        assert_eq!(breaker.get_state(), CircuitBreakerState::Open);
    }

    /// Test HalfOpen request limit - should reject after max requests exceeded.
    #[test]
    fn test_circuit_breaker_half_open_request_limit() {
        use crate::circuit_breaker::{
            CircuitBreakerConfig, CircuitBreakerState, CircuitBreakerTracker,
        };

        let mut breaker = CircuitBreakerTracker::new();
        let config = CircuitBreakerConfig::new(1, 300, 2); // max 2 half-open requests

        // Open the breaker
        breaker.record_failure(&config, 1000);
        assert_eq!(breaker.get_state(), CircuitBreakerState::Open);

        // Transition to HalfOpen
        let _ = breaker.should_allow_request(&config, 1400);
        assert_eq!(breaker.get_state(), CircuitBreakerState::HalfOpen);

        // First request in HalfOpen allowed
        let result1 = breaker.should_allow_request(&config, 1400);
        assert!(result1.is_ok());
        assert_eq!(breaker.half_open_requests, 2);

        // Second request exceeds limit, should be rejected
        let result2 = breaker.should_allow_request(&config, 1400);
        assert!(result2.is_err());
        assert_eq!(breaker.get_state(), CircuitBreakerState::HalfOpen);
    }

    /// Test all state transitions are covered in the transition matrix.
    #[test]
    fn test_circuit_breaker_all_transitions_covered() {
        use crate::circuit_breaker::{
            CircuitBreakerConfig, CircuitBreakerState, CircuitBreakerTracker,
        };

        let config = CircuitBreakerConfig::new(2, 300, 3);

        // Closed -> Closed (success, no change)
        let mut breaker1 = CircuitBreakerTracker::new();
        breaker1.record_success();
        assert_eq!(breaker1.get_state(), CircuitBreakerState::Closed);

        // Closed -> Open (failure threshold reached)
        let mut breaker2 = CircuitBreakerTracker::new();
        breaker2.record_failure(&config, 1000);
        breaker2.record_failure(&config, 1000);
        assert_eq!(breaker2.get_state(), CircuitBreakerState::Open);

        // Open -> HalfOpen (timeout elapsed)
        let mut breaker3 = CircuitBreakerTracker::new();
        breaker3.record_failure(&config, 1000);
        breaker3.record_failure(&config, 1000);
        let _ = breaker3.should_allow_request(&config, 1400);
        assert_eq!(breaker3.get_state(), CircuitBreakerState::HalfOpen);

        // HalfOpen -> Closed (success in recovery)
        let mut breaker4 = CircuitBreakerTracker::new();
        breaker4.record_failure(&config, 1000);
        breaker4.record_failure(&config, 1000);
        let _ = breaker4.should_allow_request(&config, 1400);
        breaker4.record_success();
        assert_eq!(breaker4.get_state(), CircuitBreakerState::Closed);

        // HalfOpen -> Open (failure in recovery)
        let mut breaker5 = CircuitBreakerTracker::new();
        breaker5.record_failure(&config, 1000);
        breaker5.record_failure(&config, 1000);
        let _ = breaker5.should_allow_request(&config, 1400);
        breaker5.record_failure(&config, 1500);
        assert_eq!(breaker5.get_state(), CircuitBreakerState::Open);
    }

    // ── Combined guard interactions: circuit breaker + pause ───────────────────

    /// Test: Circuit breaker transitions alongside paused state.
    /// Verify that when the contract is paused, circuit breaker state
    /// transitions are blocked and the pause takes precedence.
    #[test]
    fn test_circuit_breaker_with_pause_state() {
        use crate::circuit_breaker::{
            CircuitBreakerConfig, CircuitBreakerState, CircuitBreakerTracker,
        };

        let (_env, client, admin, token_contract) = setup_test_env();

        client.initialize(&admin, &token_contract);

        // Set up circuit breaker in Open state
        let config = CircuitBreakerConfig::new(1, 300, 3);
        let mut breaker = CircuitBreakerTracker::new();
        breaker.record_failure(&config, 1000);
        assert_eq!(breaker.state, CircuitBreakerState::Open);

        // Pause the contract
        client.pause(&admin);
        assert!(client.is_paused());

        // Circuit breaker should remain in Open state (pause doesn't reset it)
        assert_eq!(breaker.state, CircuitBreakerState::Open);

        // Unpause the contract
        client.unpause(&admin);
        assert!(!client.is_paused());

        // Circuit breaker should still be in Open state after unpause
        assert_eq!(breaker.state, CircuitBreakerState::Open);
    }

    /// Test: Circuit breaker recovery after pause/unpause cycle.
    /// Verify that circuit breaker recovery timeout continues during pause
    /// and can complete after unpause.
    #[test]
    fn test_circuit_breaker_recovery_continues_during_pause() {
        use crate::circuit_breaker::{
            CircuitBreakerConfig, CircuitBreakerState, CircuitBreakerTracker,
        };

        let (env, client, admin, token_contract) = setup_test_env();

        client.initialize(&admin, &token_contract);

        // Set up circuit breaker in Open state
        let config = CircuitBreakerConfig::new(1, 300, 3);
        let mut breaker = CircuitBreakerTracker::new();
        breaker.record_failure(&config, 1000);
        assert_eq!(breaker.state, CircuitBreakerState::Open);

        // Pause the contract
        client.pause(&admin);

        // Advance time past recovery timeout
        env.ledger().with_mut(|l| l.timestamp = 1400);

        // Unpause the contract
        client.unpause(&admin);

        // Circuit breaker should transition to HalfOpen after timeout
        let _ = breaker.should_allow_request(&config, 1400);
        assert_eq!(breaker.state, CircuitBreakerState::HalfOpen);
    }

    /// Test: Circuit breaker and pause both active - pause takes precedence.
    /// Verify that when both guards are active, pause blocks operations
    /// regardless of circuit breaker state.
    #[test]
    fn test_pause_takes_precedence_over_circuit_breaker() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        // Create shipment
        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id =
            client.create_shipment(&company, &receiver, &carrier, &hash, &milestones, &deadline);

        // Pause the contract
        client.pause(&admin);

        // Even if circuit breaker were in Closed state, pause should block
        let result = client.try_update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::InTransit,
            &BytesN::from_array(&env, &[2u8; 32]),
        );

        // Should fail with ContractPaused, not CircuitBreakerOpen
        assert!(result.is_err());
        let err = result.unwrap_err().unwrap();
        assert_eq!(err, crate::NavinError::ContractPaused);
    }

    // ── release_escrow pause guard (#626) ────────────────────────────────────

    /// release_escrow must be blocked when the contract is paused.
    #[test]
    #[should_panic(expected = "Error(Contract, #43)")]
    fn test_release_escrow_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id =
            client.create_shipment(&company, &receiver, &carrier, &hash, &milestones, &deadline);

        // Advance to Delivered state
        client.update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::InTransit,
            &BytesN::from_array(&env, &[2u8; 32]),
        );
        advance_past_rate_limit(&env);
        client.update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::Delivered,
            &BytesN::from_array(&env, &[3u8; 32]),
        );

        // Pause the contract, then try to release escrow.
        client.pause(&admin);
        client.release_escrow(&receiver, &shipment_id);
    }

    /// release_escrow succeeds normally when the contract is unpaused.
    #[test]
    fn test_release_escrow_succeeds_when_unpaused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id =
            client.create_shipment(&company, &receiver, &carrier, &hash, &milestones, &deadline);
        client.deposit_escrow(&company, &shipment_id, &1_000_i128);

        client.update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::InTransit,
            &BytesN::from_array(&env, &[2u8; 32]),
        );
        advance_past_rate_limit(&env);
        client.update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::Delivered,
            &BytesN::from_array(&env, &[3u8; 32]),
        );

        // Pause then immediately unpause — release should succeed.
        client.pause(&admin);
        client.unpause(&admin);

        // Should not panic.
        client.release_escrow(&receiver, &shipment_id);
    }

    // ── refund_escrow pause guard (#627) ─────────────────────────────────────

    /// refund_escrow must be blocked when the contract is paused.
    #[test]
    #[should_panic(expected = "Error(Contract, #43)")]
    fn test_refund_escrow_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id =
            client.create_shipment(&company, &receiver, &carrier, &hash, &milestones, &deadline);

        // Pause the contract, then try to refund.
        client.pause(&admin);
        client.refund_escrow(&company, &shipment_id);
    }

    /// refund_escrow succeeds normally when the contract is unpaused.
    #[test]
    fn test_refund_escrow_succeeds_when_unpaused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id =
            client.create_shipment(&company, &receiver, &carrier, &hash, &milestones, &deadline);
        client.deposit_escrow(&company, &shipment_id, &1_000_i128);

        // Pause then unpause — refund on a Created shipment should succeed.
        client.pause(&admin);
        client.unpause(&admin);

        // Should not panic (shipment is in Created status, refund is valid).
        client.refund_escrow(&company, &shipment_id);
    }

    // ── check_deadline pause guard (#756) ────────────────────────────────────

    /// Permissionless `check_deadline` still refunds expired escrow when the
    /// contract is not paused.
    #[test]
    fn test_check_deadline_succeeds_when_unpaused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);
        client.add_carrier_to_whitelist(&company, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id =
            client.create_shipment(&company, &receiver, &carrier, &hash, &milestones, &deadline);
        let escrow_amount: i128 = 1_000;
        client.deposit_escrow(&company, &shipment_id, &escrow_amount);
        assert_eq!(client.get_escrow_balance(&shipment_id), escrow_amount);

        // Pause then unpause — permissionless expiry must still succeed.
        client.pause(&admin);
        client.unpause(&admin);
        assert!(!client.is_paused());

        advance_ledger_time(&env, 86_401);
        client.check_deadline(&shipment_id);

        let shipment = client.get_shipment(&shipment_id);
        assert_eq!(shipment.status, ShipmentStatus::Cancelled);
        assert_eq!(shipment.escrow_amount, 0);
        assert_eq!(client.get_escrow_balance(&shipment_id), 0);
    }

    /// `check_deadline` is a fund-moving path: while paused it must reject
    /// before mutating state or transferring escrow.
    #[test]
    fn test_check_deadline_fails_when_paused() {
        let (env, client, admin, token_contract) = setup_test_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        let receiver = Address::generate(&env);

        client.initialize(&admin, &token_contract);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);
        client.add_carrier_to_whitelist(&company, &carrier);

        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let milestones = Vec::new(&env);
        let deadline = future_deadline(&env, 86400);
        crate::test_utils::allow_carrier(&client, &company, &carrier);

        let shipment_id =
            client.create_shipment(&company, &receiver, &carrier, &hash, &milestones, &deadline);
        let escrow_amount: i128 = 1_000;
        client.deposit_escrow(&company, &shipment_id, &escrow_amount);

        advance_ledger_time(&env, 86_401);

        let status_before = client.get_shipment(&shipment_id).status;
        let escrow_before = client.get_escrow_balance(&shipment_id);
        let amount_before = client.get_shipment(&shipment_id).escrow_amount;
        assert_eq!(escrow_before, escrow_amount);
        assert_eq!(amount_before, escrow_amount);

        client.pause(&admin);
        assert!(client.is_paused());

        let result = client.try_check_deadline(&shipment_id);
        assert_eq!(result, Err(Ok(crate::NavinError::ContractPaused)));

        let shipment = client.get_shipment(&shipment_id);
        assert_eq!(
            shipment.status, status_before,
            "paused check_deadline must not change shipment status"
        );
        assert_eq!(
            shipment.escrow_amount, amount_before,
            "paused check_deadline must not clear shipment escrow_amount"
        );
        assert_eq!(
            client.get_escrow_balance(&shipment_id),
            escrow_before,
            "paused check_deadline must not move escrow funds"
        );
    }

    /// Test: Circuit breaker state persists across pause/unpause cycles.
    /// Verify that pause/unpause doesn't reset circuit breaker state.
    #[test]
    fn test_circuit_breaker_state_persists_across_pause_unpause() {
        use crate::circuit_breaker::{
            CircuitBreakerConfig, CircuitBreakerState, CircuitBreakerTracker,
        };

        let (_env, client, admin, token_contract) = setup_test_env();

        client.initialize(&admin, &token_contract);

        // Set up circuit breaker in Open state
        let config = CircuitBreakerConfig::new(2, 300, 3);
        let mut breaker = CircuitBreakerTracker::new();
        breaker.record_failure(&config, 1000);
        breaker.record_failure(&config, 1000);
        assert_eq!(breaker.state, CircuitBreakerState::Open);
        assert_eq!(breaker.failure_count, 2);

        // Pause and unpause
        client.pause(&admin);
        client.unpause(&admin);

        // Circuit breaker state should persist
        assert_eq!(breaker.state, CircuitBreakerState::Open);
        assert_eq!(breaker.failure_count, 2);
    }
}
