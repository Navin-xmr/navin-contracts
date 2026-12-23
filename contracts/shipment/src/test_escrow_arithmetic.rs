//! # i128 Boundary Tests for Escrow Arithmetic Guards
//!
//! Validates that the checked arithmetic helpers (`checked_add_i128`,
//! `checked_sub_i128`, `checked_mul_div_i128`) correctly return
//! `NavinError::ArithmeticError` at the i128 boundaries and succeed
//! for representable values.

use crate::errors::NavinError;
use crate::{checked_add_i128, checked_mul_div_i128, checked_sub_i128};

// ── checked_add_i128 ─────────────────────────────────────────────────────────

#[test]
fn test_checked_add_zero_plus_zero() {
    assert_eq!(checked_add_i128(0, 0), Ok(0));
}

#[test]
fn test_checked_add_positive_values() {
    assert_eq!(checked_add_i128(100, 200), Ok(300));
}

#[test]
fn test_checked_add_max_plus_zero() {
    assert_eq!(checked_add_i128(i128::MAX, 0), Ok(i128::MAX));
}

#[test]
fn test_checked_add_max_plus_one_overflows() {
    assert_eq!(
        checked_add_i128(i128::MAX, 1),
        Err(NavinError::ArithmeticError),
        "i128::MAX + 1 must overflow"
    );
}

#[test]
fn test_checked_add_max_plus_max_overflows() {
    assert_eq!(
        checked_add_i128(i128::MAX, i128::MAX),
        Err(NavinError::ArithmeticError),
        "i128::MAX + i128::MAX must overflow"
    );
}

#[test]
fn test_checked_add_min_plus_negative_one_overflows() {
    assert_eq!(
        checked_add_i128(i128::MIN, -1),
        Err(NavinError::ArithmeticError),
        "i128::MIN + (-1) must underflow"
    );
}

#[test]
fn test_checked_add_min_plus_zero() {
    assert_eq!(checked_add_i128(i128::MIN, 0), Ok(i128::MIN));
}

#[test]
fn test_checked_add_negative_values() {
    assert_eq!(checked_add_i128(-50, -30), Ok(-80));
}

#[test]
fn test_checked_add_positive_and_negative_cancel() {
    assert_eq!(checked_add_i128(i128::MAX, i128::MIN), Ok(-1));
}

// ── checked_sub_i128 ─────────────────────────────────────────────────────────

#[test]
fn test_checked_sub_zero_minus_zero() {
    assert_eq!(checked_sub_i128(0, 0), Ok(0));
}

#[test]
fn test_checked_sub_positive_values() {
    assert_eq!(checked_sub_i128(300, 100), Ok(200));
}

#[test]
fn test_checked_sub_min_minus_one_overflows() {
    assert_eq!(
        checked_sub_i128(i128::MIN, 1),
        Err(NavinError::ArithmeticError),
        "i128::MIN - 1 must underflow"
    );
}

#[test]
fn test_checked_sub_max_minus_negative_one_overflows() {
    assert_eq!(
        checked_sub_i128(i128::MAX, -1),
        Err(NavinError::ArithmeticError),
        "i128::MAX - (-1) must overflow"
    );
}

#[test]
fn test_checked_sub_min_minus_zero() {
    assert_eq!(checked_sub_i128(i128::MIN, 0), Ok(i128::MIN));
}

#[test]
fn test_checked_sub_max_minus_zero() {
    assert_eq!(checked_sub_i128(i128::MAX, 0), Ok(i128::MAX));
}

#[test]
fn test_checked_sub_max_minus_max() {
    assert_eq!(checked_sub_i128(i128::MAX, i128::MAX), Ok(0));
}

#[test]
fn test_checked_sub_min_minus_min() {
    assert_eq!(checked_sub_i128(i128::MIN, i128::MIN), Ok(0));
}

// ── checked_mul_div_i128 ─────────────────────────────────────────────────────

#[test]
fn test_checked_mul_div_basic() {
    // 100 * 50 / 100 = 50
    assert_eq!(checked_mul_div_i128(100, 50, 100), Ok(50));
}

#[test]
fn test_checked_mul_div_divide_by_zero() {
    assert_eq!(
        checked_mul_div_i128(100, 50, 0),
        Err(NavinError::ArithmeticError),
        "Division by zero must return ArithmeticError"
    );
}

#[test]
fn test_checked_mul_div_max_times_one_over_one() {
    assert_eq!(checked_mul_div_i128(i128::MAX, 1, 1), Ok(i128::MAX));
}

#[test]
fn test_checked_mul_div_max_times_two_overflows() {
    assert_eq!(
        checked_mul_div_i128(i128::MAX, 2, 1),
        Err(NavinError::ArithmeticError),
        "i128::MAX * 2 must overflow before division"
    );
}

#[test]
fn test_checked_mul_div_max_times_max_overflows() {
    assert_eq!(
        checked_mul_div_i128(i128::MAX, i128::MAX, 1),
        Err(NavinError::ArithmeticError),
        "i128::MAX * i128::MAX must overflow"
    );
}

#[test]
fn test_checked_mul_div_min_times_negative_one_overflows() {
    // i128::MIN * (-1) overflows because |i128::MIN| > i128::MAX
    assert_eq!(
        checked_mul_div_i128(i128::MIN, -1, 1),
        Err(NavinError::ArithmeticError),
        "i128::MIN * (-1) must overflow"
    );
}

#[test]
fn test_checked_mul_div_min_product_divided_by_negative_one_errors() {
    // The product i128::MIN is representable, but i128::MIN / -1 is not:
    // the helper must return ArithmeticError rather than panic.
    assert_eq!(
        checked_mul_div_i128(i128::MIN, 1, -1),
        Err(NavinError::ArithmeticError),
        "i128::MIN / (-1) must return ArithmeticError"
    );
    assert_eq!(
        checked_mul_div_i128(i128::MIN / 2, 2, -1),
        Err(NavinError::ArithmeticError),
        "a product of i128::MIN divided by -1 must return ArithmeticError"
    );
}

#[test]
fn test_checked_mul_div_min_product_divided_by_one_succeeds() {
    assert_eq!(checked_mul_div_i128(i128::MIN, 1, 1), Ok(i128::MIN));
}

#[test]
fn test_checked_mul_div_zero_numerator() {
    assert_eq!(checked_mul_div_i128(0, i128::MAX, 1), Ok(0));
}

#[test]
fn test_checked_mul_div_zero_multiplier() {
    assert_eq!(checked_mul_div_i128(i128::MAX, 0, 1), Ok(0));
}

#[test]
fn test_checked_mul_div_large_but_representable() {
    // (i128::MAX / 2) * 2 / 1 should succeed (product is i128::MAX - 1)
    let half = i128::MAX / 2;
    assert_eq!(checked_mul_div_i128(half, 2, 1), Ok(half * 2));
}

#[test]
fn test_checked_mul_div_escrow_percentage_calculation() {
    // Simulates a milestone release: 1_000_000 * 30 / 100 = 300_000
    assert_eq!(
        checked_mul_div_i128(1_000_000, 30, 100),
        Ok(300_000),
        "Milestone percentage calculation must be exact"
    );
}

#[test]
fn test_checked_mul_div_truncates_remainder() {
    // 10 * 3 / 7 = 30/7 = 4 (truncated, not rounded)
    assert_eq!(
        checked_mul_div_i128(10, 3, 7),
        Ok(4),
        "Integer division must truncate toward zero"
    );
}

// ── TotalEscrowVolume overflow boundary tests (issue #519) ───────────────────
//
// These tests verify that the contract-wide volume tracker (`TotalEscrowVolume`)
// uses checked arithmetic and returns `ArithmeticError` rather than panicking
// when additions would overflow the i128 boundary.

mod total_escrow_volume_overflow {
    use crate::errors::NavinError;
    use crate::{storage, NavinShipment, NavinShipmentClient};
    use soroban_sdk::{contract, contractimpl, Address, Env};

    #[contract]
    struct MockToken;

    #[contractimpl]
    impl MockToken {
        pub fn decimals(_env: Env) -> u32 {
            7
        }
        pub fn transfer(_env: Env, _from: Address, _to: Address, _amount: i128) {}
    }

    fn setup() -> (Env, NavinShipmentClient<'static>, Address) {
        let (env, admin) = crate::test_utils::setup_env();
        let token = env.register(MockToken, ());
        let cid = env.register(NavinShipment, ());
        let client = NavinShipmentClient::new(&env, &cid);
        client.initialize(&admin, &token);
        (env, client, admin)
    }

    /// Seeding TotalEscrowVolume to i128::MAX then adding 1 must return
    /// ArithmeticError — overflow is caught by checked_add.
    #[test]
    fn test_overflow_at_max_plus_one_returns_arithmetic_error() {
        let (env, client, _admin) = setup();
        let cid = client.address.clone();

        // Seed the tracker to i128::MAX.
        env.as_contract(&cid, || {
            env.storage()
                .instance()
                .set(&crate::DataKey::TotalEscrowVolume, &i128::MAX);
        });

        let result = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, 1));

        assert_eq!(
            result,
            Err(NavinError::ArithmeticError),
            "adding 1 to i128::MAX must overflow and return ArithmeticError"
        );
    }

    /// i128::MAX + i128::MAX is the worst-case overflow; must not panic.
    #[test]
    fn test_overflow_max_plus_max_returns_arithmetic_error() {
        let (env, client, _admin) = setup();
        let cid = client.address.clone();

        env.as_contract(&cid, || {
            env.storage()
                .instance()
                .set(&crate::DataKey::TotalEscrowVolume, &i128::MAX);
        });

        let result = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, i128::MAX));

        assert_eq!(
            result,
            Err(NavinError::ArithmeticError),
            "i128::MAX + i128::MAX must return ArithmeticError"
        );
    }

    /// Filling the tracker to exactly i128::MAX in two steps must succeed.
    #[test]
    fn test_near_max_accumulation_succeeds_then_overflows() {
        let (env, client, _admin) = setup();
        let cid = client.address.clone();

        // Seed to i128::MAX - 100.
        env.as_contract(&cid, || {
            env.storage()
                .instance()
                .set(&crate::DataKey::TotalEscrowVolume, &(i128::MAX - 100));
        });

        // Adding exactly 100 fills to MAX — must succeed.
        let ok = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, 100));
        assert_eq!(ok, Ok(()), "filling to i128::MAX must succeed");

        // Verify the stored value.
        let volume = env.as_contract(&cid, || storage::get_total_escrow_volume(&env));
        assert_eq!(volume, i128::MAX);

        // One more unit overflows.
        let overflow = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, 1));
        assert_eq!(
            overflow,
            Err(NavinError::ArithmeticError),
            "adding 1 past i128::MAX must return ArithmeticError"
        );
    }

    /// From the default zero state, normal accumulation must work correctly.
    #[test]
    fn test_volume_tracker_accumulates_from_zero() {
        let (env, client, _admin) = setup();
        let cid = client.address.clone();

        let result = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, 5_000));
        assert_eq!(result, Ok(()));

        let volume = env.as_contract(&cid, || storage::get_total_escrow_volume(&env));
        assert_eq!(volume, 5_000);
    }

    // ── Issue #550: negative-value rejection for TotalEscrowVolume ───────────

    /// Passing a negative amount directly to `add_total_escrow_volume` must
    /// return `ArithmeticError` — negative volume deltas are never valid.
    #[test]
    fn test_negative_amount_rejected_by_volume_tracker() {
        let (env, client, _admin) = setup();
        let cid = client.address.clone();

        let result = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, -1));
        assert_eq!(
            result,
            Err(NavinError::ArithmeticError),
            "negative amount must return ArithmeticError"
        );
    }

    /// Large negative amount must also be rejected cleanly without panicking.
    #[test]
    fn test_large_negative_amount_rejected_by_volume_tracker() {
        let (env, client, _admin) = setup();
        let cid = client.address.clone();

        let result = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, i128::MIN));
        assert_eq!(
            result,
            Err(NavinError::ArithmeticError),
            "i128::MIN must return ArithmeticError"
        );
    }

    /// Volume tracker must remain unchanged after a rejected negative-amount
    /// call — the guard must be a pure check with no side-effects.
    #[test]
    fn test_volume_unchanged_after_negative_rejection() {
        let (env, client, _admin) = setup();
        let cid = client.address.clone();

        // Seed the tracker to a known value.
        let _ = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, 1_000));
        let before = env.as_contract(&cid, || storage::get_total_escrow_volume(&env));
        assert_eq!(before, 1_000);

        // Attempt a negative-amount update — must fail.
        let rejected = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, -500));
        assert_eq!(rejected, Err(NavinError::ArithmeticError));

        // The stored value must be unchanged.
        let after = env.as_contract(&cid, || storage::get_total_escrow_volume(&env));
        assert_eq!(
            after, 1_000,
            "volume must not change after a rejected negative-amount call"
        );
    }

    /// Zero is the boundary: passing 0 must succeed (it is a no-op addition,
    /// not a negative value).
    #[test]
    fn test_zero_amount_accepted_by_volume_tracker() {
        let (env, client, _admin) = setup();
        let cid = client.address.clone();

        let result = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, 0));
        assert_eq!(
            result,
            Ok(()),
            "zero amount must be accepted (it is not negative)"
        );
    }

    /// Verify the tracker correctly rejects negative amounts regardless of the
    /// current accumulated value — even when the tracker is at i128::MAX.
    #[test]
    fn test_negative_amount_rejected_when_volume_at_max() {
        let (env, client, _admin) = setup();
        let cid = client.address.clone();

        env.as_contract(&cid, || {
            env.storage()
                .instance()
                .set(&crate::DataKey::TotalEscrowVolume, &i128::MAX);
        });

        let result = env.as_contract(&cid, || storage::add_total_escrow_volume(&env, -1));
        assert_eq!(
            result,
            Err(NavinError::ArithmeticError),
            "negative amount must be rejected even when volume is at i128::MAX"
        );
    }
}

// =============================================================================
// Issue #617 — InvalidAmount boundary tests
// =============================================================================
//
// These tests verify that `NavinError::InvalidAmount` (code #14) is returned
// when callers supply out-of-range arguments:
//   • `set_platform_fee` when fee_bps > 1000
//   • `confirm_partial_delivery` when release_percent == 0 or > 100

mod invalid_amount_validation {
    extern crate std;

    use crate::errors::NavinError;
    use crate::{NavinShipment, NavinShipmentClient};
    use soroban_sdk::{testutils::Address as _, Address, BytesN, Env};

    #[soroban_sdk::contract]
    struct MockPlatformToken;

    #[soroban_sdk::contractimpl]
    impl MockPlatformToken {
        pub fn decimals(_env: Env) -> u32 {
            7
        }
        pub fn transfer(_env: Env, _from: Address, _to: Address, _amount: i128) {}
    }

    fn setup() -> (Env, NavinShipmentClient<'static>, Address) {
        let (env, admin) = crate::test_utils::setup_env();
        let token = env.register(MockPlatformToken, ());
        let cid = env.register(NavinShipment, ());
        let client = NavinShipmentClient::new(&env, &cid);
        client.initialize(&admin, &token);
        (env, client, admin)
    }

    fn check_invalid_amount(
        result: Result<
            Result<(), soroban_sdk::ConversionError>,
            Result<NavinError, soroban_sdk::InvokeError>,
        >,
    ) {
        match result {
            Err(Ok(e)) => assert_eq!(
                e,
                NavinError::InvalidAmount,
                "must return InvalidAmount (code #14)"
            ),
            Err(Err(e)) => {
                let s = std::format!("{:?}", e);
                assert!(
                    s.contains("InvalidAmount") || s.contains("Code(14)"),
                    "expected InvalidAmount in host error, got {:?}",
                    s
                );
            }
            Ok(_) => panic!("expected InvalidAmount error but call succeeded"),
        }
    }

    /// `set_platform_fee` with fee_bps = 1001 must return InvalidAmount.
    #[test]
    fn test_set_platform_fee_above_max_bps_returns_invalid_amount() {
        let (env, client, admin) = setup();
        env.mock_all_auths();
        let treasury = Address::generate(&env);
        let result = client.try_set_platform_fee(&admin, &1001u32, &treasury);
        check_invalid_amount(result);
    }

    /// `set_platform_fee` with fee_bps = 1000 must succeed (boundary is inclusive).
    #[test]
    fn test_set_platform_fee_at_max_bps_succeeds() {
        let (env, client, admin) = setup();
        env.mock_all_auths();
        let treasury = Address::generate(&env);
        let result = client.try_set_platform_fee(&admin, &1000u32, &treasury);
        assert!(
            matches!(result, Ok(Ok(()))),
            "fee_bps=1000 must succeed (boundary)"
        );
    }

    /// `confirm_partial_delivery` with release_percent = 0 must return InvalidAmount.
    /// The guard fires before the shipment lookup, so no shipment is needed.
    #[test]
    fn test_confirm_partial_delivery_zero_percent_returns_invalid_amount() {
        let (env, client, _admin) = setup();
        env.mock_all_auths();
        let receiver = Address::generate(&env);
        let hash = BytesN::from_array(&env, &[1u8; 32]);
        let result = client.try_confirm_partial_delivery(&receiver, &1u64, &hash, &0u32);
        check_invalid_amount(result);
    }

    /// `confirm_partial_delivery` with release_percent = 101 must return InvalidAmount.
    #[test]
    fn test_confirm_partial_delivery_over_hundred_percent_returns_invalid_amount() {
        let (env, client, _admin) = setup();
        env.mock_all_auths();
        let receiver = Address::generate(&env);
        let hash = BytesN::from_array(&env, &[2u8; 32]);
        let result = client.try_confirm_partial_delivery(&receiver, &1u64, &hash, &101u32);
        check_invalid_amount(result);
    }
}
