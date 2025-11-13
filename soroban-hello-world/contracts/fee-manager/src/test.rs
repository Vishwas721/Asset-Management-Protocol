#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, FeeManager);
    let client = FeeManagerClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin);
}

#[test]
fn test_set_fee_config() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, FeeManager);
    let client = FeeManagerClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let manager = Address::generate(&env);

    client.initialize(&admin);
    client.set_fee_config(&manager, &200, &2500); // 2% management, 25% performance

    let config = client.get_fee_config(&manager);
    assert_eq!(config.management_fee_bps, 200);
    assert_eq!(config.performance_fee_bps, 2500);
}

#[test]
fn test_calculate_management_fee() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, FeeManager);
    let client = FeeManagerClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let manager = Address::generate(&env);

    client.initialize(&admin);
    client.set_fee_config(&manager, &100, &2000); // 1% management

    // Calculate fee for 1,000,000 tokens over 365 days
    let fee = client.calculate_management_fee(&manager, &1_000_000, &365);
    assert_eq!(fee, 10_000); // 1% of 1,000,000
}

#[test]
fn test_performance_fee_calculation() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, FeeManager);
    let client = FeeManagerClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let manager = Address::generate(&env);
    let portfolio_client = Address::generate(&env);

    client.initialize(&admin);
    client.set_fee_config(&manager, &100, &2000); // 20% performance

    // Set initial high water mark
    client.set_high_water_mark(&portfolio_client, &manager, &1_000_000);

    // Calculate performance fee on profit
    let fee = client.calculate_performance_fee(&manager, &portfolio_client, &1_200_000);
    assert_eq!(fee, 40_000); // 20% of 200,000 profit
}
