//! Verify that per-address data stays in persistent rather than instance storage.

use crate::{
    storage,
    test_helpers::setup_initialized_shipment_env,
    types::{CreationQuotaTracker, DataKey, Role},
};
use soroban_sdk::{testutils::Address as _, Address, Vec};

#[test]
fn test_instance_storage_bounded_with_companies() {
    let (env, client, _admin, _token) = setup_initialized_shipment_env();
    let mut companies = Vec::new(&env);

    env.as_contract(&client.address, || {
        for _ in 0..50 {
            let company = Address::generate(&env);
            storage::set_role(&env, &company, &Role::Company);
            storage::set_company_shipment_limit(&env, &company, 100);
            storage::set_creation_quota(
                &env,
                &company,
                &CreationQuotaTracker {
                    count: 0,
                    window_start: env.ledger().timestamp(),
                },
            );
            companies.push_back(company);
        }

        for company in companies.iter() {
            for key in [
                DataKey::UserRole(company.clone(), Role::Company),
                DataKey::CompanyShipmentLimit(company.clone()),
                DataKey::CompanyCreationQuota(company.clone()),
            ] {
                assert!(env.storage().persistent().has(&key));
                assert!(!env.storage().instance().has(&key));
            }
        }
    });
}

#[test]
fn test_instance_storage_bounded_with_carriers() {
    let (env, client, _admin, _token) = setup_initialized_shipment_env();
    let company = Address::generate(&env);
    let mut carriers = Vec::new(&env);

    env.as_contract(&client.address, || {
        storage::set_role(&env, &company, &Role::Company);
        for _ in 0..50 {
            let carrier = Address::generate(&env);
            storage::set_role(&env, &carrier, &Role::Carrier);
            storage::add_carrier_to_whitelist(&env, &company, &carrier);
            carriers.push_back(carrier);
        }

        for carrier in carriers.iter() {
            for key in [
                DataKey::UserRole(carrier.clone(), Role::Carrier),
                DataKey::CarrierWhitelist(company.clone(), carrier),
            ] {
                assert!(env.storage().persistent().has(&key));
                assert!(!env.storage().instance().has(&key));
            }
        }
    });
}

#[test]
fn test_per_address_counters_and_suspensions_use_persistent_storage() {
    let (env, client, _admin, _token) = setup_initialized_shipment_env();
    let company = Address::generate(&env);
    let carrier = Address::generate(&env);

    env.as_contract(&client.address, || {
        storage::set_role(&env, &company, &Role::Company);
        storage::set_role(&env, &carrier, &Role::Carrier);
        storage::increment_active_shipment_count(&env, &company);
        storage::suspend_company(&env, &company);
        storage::suspend_role(&env, &carrier, &Role::Carrier);

        for key in [
            DataKey::ActiveShipmentCount(company.clone()),
            DataKey::CompanySuspended(company.clone()),
            DataKey::RoleSuspended(carrier.clone(), Role::Carrier),
        ] {
            assert!(env.storage().persistent().has(&key));
            assert!(!env.storage().instance().has(&key));
        }
    });
}
