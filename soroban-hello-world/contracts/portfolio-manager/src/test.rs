#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_initialize() {
    let env = Env::default();
    let contract_id = env.register_contract(None, PortfolioManager);
    let client = PortfolioManagerClient::new(&env, &contract_id);

    let manager = Address::generate(&env);
    let access_control = Address::generate(&env);
    let fee_manager = Address::generate(&env);
    let compliance = Address::generate(&env);

    client.initialize(&manager, &access_control, &fee_manager, &compliance);
}

#[test]
fn test_create_portfolio() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, PortfolioManager);
    let client = PortfolioManagerClient::new(&env, &contract_id);

    let manager = Address::generate(&env);
    let access_control = Address::generate(&env);
    let fee_manager = Address::generate(&env);
    let compliance = Address::generate(&env);
    let portfolio_client = Address::generate(&env);

    client.initialize(&manager, &access_control, &fee_manager, &compliance);
    client.create_portfolio(&portfolio_client, &manager);

    let portfolio = client.get_portfolio(&portfolio_client);
    assert_eq!(portfolio.client, portfolio_client);
}
