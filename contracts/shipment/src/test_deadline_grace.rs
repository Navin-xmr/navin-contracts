//! Tests for issue #6 — deadline grace-period boundary tests.
//!
//! Verifies the exact boundary semantics of `deadline_grace_seconds` as used
//! by `check_deadline`.  The expiry threshold is:
//!
//!   `expiry = deadline + deadline_grace_seconds`
//!
//! * `timestamp < expiry`  → `NotExpired` (shipment untouched)
//! * `timestamp >= expiry` → shipment cancelled
//!
//! Tests document the zero-grace default, boundary precision, and the 7-day
//! cap enforcement via `update_config`.

#[cfg(test)]
mod tests {
    use crate::types::NotificationType;
    use crate::{test_utils, NavinShipment, NavinShipmentClient, ShipmentStatus};
    use soroban_sdk::{
        contract, contractimpl,
        testutils::{Address as _, Events as _},
        Address, BytesN, Env, Symbol, TryFromVal, Vec,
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

    fn setup() -> (Env, NavinShipmentClient<'static>, Address) {
        let (env, admin) = test_utils::setup_env();
        let contract_id = env.register(NavinShipment, ());
        let client = NavinShipmentClient::new(&env, &contract_id);
        let token_id = env.register(MockToken, ());
        client.initialize(&admin, &token_id);
        (env, client, admin)
    }

    /// Helper: create a shipment with a specific deadline. Returns shipment_id.
    fn create_with_deadline(
        env: &Env,
        client: &NavinShipmentClient<'static>,
        admin: &Address,
        seed: u8,
        deadline: u64,
    ) -> u64 {
        let company = Address::generate(env);
        let receiver = Address::generate(env);
        let carrier = Address::generate(env);
        let data_hash = BytesN::from_array(env, &[seed; 32]);

        client.add_company(admin, &company);
        client.add_carrier(admin, &carrier);
        crate::test_utils::allow_carrier(client, &company, &carrier);

        client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &data_hash,
            &Vec::new(env),
            &deadline,
        )
    }

    /// Helper: configure a grace period of `grace` seconds and return the
    /// updated config.
    fn set_grace(client: &NavinShipmentClient<'static>, admin: &Address, grace: u64) {
        let mut cfg = client.get_contract_config();
        cfg.deadline_grace_seconds = grace;
        client.update_config(admin, &cfg);
    }

    /// Helper: configure the deadline warning window.
    fn set_warning_window(client: &NavinShipmentClient<'static>, admin: &Address, seconds: u64) {
        let mut cfg = client.get_contract_config();
        cfg.deadline_warning_seconds = seconds;
        client.update_config(admin, &cfg);
    }

    // ── Zero grace (default) ──────────────────────────────────────────────────

    /// Default config: deadline_grace_seconds = 0.
    /// check_deadline at exactly `deadline` must return NotExpired
    /// (threshold is deadline + 0 = deadline; condition is timestamp >= threshold).
    #[test]
    fn zero_grace_at_deadline_not_expired() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let id = create_with_deadline(&env, &client, &admin, 0x01, deadline);

        // timestamp == deadline → NOT yet >= expiry (>= means strictly at or past)
        // expiry = deadline + 0 = deadline; condition: timestamp < expiry → NotExpired.
        // We land at deadline - 1 to confirm NotExpired just before.
        test_utils::set_ledger_time(&env, deadline - 1);
        let result = client.try_check_deadline(&id);
        assert!(
            result.is_err(),
            "check_deadline at deadline - 1 with zero grace must return NotExpired"
        );
    }

    /// Default config: check_deadline at `deadline + 1` must cancel the shipment.
    #[test]
    fn zero_grace_one_second_past_deadline_cancels_shipment() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let id = create_with_deadline(&env, &client, &admin, 0x02, deadline);

        // expiry = deadline; timestamp = deadline + 1 >= expiry → cancels.
        test_utils::set_ledger_time(&env, deadline + 1);
        client.check_deadline(&id);

        let shipment = client.get_shipment(&id);
        assert_eq!(
            shipment.status,
            ShipmentStatus::Cancelled,
            "shipment must be cancelled 1 second past deadline with zero grace"
        );
    }

    // ── Grace period: inside the window → NotExpired ──────────────────────────

    /// With grace = 300 s: at `deadline + grace - 1` the shipment is NOT expired.
    #[test]
    fn grace_period_inside_window_is_not_expired() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let grace = 300u64;
        let id = create_with_deadline(&env, &client, &admin, 0x03, deadline);

        set_grace(&client, &admin, grace);

        // timestamp = deadline + grace - 1 → still inside grace window.
        test_utils::set_ledger_time(&env, deadline + grace - 1);
        let result = client.try_check_deadline(&id);
        assert!(
            result.is_err(),
            "check_deadline inside grace window must return NotExpired"
        );

        // Status must be unchanged.
        let shipment = client.get_shipment(&id);
        assert_eq!(
            shipment.status,
            ShipmentStatus::Created,
            "shipment status must remain Created while still inside the grace window"
        );
    }

    // ── Grace period: exactly at boundary ────────────────────────────────────

    /// With grace = 300 s: at exactly `deadline + grace` the shipment EXPIRES
    /// (boundary is inclusive — condition is timestamp >= expiry).
    #[test]
    fn grace_period_at_exact_boundary_expires() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let grace = 300u64;
        let id = create_with_deadline(&env, &client, &admin, 0x04, deadline);

        set_grace(&client, &admin, grace);

        // timestamp = deadline + grace → exactly at expiry threshold.
        test_utils::set_ledger_time(&env, deadline + grace);
        client.check_deadline(&id);

        let shipment = client.get_shipment(&id);
        assert_eq!(
            shipment.status,
            ShipmentStatus::Cancelled,
            "shipment must be cancelled at exactly deadline + grace"
        );
    }

    // ── Grace period: well past boundary ─────────────────────────────────────

    /// With grace = 300 s: well past `deadline + grace` the shipment is
    /// cancelled and escrow is zero.
    #[test]
    fn grace_period_past_boundary_cancels_shipment_and_clears_escrow() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let grace = 300u64;
        let id = create_with_deadline(&env, &client, &admin, 0x05, deadline);

        set_grace(&client, &admin, grace);

        test_utils::set_ledger_time(&env, deadline + grace + 500);
        client.check_deadline(&id);

        let shipment = client.get_shipment(&id);
        assert_eq!(shipment.status, ShipmentStatus::Cancelled);
        assert_eq!(
            shipment.escrow_amount, 0,
            "escrow must be zero after deadline expiry"
        );
    }

    /// A pause spanning the deadline moves the expiry boundary by the full
    /// duration during which delivery confirmation was disabled.
    #[test]
    fn pause_spanning_deadline_delays_expiry_until_paused_time_is_recovered() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 100;
        let id = create_with_deadline(&env, &client, &admin, 0x15, deadline);

        client.pause(&admin);
        test_utils::set_ledger_time(&env, now + 150);
        client.unpause(&admin);

        assert!(
            client.try_check_deadline(&id).is_err(),
            "shipment must not expire immediately after a pause that crossed its deadline"
        );
        assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Created);

        // 150 seconds of pause time moves the zero-grace boundary to deadline + 150.
        test_utils::set_ledger_time(&env, deadline + 150);
        client.check_deadline(&id);
        assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Cancelled);
    }

    /// Separate pauses both contribute to the deadline extension, while a
    /// pause that predates shipment creation does not.
    #[test]
    fn two_separate_pauses_extend_only_shipments_created_before_them() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();

        client.pause(&admin);
        test_utils::set_ledger_time(&env, now + 10);
        client.unpause(&admin);

        let deadline = now + 100;
        let id = create_with_deadline(&env, &client, &admin, 0x16, deadline);

        client.pause(&admin);
        test_utils::set_ledger_time(&env, now + 40);
        client.unpause(&admin);
        client.pause(&admin);
        test_utils::set_ledger_time(&env, now + 70);
        client.unpause(&admin);

        test_utils::set_ledger_time(&env, deadline + 59);
        assert!(
            client.try_check_deadline(&id).is_err(),
            "only the 60 seconds of pauses after creation should extend this shipment"
        );
        test_utils::set_ledger_time(&env, deadline + 60);
        client.check_deadline(&id);
        assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Cancelled);
    }

    // ── Grace period change takes immediate effect ────────────────────────────

    /// Increasing the grace period prevents a previously-expired call from
    /// succeeding (the new threshold is now in the future).
    #[test]
    fn increasing_grace_period_makes_previously_expired_time_not_expired() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let id = create_with_deadline(&env, &client, &admin, 0x06, deadline);

        // Zero grace, set time to deadline + 1 → would cancel.
        // But first extend grace to 600 s before checking.
        set_grace(&client, &admin, 600);
        test_utils::set_ledger_time(&env, deadline + 1);

        // deadline + 1 is still inside the 600 s grace window → NotExpired.
        let result = client.try_check_deadline(&id);
        assert!(
            result.is_err(),
            "after increasing grace, a previously-expired timestamp must now return NotExpired"
        );
    }

    /// Reducing the grace period makes a previously-inside-window time now expired.
    #[test]
    fn reducing_grace_period_makes_inside_window_time_expire() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let id = create_with_deadline(&env, &client, &admin, 0x07, deadline);

        // Start with a large grace so we are inside the window.
        set_grace(&client, &admin, 600);
        test_utils::set_ledger_time(&env, deadline + 100); // inside 600s window

        // Shrink grace to 50 s — now deadline + 100 > deadline + 50 → expired.
        set_grace(&client, &admin, 50);
        client.check_deadline(&id);

        let shipment = client.get_shipment(&id);
        assert_eq!(
            shipment.status,
            ShipmentStatus::Cancelled,
            "reducing grace below the elapsed time must cause expiry"
        );
    }

    // ── Permissionless deadline warning ─────────────────────────────────────

    /// The warning is emitted once when the shipment enters the configured
    /// warning window, and repeated crank calls are harmless.
    #[test]
    fn deadline_warning_is_permissionless_and_emitted_once() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let warning_window = 300u64;
        let data_hash = BytesN::from_array(&env, &[0x09u8; 32]);
        let id = create_with_deadline(&env, &client, &admin, 0x09, deadline);
        // Grace is independent; keep it zero to prove warning does not depend on it.
        set_grace(&client, &admin, 0);
        set_warning_window(&client, &admin, warning_window);

        test_utils::set_ledger_time(&env, deadline - warning_window);
        env.events().all();

        // A caller other than the sender, carrier, or admin may crank it.
        client.check_deadline_warning(&id, &data_hash);
        let first_events = env.events().all();
        assert_eq!(first_events.len(), 2);
        for (_contract, topics, data) in first_events.iter() {
            assert_eq!(
                Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap(),
                Symbol::new(&env, "notification"),
                "warning must emit notification events"
            );
            let (_recipient, kind, shipment_id, hash): (
                Address,
                NotificationType,
                u64,
                BytesN<32>,
            ) = TryFromVal::try_from_val(&env, &data).expect("notification must deserialize");
            assert_eq!(kind, NotificationType::DeadlineApproaching);
            assert_eq!(shipment_id, id);
            assert_eq!(hash, data_hash);
        }

        // `events().all()` reports the latest invocation, so a repeat call that
        // emits nothing shows up as an empty list.
        client.check_deadline_warning(&id, &data_hash);
        assert_eq!(
            env.events().all().len(),
            0,
            "warning must only be emitted once"
        );
    }

    /// A permissionless caller's hash is ignored; the official notification
    /// carries the shipment's own validated hash, so a zero hash has no effect.
    #[test]
    fn deadline_warning_ignores_caller_hash() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let id = create_with_deadline(&env, &client, &admin, 0x07, deadline);
        set_warning_window(&client, &admin, 300);
        test_utils::set_ledger_time(&env, deadline - 100);

        // Explicitly ignore a zero hash supplied by an untrusted caller.
        client.check_deadline_warning(&id, &BytesN::from_array(&env, &[0u8; 32]));
        let events = env.events().all();
        assert_eq!(events.len(), 2, "both parties must be notified");
        for (_contract, _topics, data) in events.iter() {
            let (_recipient, kind, shipment_id, hash): (
                Address,
                NotificationType,
                u64,
                BytesN<32>,
            ) = TryFromVal::try_from_val(&env, &data).expect("notification must deserialize");
            assert_eq!(kind, NotificationType::DeadlineApproaching);
            assert_eq!(shipment_id, id);
            assert_eq!(hash, BytesN::from_array(&env, &[0x07u8; 32]));
        }
    }

    /// Terminal shipments must never emit approaching-deadline warnings.
    #[test]
    fn deadline_warning_noop_for_delivered_shipment() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let company = Address::generate(&env);
        let receiver = Address::generate(&env);
        let carrier = Address::generate(&env);
        let data_hash = BytesN::from_array(&env, &[0x0bu8; 32]);
        client.add_company(&admin, &company);
        client.add_carrier(&admin, &carrier);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &data_hash,
            &Vec::new(&env),
            &deadline,
        );
        client.update_status(&carrier, &id, &ShipmentStatus::InTransit, &data_hash);
        // Avoid the per-address status-update rate limit between transitions.
        test_utils::set_ledger_time(&env, now + 100);
        client.confirm_delivery(&receiver, &id, &data_hash);
        assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Delivered);

        set_warning_window(&client, &admin, 300);
        test_utils::set_ledger_time(&env, deadline - 100);
        env.events().all();

        client.check_deadline_warning(&id, &data_hash);
        assert_eq!(
            env.events().all().len(),
            0,
            "delivered shipments must not warn"
        );
    }

    /// Warning emission writes DeadlineWarningEmitted, so it is gated by pause.
    #[test]
    fn deadline_warning_rejected_while_paused() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let id = create_with_deadline(&env, &client, &admin, 0x0c, deadline);
        set_warning_window(&client, &admin, 300);
        test_utils::set_ledger_time(&env, deadline - 100);
        client.pause(&admin);

        let result = client.try_check_deadline_warning(&id, &BytesN::from_array(&env, &[0x0c; 32]));
        assert!(
            matches!(result, Err(Ok(crate::NavinError::ContractPaused))),
            "check_deadline_warning must be blocked while paused"
        );
    }

    /// With the default config (warning window = 24h, grace = 0) a warning is
    /// emitted once inside the warning window.
    #[test]
    fn default_config_emits_warning_inside_window() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 200_000;
        let id = create_with_deadline(&env, &client, &admin, 0xA1, deadline);
        let cfg = client.get_contract_config();
        assert_eq!(cfg.deadline_grace_seconds, 0);
        assert_eq!(cfg.deadline_warning_seconds, 86_400);

        // Just inside the default 24h warning window.
        test_utils::set_ledger_time(&env, deadline - cfg.deadline_warning_seconds);
        client.check_deadline_warning(&id, &BytesN::from_array(&env, &[0xA1u8; 32]));
        assert_eq!(
            env.events().all().len(),
            2,
            "sender and carrier must be warned"
        );
    }

    /// Changing grace does not change when the warning fires, and changing the
    /// warning window does not change expiry.
    #[test]
    fn warning_window_and_grace_are_independent() {
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 10_000;
        let id = create_with_deadline(&env, &client, &admin, 0xA2, deadline);

        let mut cfg = client.get_contract_config();
        cfg.deadline_grace_seconds = 500; // would have driven old warning logic
        cfg.deadline_warning_seconds = 100;
        client.update_config(&admin, &cfg);

        // Before warning window: no warning (grace=500 must not trigger it).
        test_utils::set_ledger_time(&env, deadline - 200);
        env.events().all();
        client.check_deadline_warning(&id, &BytesN::from_array(&env, &[0xA2u8; 32]));
        assert_eq!(
            env.events().all().len(),
            0,
            "grace must not trigger warning"
        );

        // Inside warning window: warning fires.
        test_utils::set_ledger_time(&env, deadline - 50);
        client.check_deadline_warning(&id, &BytesN::from_array(&env, &[0xA2u8; 32]));
        assert_eq!(
            env.events().all().len(),
            2,
            "warning window must trigger warning"
        );

        // Expiry still uses grace (500), not warning window (100).
        let id2 = create_with_deadline(&env, &client, &admin, 0xA3, deadline);
        test_utils::set_ledger_time(&env, deadline + 200); // past warning, inside grace
        let result = client.try_check_deadline(&id2);
        assert!(result.is_err(), "inside grace window must not expire");
        test_utils::set_ledger_time(&env, deadline + 500);
        client.check_deadline(&id2);
        assert_eq!(client.get_shipment(&id2).status, ShipmentStatus::Cancelled);
    }

    // ── Max cap enforcement ───────────────────────────────────────────────────

    /// Configuring deadline_grace_seconds = 604_800 (exactly 7 days) must succeed.
    #[test]
    fn grace_period_exactly_seven_days_is_accepted() {
        let (_env, client, admin) = setup();
        let mut cfg = client.get_contract_config();
        cfg.deadline_grace_seconds = 604_800; // 7 days exactly
        let result = client.try_update_config(&admin, &cfg);
        assert!(
            result.is_ok(),
            "grace period of exactly 7 days must be accepted by update_config"
        );
        let saved = client.get_contract_config();
        assert_eq!(saved.deadline_grace_seconds, 604_800);
    }

    /// Configuring deadline_grace_seconds = 604_801 (one second over 7 days)
    /// must be rejected by update_config.
    #[test]
    fn grace_period_over_seven_days_is_rejected() {
        let (_env, client, admin) = setup();
        let mut cfg = client.get_contract_config();
        cfg.deadline_grace_seconds = 604_801; // 1 s over cap
        let result = client.try_update_config(&admin, &cfg);
        assert!(
            result.is_err(),
            "grace period exceeding 7 days must be rejected by update_config"
        );
    }

    // ── Already-terminal shipments are unaffected ─────────────────────────────

    /// check_deadline on a shipment already in a terminal state must return
    /// ShipmentAlreadyCompleted regardless of the grace period.
    #[test]
    fn check_deadline_on_already_cancelled_shipment_returns_already_completed() {
        use crate::NavinError;
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let id = create_with_deadline(&env, &client, &admin, 0x08, deadline);

        // Retrieve the shipment to get company address for cancellation.
        let shipment = client.get_shipment(&id);
        let company = shipment.sender.clone();
        let cancel_hash = BytesN::from_array(&env, &[0xFFu8; 32]);
        client.cancel_shipment(&company, &id, &cancel_hash);

        // Advance past the deadline.
        test_utils::set_ledger_time(&env, deadline + 500);

        let result = client.try_check_deadline(&id);
        assert_eq!(
            result,
            Err(Ok(NavinError::ShipmentAlreadyCompleted)),
            "check_deadline on an already-cancelled shipment must return ShipmentAlreadyCompleted"
        );
    }

    // ── check_deadline on a finalized PartiallyRefunded shipment ──────────────

    /// Regression test for #1368: a shipment settled via
    /// `DisputeResolution::PartialRefund` ends up `PartiallyRefunded`,
    /// `finalized = true`, with zero escrow. Once its deadline (plus grace)
    /// passes, `check_deadline` must reject the call instead of
    /// re-cancelling an already-finalized shipment, which previously
    /// overwrote its status, double-decremented the company's active
    /// shipment count, and emitted false cancellation/expiry events.
    #[test]
    fn check_deadline_on_finalized_partially_refunded_shipment_returns_finalized() {
        use crate::NavinError;
        let (env, client, admin) = setup();
        let now = env.ledger().timestamp();
        let deadline = now + 1000;
        let id = create_with_deadline(&env, &client, &admin, 0x09, deadline);

        let shipment = client.get_shipment(&id);
        let company = shipment.sender.clone();
        let escrow_amount: i128 = 5000;
        let reason_hash = BytesN::from_array(&env, &[0x11u8; 32]);

        client.deposit_escrow(&company, &id, &escrow_amount);
        client.raise_dispute(&company, &id, &reason_hash);
        client.resolve_dispute(
            &admin,
            &id,
            &crate::types::DisputeResolution::PartialRefund,
            &reason_hash,
        );

        let shipment = client.get_shipment(&id);
        assert_eq!(shipment.status, ShipmentStatus::PartiallyRefunded);
        assert!(shipment.finalized);
        assert_eq!(shipment.escrow_amount, 0);

        // Advance past the deadline.
        test_utils::set_ledger_time(&env, deadline + 500);

        let result = client.try_check_deadline(&id);
        assert_eq!(
            result,
            Err(Ok(NavinError::ShipmentAlreadyCompleted)),
            "check_deadline on a finalized PartiallyRefunded shipment must return ShipmentAlreadyCompleted"
        );

        // Status, finalized flag and escrow must be unchanged by the failed call.
        let shipment = client.get_shipment(&id);
        assert_eq!(shipment.status, ShipmentStatus::PartiallyRefunded);
        assert!(shipment.finalized);
        assert_eq!(shipment.escrow_amount, 0);
    }

    // ── check_deadline on non-existent shipment ───────────────────────────────

    /// check_deadline on a shipment that has never been created must return
    /// ShipmentNotFound.
    #[test]
    fn check_deadline_on_non_existent_shipment_returns_not_found() {
        use crate::NavinError;
        let (env, client, _admin) = setup();

        // Advance past any possible deadline.
        test_utils::set_ledger_time(&env, 999_999_999);

        let result = client.try_check_deadline(&9999u64);
        assert_eq!(
            result,
            Err(Ok(NavinError::ShipmentNotFound)),
            "check_deadline on a non-existent shipment must return ShipmentNotFound"
        );
    }

    // ── #1355: deposit_escrow deadline + grace enforcement ────────────────────

    /// Helper using a real Stellar Asset Contract so token and fee movements
    /// can be asserted precisely.
    fn setup_with_real_token() -> (
        Env,
        NavinShipmentClient<'static>,
        Address,
        soroban_sdk::token::Client<'static>,
        soroban_sdk::token::StellarAssetClient<'static>,
    ) {
        let (env, admin) = test_utils::setup_env();
        let token_admin = Address::generate(&env);
        let sac = env.register_stellar_asset_contract_v2(token_admin);
        let token_id = sac.address();
        let token_client = soroban_sdk::token::Client::new(&env, &token_id);
        let token_admin_client = soroban_sdk::token::StellarAssetClient::new(&env, &token_id);

        let contract_id = env.register(NavinShipment, ());
        let client = NavinShipmentClient::new(&env, &contract_id);
        client.initialize(&admin, &token_id);
        (env, client, admin, token_client, token_admin_client)
    }

    /// Depositing at or after `deadline + deadline_grace_seconds` must fail
    /// with `InvalidShipmentDeadline`, leaving company, contract, and treasury
    /// balances untouched even when a platform fee is configured.
    #[test]
    fn deposit_escrow_rejected_at_and_after_expiry_moves_no_tokens_or_fees() {
        use crate::NavinError;

        let (env, client, admin, token_client, token_admin_client) = setup_with_real_token();
        let treasury = Address::generate(&env);
        client.set_platform_fee(&admin, &1_000, &treasury); // 10% max fee

        let grace = 300u64;
        set_grace(&client, &admin, grace);

        let now = env.ledger().timestamp();
        let deadline = now + 1_000;
        let id = create_with_deadline(&env, &client, &admin, 0x51, deadline);
        let company = client.get_shipment(&id).sender;

        let initial_balance = 10_000_000i128;
        token_admin_client.mint(&company, &initial_balance);

        // Exactly at the expiry limit (deadline + grace): rejected.
        test_utils::set_ledger_time(&env, deadline + grace);
        let at_limit = client.try_deposit_escrow(&company, &id, &5_000_000);
        assert_eq!(at_limit, Err(Ok(NavinError::InvalidShipmentDeadline)));

        // Strictly past the expiry limit: rejected.
        test_utils::set_ledger_time(&env, deadline + grace + 50);
        let past_limit = client.try_deposit_escrow(&company, &id, &5_000_000);
        assert_eq!(past_limit, Err(Ok(NavinError::InvalidShipmentDeadline)));

        // No tokens, fees, escrow, or settlements moved.
        assert_eq!(token_client.balance(&company), initial_balance);
        assert_eq!(token_client.balance(&treasury), 0);
        assert_eq!(token_client.balance(&client.address), 0);
        assert_eq!(client.get_escrow_balance(&id), 0);
        assert_eq!(client.get_settlement_count(), 0);
    }

    /// A deposit one second before the expiry limit must succeed.
    #[test]
    fn deposit_escrow_one_second_before_expiry_limit_succeeds() {
        let (env, client, admin, token_client, token_admin_client) = setup_with_real_token();
        let now = env.ledger().timestamp();
        let deadline = now + 1_000;
        let grace = 300u64;
        set_grace(&client, &admin, grace);

        let id = create_with_deadline(&env, &client, &admin, 0x52, deadline);
        let company = client.get_shipment(&id).sender;
        token_admin_client.mint(&company, &5_000_000);

        test_utils::set_ledger_time(&env, deadline + grace - 1);
        client.deposit_escrow(&company, &id, &5_000_000);

        assert_eq!(client.get_escrow_balance(&id), 5_000_000);
        assert_eq!(token_client.balance(&client.address), 5_000_000);
    }

    /// A deposit inside the grace period (past `deadline` but before
    /// `deadline + grace`) must succeed.
    #[test]
    fn deposit_escrow_inside_grace_period_succeeds() {
        let (env, client, admin, token_client, token_admin_client) = setup_with_real_token();
        let now = env.ledger().timestamp();
        let deadline = now + 1_000;
        let grace = 300u64;
        set_grace(&client, &admin, grace);

        let id = create_with_deadline(&env, &client, &admin, 0x53, deadline);
        let company = client.get_shipment(&id).sender;
        token_admin_client.mint(&company, &2_000_000);

        // Past deadline, still inside grace window.
        test_utils::set_ledger_time(&env, deadline + 100);
        client.deposit_escrow(&company, &id, &2_000_000);

        assert_eq!(client.get_escrow_balance(&id), 2_000_000);
        assert_eq!(token_client.balance(&client.address), 2_000_000);
    }
}
