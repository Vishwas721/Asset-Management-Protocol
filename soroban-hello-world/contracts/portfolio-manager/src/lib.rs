#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, Vec, token};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Manager,
    AccessControl,
    FeeManager,
    Compliance,
    Portfolio(Address),  // client address -> Portfolio
    TotalAssets(Address), // client address -> total value
    Initialized,
}

#[derive(Clone)]
#[contracttype]
pub struct Portfolio {
    pub client: Address,
    pub assets: Map<Address, i128>,  // token address -> amount
    pub created_at: u64,
    pub last_rebalanced: u64,
}

#[derive(Clone)]
#[contracttype]
pub struct AssetAllocation {
    pub token: Address,
    pub target_percentage: u32,  // basis points (100 = 1%)
}

#[contract]
pub struct PortfolioManager;

#[contractimpl]
impl PortfolioManager {
    /// Initialize the portfolio manager with required contract addresses
    pub fn initialize(
        env: Env,
        manager: Address,
        access_control: Address,
        fee_manager: Address,
        compliance: Address,
    ) {
        if env.storage().instance().has(&DataKey::Initialized) {
            panic!("Already initialized");
        }

        env.storage().instance().set(&DataKey::Manager, &manager);
        env.storage().instance().set(&DataKey::AccessControl, &access_control);
        env.storage().instance().set(&DataKey::FeeManager, &fee_manager);
        env.storage().instance().set(&DataKey::Compliance, &compliance);
        env.storage().instance().set(&DataKey::Initialized, &true);
    }

    /// Create a new portfolio for a client
    pub fn create_portfolio(env: Env, client: Address, manager: Address) {
        manager.require_auth();
        
        // Check if portfolio already exists
        let key = DataKey::Portfolio(client.clone());
        if env.storage().persistent().has(&key) {
            panic!("Portfolio already exists");
        }

        let portfolio = Portfolio {
            client: client.clone(),
            assets: Map::new(&env),
            created_at: env.ledger().timestamp(),
            last_rebalanced: env.ledger().timestamp(),
        };

        env.storage().persistent().set(&key, &portfolio);
    }

    /// Deposit assets into a client's portfolio
    pub fn deposit(
        env: Env,
        client: Address,
        token: Address,
        amount: i128,
        from: Address,
    ) {
        from.require_auth();

        let key = DataKey::Portfolio(client.clone());
        let mut portfolio: Portfolio = env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| panic!("Portfolio not found"));

        // Transfer tokens to contract
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&from, &env.current_contract_address(), &amount);

        // Update portfolio
        let current_amount = portfolio.assets.get(token.clone()).unwrap_or(0);
        portfolio.assets.set(token, current_amount + amount);

        env.storage().persistent().set(&key, &portfolio);

        env.events().publish(
            (symbol_short!("deposit"), client.clone()),
            (token, amount),
        );
    }

    /// Withdraw assets from a client's portfolio
    pub fn withdraw(
        env: Env,
        client: Address,
        token: Address,
        amount: i128,
        to: Address,
    ) {
        client.require_auth();

        let key = DataKey::Portfolio(client.clone());
        let mut portfolio: Portfolio = env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| panic!("Portfolio not found"));

        let current_amount = portfolio.assets.get(token.clone())
            .unwrap_or_else(|| panic!("Asset not found"));

        if current_amount < amount {
            panic!("Insufficient balance");
        }

        // Transfer tokens from contract
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&env.current_contract_address(), &to, &amount);

        // Update portfolio
        portfolio.assets.set(token.clone(), current_amount - amount);

        env.storage().persistent().set(&key, &portfolio);

        env.events().publish(
            (symbol_short!("withdraw"), client.clone()),
            (token, amount),
        );
    }

    /// Rebalance a client's portfolio to target allocations
    pub fn rebalance(
        env: Env,
        client: Address,
        manager: Address,
        target_allocations: Vec<AssetAllocation>,
    ) {
        manager.require_auth();

        let key = DataKey::Portfolio(client.clone());
        let mut portfolio: Portfolio = env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| panic!("Portfolio not found"));

        // Validate target allocations sum to 10000 basis points (100%)
        let mut total_percentage: u32 = 0;
        for i in 0..target_allocations.len() {
            total_percentage += target_allocations.get(i).unwrap().target_percentage;
        }
        if total_percentage != 10000 {
            panic!("Target allocations must sum to 100%");
        }

        // Update last rebalanced timestamp
        portfolio.last_rebalanced = env.ledger().timestamp();
        env.storage().persistent().set(&key, &portfolio);

        env.events().publish(
            (symbol_short!("rebalance"), client),
            manager,
        );
    }

    /// Get a client's portfolio
    pub fn get_portfolio(env: Env, client: Address) -> Portfolio {
        let key = DataKey::Portfolio(client);
        env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| panic!("Portfolio not found"))
    }

    /// Get asset balance for a client
    pub fn get_asset_balance(env: Env, client: Address, token: Address) -> i128 {
        let key = DataKey::Portfolio(client);
        let portfolio: Portfolio = env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| panic!("Portfolio not found"));
        
        portfolio.assets.get(token).unwrap_or(0)
    }

    /// Transfer assets between portfolios (for asset manager operations)
    pub fn transfer_between_portfolios(
        env: Env,
        from_client: Address,
        to_client: Address,
        token: Address,
        amount: i128,
        manager: Address,
    ) {
        manager.require_auth();

        let from_key = DataKey::Portfolio(from_client.clone());
        let to_key = DataKey::Portfolio(to_client.clone());

        let mut from_portfolio: Portfolio = env.storage().persistent()
            .get(&from_key)
            .unwrap_or_else(|| panic!("Source portfolio not found"));
        
        let mut to_portfolio: Portfolio = env.storage().persistent()
            .get(&to_key)
            .unwrap_or_else(|| panic!("Destination portfolio not found"));

        let from_amount = from_portfolio.assets.get(token.clone())
            .unwrap_or_else(|| panic!("Asset not found in source portfolio"));

        if from_amount < amount {
            panic!("Insufficient balance");
        }

        // Update portfolios
        from_portfolio.assets.set(token.clone(), from_amount - amount);
        let to_amount = to_portfolio.assets.get(token.clone()).unwrap_or(0);
        to_portfolio.assets.set(token.clone(), to_amount + amount);

        env.storage().persistent().set(&from_key, &from_portfolio);
        env.storage().persistent().set(&to_key, &to_portfolio);

        env.events().publish(
            (symbol_short!("transfer"), from_client, to_client),
            (token, amount),
        );
    }
}

mod test;
