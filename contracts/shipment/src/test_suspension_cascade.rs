//! Tests for issue #8 — suspension cascade tests for in-flight shipments.
//!
//! Verifies that suspending a carrier or company while a shipment is already
//! in-flight (status: InTransit) has the correct cascade effect:
//!
//! - The carrier can no longer call `update_status`.
//! - The company can no longer call `create_shipment` or `cancel_shipment`.
//! - The in-flight shipment itself is **not** auto-cancelled by the suspension;
//!   its status remains unchanged until an admin or another authorised action
//!   resolves it.
//! - Reactivating the suspended party restores access.

#[cfg(test)]
mod tests {
    use crate::{test_utils, NavinShipment, NavinShipmentClient, ShipmentStatus};
    use soroban_sdk::{contract, contractimpl, testutils::Address as _, Address, BytesN, Env, Vec};

    #[contract]
    struct MockToken;

    #[contractimpl]
    impl MockToken {
        pub fn transfer(_env: Env, _from: Address, _to: Address, _amount: i128) {}
        pub fn decimals(_env: Env) -> u32 {
            7
        }
    }

    fn setup() -> (Env, NavinShipmentClient<'static>, Address) {
        let (env, admin) = test_utils::setup_env();
        let contract_id = env.register(NavinShipment, ());
        let client = NavinShipmentClient::new(&env, &contract_id);
        let token_id = env.register(MockToken, ());
        client.initialize(&admin, &token_id);
        (env, client, admin)
    }

    /// Helper: create a shipment and advance it to InTransit status.
    /// Returns (company, receiver, carrier, shipment_id, data_hash).
    fn create_in_transit_shipment(
        env: &Env,
        client: &NavinShipmentClient<'static>,
        admin: &Address,
    ) -> (Address, Address, Address, u64, BytesN<32>) {
        let company = Address::generate(env);
        let receiver = Address::generate(env);
        let carrier = Address::generate(env);
        let data_hash = BytesN::from_array(env, &[0xABu8; 32]);
        let deadline = test_utils::future_deadline(env, 7200);

        client.add_company(admin, &company);
        client.add_carrier(admin, &carrier);
        crate::test_utils::allow_carrier(client, &company, &carrier);

        let shipment_id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &data_hash,
            &Vec::new(env),
            &deadline,
        );

        // Advance past rate limit before first status update
        test_utils::advance_past_rate_limit(env);

        let transit_hash = BytesN::from_array(env, &[0xCDu8; 32]);
        client.update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::InTransit,
            &transit_hash,
        );

        (company, receiver, carrier, shipment_id, data_hash)
    }

    // ── Carrier suspension cascade ─────────────────────────────────────────────

    /// Suspending the carrier while a shipment is InTransit prevents the
    /// carrier from calling update_status on that in-flight shipment.
    #[test]
    fn suspend_carrier_blocks_update_status_on_in_flight_shipment() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        // Confirm the shipment is in-transit before suspension.
        let shipment = client.get_shipment(&shipment_id);
        assert_eq!(shipment.status, ShipmentStatus::InTransit);

        // Suspend the carrier.
        client.suspend_carrier(&admin, &carrier);

        // The carrier must no longer be able to update the shipment status.
        test_utils::advance_past_rate_limit(&env);
        let update_hash = BytesN::from_array(&env, &[0x11u8; 32]);
        let result = client.try_update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::AtCheckpoint,
            &update_hash,
        );
        assert!(
            result.is_err(),
            "suspended carrier must not update status on in-flight shipment"
        );
    }

    /// Suspending the carrier does NOT auto-cancel the in-flight shipment —
    /// the status must remain unchanged until an explicit action resolves it.
    #[test]
    fn suspend_carrier_does_not_auto_cancel_in_flight_shipment() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        // Suspend the carrier.
        client.suspend_carrier(&admin, &carrier);

        // The shipment must still be InTransit.
        let shipment = client.get_shipment(&shipment_id);
        assert_eq!(
            shipment.status,
            ShipmentStatus::InTransit,
            "carrier suspension must not auto-cancel the in-flight shipment"
        );
    }

    /// After reactivating the carrier, update_status on the same in-flight
    /// shipment must succeed again.
    #[test]
    fn reactivate_carrier_restores_update_status_on_in_flight_shipment() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_carrier(&admin, &carrier);

        // Confirm the suspension blocked the update.
        test_utils::advance_past_rate_limit(&env);
        let blocked_hash = BytesN::from_array(&env, &[0x22u8; 32]);
        let blocked = client.try_update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::AtCheckpoint,
            &blocked_hash,
        );
        assert!(blocked.is_err());

        // Reactivate and verify the update now succeeds.
        client.reactivate_carrier(&admin, &carrier);
        test_utils::advance_past_rate_limit(&env);
        let ok_hash = BytesN::from_array(&env, &[0x33u8; 32]);
        let result = client.try_update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::AtCheckpoint,
            &ok_hash,
        );
        assert!(
            result.is_ok(),
            "reactivated carrier must be able to update status again"
        );
    }

    // ── Company suspension cascade ─────────────────────────────────────────────

    /// Suspending the company (sender) while a shipment is InTransit prevents
    /// the company from creating new shipments.
    #[test]
    fn suspend_company_blocks_new_shipment_creation_while_another_is_in_flight() {
        let (env, client, admin) = setup();
        let (company, _, carrier, shipment_id, _) =
            create_in_transit_shipment(&env, &client, &admin);

        // Confirm the shipment is in-transit.
        assert_eq!(
            client.get_shipment(&shipment_id).status,
            ShipmentStatus::InTransit
        );

        // Suspend the company.
        client.suspend_company(&admin, &company);

        // The company must not create additional shipments.
        let new_hash = BytesN::from_array(&env, &[0x44u8; 32]);
        let new_deadline = test_utils::future_deadline(&env, 3600);
        let new_receiver = Address::generate(&env);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let result = client.try_create_shipment(
            &company,
            &new_receiver,
            &carrier,
            &new_hash,
            &Vec::new(&env),
            &new_deadline,
        );
        assert!(
            result.is_err(),
            "suspended company must not create new shipments while another is in-flight"
        );
    }

    /// Suspending the company does NOT auto-cancel an in-flight shipment.
    #[test]
    fn suspend_company_does_not_auto_cancel_in_flight_shipment() {
        let (env, client, admin) = setup();
        let (company, _, _, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_company(&admin, &company);

        let shipment = client.get_shipment(&shipment_id);
        assert_eq!(
            shipment.status,
            ShipmentStatus::InTransit,
            "company suspension must not auto-cancel the in-flight shipment"
        );
    }

    /// Suspending the company while a shipment is InTransit blocks the company
    /// from cancelling that same in-flight shipment.
    #[test]
    fn suspend_company_blocks_cancel_of_in_flight_shipment() {
        let (env, client, admin) = setup();
        let (company, _, _, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_company(&admin, &company);

        let cancel_hash = BytesN::from_array(&env, &[0x55u8; 32]);
        let result = client.try_cancel_shipment(&company, &shipment_id, &cancel_hash);
        assert!(
            result.is_err(),
            "suspended company must not cancel an in-flight shipment"
        );
    }

    /// Admin can still force-cancel an in-flight shipment even when the carrier
    /// is suspended — the force path bypasses role checks.
    #[test]
    fn admin_can_force_cancel_in_flight_shipment_after_carrier_suspension() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_carrier(&admin, &carrier);

        let reason_hash = BytesN::from_array(&env, &[0x66u8; 32]);
        let result = client.try_force_cancel_shipment(&admin, &shipment_id, &reason_hash);
        assert!(
            result.is_ok(),
            "admin must be able to force-cancel an in-flight shipment after carrier suspension"
        );

        let shipment = client.get_shipment(&shipment_id);
        assert_eq!(shipment.status, ShipmentStatus::Cancelled);
    }

    /// Reactivating the company restores the ability to create new shipments.
    #[test]
    fn reactivate_company_restores_create_shipment_after_suspension() {
        let (env, client, admin) = setup();
        let (company, _, carrier, _, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_company(&admin, &company);

        // Confirm blocked
        let new_hash = BytesN::from_array(&env, &[0x77u8; 32]);
        let deadline = test_utils::future_deadline(&env, 3600);
        let receiver = Address::generate(&env);
        assert!(client
            .try_create_shipment(
                &company,
                &receiver,
                &carrier,
                &new_hash,
                &Vec::new(&env),
                &deadline,
            )
            .is_err());

        // Reactivate and verify access is restored
        client.reactivate_company(&admin, &company);
        let new_hash2 = BytesN::from_array(&env, &[0x88u8; 32]);
        let deadline2 = test_utils::future_deadline(&env, 3600);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let result = client.try_create_shipment(
            &company,
            &receiver,
            &carrier,
            &new_hash2,
            &Vec::new(&env),
            &deadline2,
        );
        assert!(
            result.is_ok(),
            "reactivated company must be able to create new shipments"
        );
    }

    // ════════════════════════════════════════════════════════════════════════
    // ISSUE #541 — suspension must block bulk / batch shipment creation
    // ════════════════════════════════════════════════════════════════════════

    /// Build a `Vec<ShipmentInput>` of `n` shipments all addressed from the
    /// same company to freshly generated receivers/carriers so each batch
    /// element passes the per-item input validators in `create_shipments_batch`.
    fn build_batch_inputs(
        env: &Env,
        company_carrier: &Address,
        n: u32,
    ) -> soroban_sdk::Vec<crate::types::ShipmentInput> {
        let mut v = soroban_sdk::Vec::new(env);
        let deadline = env.ledger().timestamp() + 86_400;
        for i in 0..n {
            v.push_back(crate::types::ShipmentInput {
                receiver: Address::generate(env),
                carrier: company_carrier.clone(),
                data_hash: BytesN::from_array(env, &[(0xA0 + i) as u8; 32]),
                payment_milestones: soroban_sdk::Vec::new(env),
                deadline,
            });
        }
        v
    }

    /// A registered, non-suspended company must be able to create a batch
    /// of shipments via `create_shipments_batch`. Anchors the negative tests
    /// below — without this baseline a suspension-induced failure could be
    /// confused with a generic batch-validation failure.
    #[test]
    fn issue_541_active_company_can_create_batch() {
        let (env, client, admin) = setup();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);
        client.add_carrier_to_whitelist(&company, &carrier);

        let inputs = build_batch_inputs(&env, &carrier, 3);
        let result = client.try_create_shipments_batch(&company, &inputs);
        assert!(
            result.is_ok(),
            "non-suspended company must be able to create a shipment batch (baseline)"
        );
        let ids = result.unwrap().unwrap();
        assert_eq!(
            ids.len(),
            3,
            "batch must return one shipment id per input element"
        );
    }

    /// Suspending a company must immediately block subsequent
    /// `create_shipments_batch` calls with `NavinError::CompanySuspended` —
    /// the same error path that `create_shipment` (single) already produces.
    #[test]
    fn issue_541_suspended_company_cannot_create_batch() {
        let (env, client, admin) = setup();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);
        client.add_carrier_to_whitelist(&company, &carrier);

        client.suspend_company(&admin, &company);

        let inputs = build_batch_inputs(&env, &carrier, 3);
        let result = client.try_create_shipments_batch(&company, &inputs);
        assert!(
            result.is_err(),
            "suspended company must not be able to create a batch"
        );
        assert_eq!(
            result,
            Err(Ok(crate::NavinError::CompanySuspended)),
            "the typed CompanySuspended error must surface to callers"
        );
    }

    /// Suspending a company while another shipment is in-flight must still
    /// block batch creations. The in-flight shipment is unrelated state and
    /// must remain untouched (its status is independently asserted by
    /// `suspend_company_does_not_auto_cancel_in_flight_shipment` above).
    #[test]
    fn issue_541_suspension_blocks_batch_even_with_in_flight_shipment() {
        let (env, client, admin) = setup();
        let (company, _, carrier, in_flight_id, _) =
            create_in_transit_shipment(&env, &client, &admin);
        assert_eq!(
            client.get_shipment(&in_flight_id).status,
            ShipmentStatus::InTransit
        );

        client.suspend_company(&admin, &company);

        let inputs = build_batch_inputs(&env, &carrier, 2);
        let result = client.try_create_shipments_batch(&company, &inputs);
        assert!(
            result.is_err(),
            "suspended company must not create batches even while another shipment is in-flight"
        );
        assert_eq!(result, Err(Ok(crate::NavinError::CompanySuspended)));

        // The in-flight shipment must remain in its pre-suspension state —
        // suspension blocks the actor, it does not mutate unrelated state.
        assert_eq!(
            client.get_shipment(&in_flight_id).status,
            ShipmentStatus::InTransit,
            "in-flight shipment status must remain InTransit after suspension"
        );
    }

    /// After reactivation a previously-suspended company must regain the
    /// ability to call `create_shipments_batch` — the lockout is reversible.
    #[test]
    fn issue_541_reactivated_company_can_resume_batch_creation() {
        let (env, client, admin) = setup();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);
        client.add_carrier_to_whitelist(&company, &carrier);

        client.suspend_company(&admin, &company);
        let blocked =
            client.try_create_shipments_batch(&company, &build_batch_inputs(&env, &carrier, 1));
        assert!(blocked.is_err());

        client.reactivate_company(&admin, &company);
        let after =
            client.try_create_shipments_batch(&company, &build_batch_inputs(&env, &carrier, 1));
        assert!(
            after.is_ok(),
            "reactivated company must be able to create batches again"
        );
    }

    // ════════════════════════════════════════════════════════════════════════
    // ISSUE #548 — suspended carriers must be blocked from geofence reporting
    // ════════════════════════════════════════════════════════════════════════

    /// A non-suspended carrier assigned to an in-transit shipment must be able
    /// to call `report_geofence_event` — baseline to anchor the negative tests.
    #[test]
    fn issue_548_active_carrier_can_report_geofence_event() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        let data_hash = BytesN::from_array(&env, &[0xA1u8; 32]);
        let result = client.try_report_geofence_event(
            &carrier,
            &shipment_id,
            &crate::GeofenceEvent::ZoneEntry,
            &data_hash,
        );
        assert!(
            result.is_ok(),
            "active carrier must be able to report geofence events (baseline)"
        );
    }

    /// Suspending the carrier must immediately block subsequent
    /// `report_geofence_event` calls with `NavinError::CarrierSuspended`.
    #[test]
    fn issue_548_suspended_carrier_cannot_report_geofence_event() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_carrier(&admin, &carrier);

        let data_hash = BytesN::from_array(&env, &[0xA2u8; 32]);
        let result = client.try_report_geofence_event(
            &carrier,
            &shipment_id,
            &crate::GeofenceEvent::ZoneEntry,
            &data_hash,
        );
        assert!(
            result.is_err(),
            "suspended carrier must not report geofence events"
        );
        assert_eq!(
            result,
            Err(Ok(crate::NavinError::CarrierSuspended)),
            "suspended carrier must surface CarrierSuspended error"
        );
    }

    /// Reactivating a suspended carrier must restore the ability to call
    /// `report_geofence_event` on the same shipment.
    #[test]
    fn issue_548_reactivated_carrier_can_report_geofence_event() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_carrier(&admin, &carrier);

        // Confirm the suspension blocks the event.
        let blocked_hash = BytesN::from_array(&env, &[0xA3u8; 32]);
        let blocked = client.try_report_geofence_event(
            &carrier,
            &shipment_id,
            &crate::GeofenceEvent::ZoneEntry,
            &blocked_hash,
        );
        assert!(blocked.is_err());

        // Reactivate and verify access is restored.
        client.reactivate_carrier(&admin, &carrier);
        let ok_hash = BytesN::from_array(&env, &[0xA4u8; 32]);
        let result = client.try_report_geofence_event(
            &carrier,
            &shipment_id,
            &crate::GeofenceEvent::ZoneExit,
            &ok_hash,
        );
        assert!(
            result.is_ok(),
            "reactivated carrier must be able to report geofence events again"
        );
    }

    /// A carrier suspended while a shipment is in-transit must be blocked from
    /// reporting both ZoneEntry and ZoneExit geofence event types.
    #[test]
    fn issue_548_suspension_blocks_all_geofence_event_types() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_carrier(&admin, &carrier);

        let hash_entry = BytesN::from_array(&env, &[0xA5u8; 32]);
        let result_entry = client.try_report_geofence_event(
            &carrier,
            &shipment_id,
            &crate::GeofenceEvent::ZoneEntry,
            &hash_entry,
        );
        assert!(
            result_entry.is_err(),
            "suspended carrier must not report ZoneEntry"
        );

        let hash_exit = BytesN::from_array(&env, &[0xA6u8; 32]);
        let result_exit = client.try_report_geofence_event(
            &carrier,
            &shipment_id,
            &crate::GeofenceEvent::ZoneExit,
            &hash_exit,
        );
        assert!(
            result_exit.is_err(),
            "suspended carrier must not report ZoneExit"
        );
    }

    // ── Issue #1039 — single carrier suspension mechanism ──────────────────────

    /// `suspend_role` on a carrier shares the same flag as `suspend_carrier`,
    /// so `is_carrier_suspended` reflects it and carrier-gated calls fail with
    /// `CarrierSuspended` rather than a generic `Unauthorized`.
    #[test]
    fn issue_1039_suspend_role_on_carrier_surfaces_carrier_suspended() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_role(&admin, &carrier, &crate::types::Role::Carrier);
        assert!(client.is_carrier_suspended(&carrier));

        test_utils::advance_past_rate_limit(&env);
        let update_hash = BytesN::from_array(&env, &[0xB1u8; 32]);
        let result = client.try_update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::AtCheckpoint,
            &update_hash,
        );
        assert_eq!(result, Err(Ok(crate::NavinError::CarrierSuspended)));
    }

    /// Reactivating via either entry point clears the single shared flag.
    #[test]
    fn issue_1039_reactivate_role_clears_suspend_carrier() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_carrier(&admin, &carrier);
        assert!(client.is_carrier_suspended(&carrier));

        client.reactivate_role(&admin, &carrier, &crate::types::Role::Carrier);
        assert!(!client.is_carrier_suspended(&carrier));

        test_utils::advance_past_rate_limit(&env);
        let update_hash = BytesN::from_array(&env, &[0xB2u8; 32]);
        let result = client.try_update_status(
            &carrier,
            &shipment_id,
            &ShipmentStatus::AtCheckpoint,
            &update_hash,
        );
        assert!(
            result.is_ok(),
            "carrier reactivated via reactivate_role must be able to update status"
        );
    }

    // ── Issue #1267 — suspend/reactivate a named role of a multi-role address ──

    /// An address holding both Company and Carrier has only the named role
    /// suspended; its other role keeps working.
    #[test]
    fn issue_1267_suspend_role_targets_named_role_of_multi_role_address() {
        use crate::types::Role;

        let (env, client, admin) = setup();
        let dual = Address::generate(&env);
        client.add_company(&admin, &dual);
        client.add_carrier(&admin, &dual);
        env.as_contract(&client.address, || {
            assert!(crate::storage::has_role(&env, &dual, &Role::Company));
            assert!(crate::storage::has_role(&env, &dual, &Role::Carrier));
        });

        client.suspend_role(&admin, &dual, &Role::Carrier);
        assert!(client.is_carrier_suspended(&dual));
        env.as_contract(&client.address, || {
            assert!(!crate::storage::is_role_suspended(
                &env,
                &dual,
                &Role::Company
            ));
        });

        // The Company role is untouched: `dual` can still create shipments.
        let other_carrier = Address::generate(&env);
        client.add_carrier(&admin, &other_carrier);
        crate::test_utils::allow_carrier(&client, &dual, &other_carrier);
        let receiver = Address::generate(&env);
        let created = client.try_create_shipment(
            &dual,
            &receiver,
            &other_carrier,
            &BytesN::from_array(&env, &[0x67u8; 32]),
            &Vec::new(&env),
            &test_utils::future_deadline(&env, 7200),
        );
        assert!(
            created.is_ok(),
            "suspending the Carrier role must not suspend the Company role"
        );

        // Company is not suspended, so it cannot be reactivated.
        assert_eq!(
            client.try_reactivate_role(&admin, &dual, &Role::Company),
            Err(Ok(crate::NavinError::Unauthorized))
        );

        client.reactivate_role(&admin, &dual, &Role::Carrier);
        assert!(!client.is_carrier_suspended(&dual));
    }

    /// Naming a role the address does not hold fails with `RoleMismatch` and
    /// suspends nothing.
    #[test]
    fn issue_1267_suspend_role_rejects_role_not_held() {
        use crate::types::Role;

        let (env, client, admin) = setup();
        let dual = Address::generate(&env);
        client.add_company(&admin, &dual);
        client.add_carrier(&admin, &dual);

        assert_eq!(
            client.try_suspend_role(&admin, &dual, &Role::Guardian),
            Err(Ok(crate::NavinError::RoleMismatch))
        );
        assert_eq!(
            client.try_reactivate_role(&admin, &dual, &Role::Operator),
            Err(Ok(crate::NavinError::RoleMismatch))
        );
        assert!(!client.is_carrier_suspended(&dual));
    }

    #[test]
    fn test_suspend_carrier_rejects_non_carrier() {
        let (env, client, admin) = setup();
        let non_carrier = Address::generate(&env);
        let res = client.try_suspend_carrier(&admin, &non_carrier);
        assert_eq!(res, Err(Ok(crate::NavinError::Unauthorized)));
        let audit = client.query_audit_history_for_target(&non_carrier);
        assert_eq!(audit.len(), 0);
    }

    #[test]
    fn test_reactivate_carrier_rejects_non_carrier() {
        let (env, client, admin) = setup();
        let non_carrier = Address::generate(&env);
        let res = client.try_reactivate_carrier(&admin, &non_carrier);
        assert_eq!(res, Err(Ok(crate::NavinError::Unauthorized)));
        let audit = client.query_audit_history_for_target(&non_carrier);
        assert_eq!(audit.len(), 0);
    }

    #[test]
    fn test_reactivate_carrier_rejects_not_suspended() {
        let (env, client, admin) = setup();
        let carrier = Address::generate(&env);
        client.add_carrier(&admin, &carrier);
        let res = client.try_reactivate_carrier(&admin, &carrier);
        assert_eq!(res, Err(Ok(crate::NavinError::Unauthorized)));
        let audit = client.query_audit_history_for_target(&carrier);
        // Only the add_carrier audit entry exists, no reactivation
        assert_eq!(audit.len(), 1);
    }

    #[test]
    fn test_reactivate_company_rejects_non_company() {
        let (env, client, admin) = setup();
        let non_company = Address::generate(&env);
        let res = client.try_reactivate_company(&admin, &non_company);
        assert_eq!(res, Err(Ok(crate::NavinError::Unauthorized)));
        let audit = client.query_audit_history_for_target(&non_company);
        assert_eq!(audit.len(), 0);
    }

    #[test]
    fn test_reactivate_company_rejects_not_suspended() {
        let (env, client, admin) = setup();
        let company = Address::generate(&env);
        client.add_company(&admin, &company);
        let res = client.try_reactivate_company(&admin, &company);
        assert_eq!(res, Err(Ok(crate::NavinError::Unauthorized)));
        let audit = client.query_audit_history_for_target(&company);
        // Only the add_company audit entry exists
        assert_eq!(audit.len(), 1);
    }

    #[test]
    fn test_reactivate_role_rejects_not_suspended() {
        let (env, client, admin) = setup();
        let carrier = Address::generate(&env);
        client.add_carrier(&admin, &carrier);
        let res = client.try_reactivate_role(&admin, &carrier, &crate::types::Role::Carrier);
        assert_eq!(res, Err(Ok(crate::NavinError::Unauthorized)));
    }

    #[test]
    fn test_reactivate_role_rejects_unassigned() {
        let (env, client, admin) = setup();
        let unassigned = Address::generate(&env);
        let res = client.try_reactivate_role(&admin, &unassigned, &crate::types::Role::Carrier);
        assert_eq!(res, Err(Ok(crate::NavinError::RoleMismatch)));
    }

    // ── raise_dispute suspension guard (issue #1366) ───────────────────────────

    /// Regression test for #1366: a carrier an admin has suspended for
    /// misconduct must not be able to call `raise_dispute` directly to
    /// freeze escrow on its own shipments — the same outcome
    /// `report_condition_breach`'s auto-dispute path already guards against.
    #[test]
    fn suspended_carrier_cannot_raise_dispute() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_carrier(&admin, &carrier);

        let reason_hash = BytesN::from_array(&env, &[0x99u8; 32]);
        let result = client.try_raise_dispute(&carrier, &shipment_id, &reason_hash);
        assert_eq!(
            result,
            Err(Ok(crate::NavinError::CarrierSuspended)),
            "a suspended carrier must not be able to raise a dispute"
        );

        // The shipment must remain untouched by the failed call.
        let shipment = client.get_shipment(&shipment_id);
        assert_eq!(shipment.status, ShipmentStatus::InTransit);
    }

    /// The sender and receiver must still be able to dispute a shipment
    /// whose carrier happens to be suspended.
    #[test]
    fn sender_and_receiver_can_still_raise_dispute_with_suspended_carrier() {
        let (env, client, admin) = setup();
        let (company, receiver, carrier, shipment_id, _) =
            create_in_transit_shipment(&env, &client, &admin);

        client.suspend_carrier(&admin, &carrier);

        let reason_hash = BytesN::from_array(&env, &[0x99u8; 32]);
        client.raise_dispute(&company, &shipment_id, &reason_hash);
        assert_eq!(
            client.get_shipment(&shipment_id).status,
            ShipmentStatus::Disputed
        );

        // Second shipment so we can check the receiver path too (the first
        // is now Disputed and can't be disputed again).
        let (_, _, carrier2, shipment_id2, _) = create_in_transit_shipment(&env, &client, &admin);
        client.suspend_carrier(&admin, &carrier2);
        let shipment2 = client.get_shipment(&shipment_id2);
        client.raise_dispute(&shipment2.receiver, &shipment_id2, &reason_hash);
        assert_eq!(
            client.get_shipment(&shipment_id2).status,
            ShipmentStatus::Disputed
        );
        let _ = receiver;
    }

    /// A reactivated carrier can raise disputes again.
    #[test]
    fn reactivated_carrier_can_raise_dispute_again() {
        let (env, client, admin) = setup();
        let (_, _, carrier, shipment_id, _) = create_in_transit_shipment(&env, &client, &admin);

        client.suspend_carrier(&admin, &carrier);
        client.reactivate_carrier(&admin, &carrier);

        let reason_hash = BytesN::from_array(&env, &[0x99u8; 32]);
        client.raise_dispute(&carrier, &shipment_id, &reason_hash);
        assert_eq!(
            client.get_shipment(&shipment_id).status,
            ShipmentStatus::Disputed
        );
    }
}
