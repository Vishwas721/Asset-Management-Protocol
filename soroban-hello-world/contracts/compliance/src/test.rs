#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, Map};

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, Compliance);
    let client = ComplianceClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin, &1_000, &1_000_000_000);
}

#[test]
fn test_allowed_tokens() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, Compliance);
    let client = ComplianceClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let token = Address::generate(&env);

    client.initialize(&admin, &1_000, &1_000_000_000);
    client.add_allowed_token(&token);

    assert!(client.is_token_allowed(&token));

    client.remove_allowed_token(&token);
    assert!(!client.is_token_allowed(&token));
}

#[test]
fn test_blocked_addresses() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, Compliance);
    let client = ComplianceClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let blocked_address = Address::generate(&env);

    client.initialize(&admin, &1_000, &1_000_000_000);
    client.block_address(&blocked_address);

    assert!(client.is_address_blocked(&blocked_address));
}

#[test]
fn test_client_limits() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, Compliance);
    let client = ComplianceClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let portfolio_client = Address::generate(&env);

    client.initialize(&admin, &1_000, &1_000_000_000);
    client.set_client_limits(&portfolio_client, &100_000, &500_000, &3000);

    let limits = client.get_client_limits(&portfolio_client);
    assert_eq!(limits.max_single_transaction, 100_000);
    assert_eq!(limits.daily_withdrawal_limit, 500_000);
    assert_eq!(limits.max_asset_concentration, 3000);
}

#[test]
fn test_check_transaction() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, Compliance);
    let client = ComplianceClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let portfolio_client = Address::generate(&env);
    let token = Address::generate(&env);

    client.initialize(&admin, &1_000, &1_000_000_000);
    client.add_allowed_token(&token);
    client.set_client_limits(&portfolio_client, &100_000, &500_000, &5000);

    // Test compliant transaction
    let check = client.check_transaction(
        &portfolio_client,
        &token,
        &50_000,
        &TransactionType::Deposit,
    );
    assert!(check.passed);
}

#[test]
fn test_concentration_check() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, Compliance);
    let client = ComplianceClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let portfolio_client = Address::generate(&env);
    let token1 = Address::generate(&env);
    let token2 = Address::generate(&env);

    client.initialize(&admin, &1_000, &1_000_000_000);
    client.set_client_limits(&portfolio_client, &100_000, &500_000, &6000); // Max 60%

    let mut asset_values = Map::new(&env);
    asset_values.set(token1, 550_000); // 55%
    asset_values.set(token2, 450_000); // 45%

    let check = client.check_concentration(&portfolio_client, &asset_values);
    assert!(check.passed);
}
