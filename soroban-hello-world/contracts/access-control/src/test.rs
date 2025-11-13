#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, AccessControl);
    let client = AccessControlClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin);

    assert!(client.has_role(&admin, &Role::Admin));
}

#[test]
fn test_grant_and_revoke_role() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, AccessControl);
    let client = AccessControlClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    client.initialize(&admin);
    client.grant_role(&user, &Role::Manager);

    assert!(client.has_role(&user, &Role::Manager));

    client.revoke_role(&user, &Role::Manager);
    assert!(!client.has_role(&user, &Role::Manager));
}

#[test]
fn test_assign_manager() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, AccessControl);
    let client = AccessControlClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let manager = Address::generate(&env);
    let portfolio_client = Address::generate(&env);

    client.initialize(&admin);
    client.grant_role(&manager, &Role::Manager);
    client.assign_manager(&manager, &portfolio_client);

    assert_eq!(client.get_manager(&portfolio_client), manager);
    assert!(client.is_authorized(&manager, &portfolio_client));
}
