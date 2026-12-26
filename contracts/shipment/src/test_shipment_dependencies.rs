#[cfg(test)]
mod tests {
    use crate::{test_utils, NavinError, NavinShipment, NavinShipmentClient, ShipmentStatus};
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

    fn create(
        env: &Env,
        client: &NavinShipmentClient<'static>,
        admin: &Address,
        seed: u8,
    ) -> (Address, u64) {
        let company = Address::generate(env);
        let receiver = Address::generate(env);
        let carrier = Address::generate(env);
        let hash = BytesN::from_array(env, &[seed; 32]);
        client.add_company(admin, &company);
        client.add_carrier(admin, &carrier);
        crate::test_utils::allow_carrier(client, &company, &carrier);
        let id = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash,
            &Vec::new(env),
            &(env.ledger().timestamp() + 10_000),
        );
        (company, id)
    }

    #[test]
    fn add_shipment_dependency_success() {
        let (env, client, admin) = setup();
        let (company, a) = create(&env, &client, &admin, 1);
        let b = {
            let receiver = Address::generate(&env);
            let carrier = Address::generate(&env);
            let hash = BytesN::from_array(&env, &[2u8; 32]);
            client.add_carrier(&admin, &carrier);
            crate::test_utils::allow_carrier(&client, &company, &carrier);
            client.create_shipment(
                &company,
                &receiver,
                &carrier,
                &hash,
                &Vec::new(&env),
                &(env.ledger().timestamp() + 10_000),
            )
        };

        client.add_shipment_dependency(&company, &a, &b);

        env.as_contract(&client.address, || {
            let deps = crate::storage::get_shipment_prerequisites(&env, a);
            assert_eq!(deps.len(), 1);
            assert_eq!(deps.get(0).unwrap(), b);
        });
    }

    #[test]
    fn add_shipment_dependency_rejects_duplicate_and_keeps_list() {
        let (env, client, admin) = setup();
        let (company, a) = create(&env, &client, &admin, 10);
        let b = {
            let receiver = Address::generate(&env);
            let carrier = Address::generate(&env);
            let hash = BytesN::from_array(&env, &[11u8; 32]);
            client.add_carrier(&admin, &carrier);
            crate::test_utils::allow_carrier(&client, &company, &carrier);
            client.create_shipment(
                &company,
                &receiver,
                &carrier,
                &hash,
                &Vec::new(&env),
                &(env.ledger().timestamp() + 10_000),
            )
        };

        client.add_shipment_dependency(&company, &a, &b);
        let res = client.try_add_shipment_dependency(&company, &a, &b);
        assert_eq!(res, Err(Ok(NavinError::DuplicateDependency)));

        env.as_contract(&client.address, || {
            let deps = crate::storage::get_shipment_prerequisites(&env, a);
            assert_eq!(deps.len(), 1);
        });
    }

    #[test]
    fn add_shipment_dependency_enforces_cap() {
        let (env, client, admin) = setup();
        let (company, dependent) = create(&env, &client, &admin, 20);

        for i in 0..10u8 {
            let receiver = Address::generate(&env);
            let carrier = Address::generate(&env);
            let hash = BytesN::from_array(&env, &[100 + i; 32]);
            client.add_carrier(&admin, &carrier);
            crate::test_utils::allow_carrier(&client, &company, &carrier);
            let prereq = client.create_shipment(
                &company,
                &receiver,
                &carrier,
                &hash,
                &Vec::new(&env),
                &(env.ledger().timestamp() + 10_000),
            );
            client.add_shipment_dependency(&company, &dependent, &prereq);
        }

        let receiver = Address::generate(&env);
        let carrier = Address::generate(&env);
        let hash = BytesN::from_array(&env, &[200u8; 32]);
        client.add_carrier(&admin, &carrier);
        crate::test_utils::allow_carrier(&client, &company, &carrier);
        let extra = client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &hash,
            &Vec::new(&env),
            &(env.ledger().timestamp() + 10_000),
        );

        let res = client.try_add_shipment_dependency(&company, &dependent, &extra);
        assert_eq!(res, Err(Ok(NavinError::DependencyLimitExceeded)));

        env.as_contract(&client.address, || {
            let deps = crate::storage::get_shipment_prerequisites(&env, dependent);
            assert_eq!(deps.len(), 10);
        });
    }

    #[test]
    fn add_shipment_dependency_rejects_direct_cycle() {
        let (env, client, admin) = setup();
        let (company, a) = create(&env, &client, &admin, 30);
        let b = {
            let receiver = Address::generate(&env);
            let carrier = Address::generate(&env);
            let hash = BytesN::from_array(&env, &[31u8; 32]);
            client.add_carrier(&admin, &carrier);
            crate::test_utils::allow_carrier(&client, &company, &carrier);
            client.create_shipment(
                &company,
                &receiver,
                &carrier,
                &hash,
                &Vec::new(&env),
                &(env.ledger().timestamp() + 10_000),
            )
        };

        client.add_shipment_dependency(&company, &a, &b);
        let res = client.try_add_shipment_dependency(&company, &b, &a);
        assert_eq!(res, Err(Ok(NavinError::CircularDependency)));
    }

    #[test]
    fn add_shipment_dependency_rejects_longer_cycle() {
        let (env, client, admin) = setup();
        let (company, a) = create(&env, &client, &admin, 40);
        let b = {
            let receiver = Address::generate(&env);
            let carrier = Address::generate(&env);
            let hash = BytesN::from_array(&env, &[41u8; 32]);
            client.add_carrier(&admin, &carrier);
            crate::test_utils::allow_carrier(&client, &company, &carrier);
            client.create_shipment(
                &company,
                &receiver,
                &carrier,
                &hash,
                &Vec::new(&env),
                &(env.ledger().timestamp() + 10_000),
            )
        };
        let c = {
            let receiver = Address::generate(&env);
            let carrier = Address::generate(&env);
            let hash = BytesN::from_array(&env, &[42u8; 32]);
            client.add_carrier(&admin, &carrier);
            crate::test_utils::allow_carrier(&client, &company, &carrier);
            client.create_shipment(
                &company,
                &receiver,
                &carrier,
                &hash,
                &Vec::new(&env),
                &(env.ledger().timestamp() + 10_000),
            )
        };

        client.add_shipment_dependency(&company, &a, &b); // a depends on b
        client.add_shipment_dependency(&company, &b, &c); // b depends on c
        let res = client.try_add_shipment_dependency(&company, &c, &a); // c depends on a -> cycle
        assert_eq!(res, Err(Ok(NavinError::CircularDependency)));
    }

    #[test]
    fn add_shipment_dependency_rejects_non_created_dependent() {
        let (env, client, admin) = setup();
        let (company, a) = create(&env, &client, &admin, 50);
        let b = {
            let receiver = Address::generate(&env);
            let carrier = Address::generate(&env);
            let hash = BytesN::from_array(&env, &[51u8; 32]);
            client.add_carrier(&admin, &carrier);
            crate::test_utils::allow_carrier(&client, &company, &carrier);
            client.create_shipment(
                &company,
                &receiver,
                &carrier,
                &hash,
                &Vec::new(&env),
                &(env.ledger().timestamp() + 10_000),
            )
        };

        // Move dependent out of Created.
        let shipment = client.get_shipment(&a);
        let carrier = shipment.carrier.clone();
        let status_hash = BytesN::from_array(&env, &[55u8; 32]);
        client.update_status(&carrier, &a, &ShipmentStatus::InTransit, &status_hash);

        let res = client.try_add_shipment_dependency(&company, &a, &b);
        assert_eq!(res, Err(Ok(NavinError::InvalidStatus)));
    }
}
