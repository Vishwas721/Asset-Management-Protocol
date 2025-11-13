#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, Vec};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    MinPortfolioValue,
    MaxPortfolioValue,
    AllowedTokens,
    BlockedAddresses,
    ClientLimits(Address),        // client address -> ClientLimits
    TransactionHistory(Address),  // client address -> Vec<Transaction>
    DailyTransactionCount(Address, u64), // (client, day) -> count
    Initialized,
}

#[derive(Clone)]
#[contracttype]
pub struct ClientLimits {
    pub max_single_transaction: i128,
    pub daily_withdrawal_limit: i128,
    pub max_asset_concentration: u32, // basis points (5000 = 50%)
}

#[derive(Clone)]
#[contracttype]
pub struct Transaction {
    pub client: Address,
    pub token: Address,
    pub amount: i128,
    pub transaction_type: TransactionType,
    pub timestamp: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[contracttype]
pub enum TransactionType {
    Deposit,
    Withdrawal,
    Rebalance,
}

#[derive(Clone)]
#[contracttype]
pub struct ComplianceCheck {
    pub passed: bool,
    pub reason: soroban_sdk::String,
}

#[contract]
pub struct Compliance;

#[contractimpl]
impl Compliance {
    /// Initialize the compliance contract
    pub fn initialize(
        env: Env,
        admin: Address,
        min_portfolio_value: i128,
        max_portfolio_value: i128,
    ) {
        if env.storage().instance().has(&DataKey::Initialized) {
            panic!("Already initialized");
        }

        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::MinPortfolioValue, &min_portfolio_value);
        env.storage().instance().set(&DataKey::MaxPortfolioValue, &max_portfolio_value);
        env.storage().instance().set(&DataKey::AllowedTokens, &Vec::<Address>::new(&env));
        env.storage().instance().set(&DataKey::BlockedAddresses, &Vec::<Address>::new(&env));
        env.storage().instance().set(&DataKey::Initialized, &true);
    }

    /// Add a token to the allowed list
    pub fn add_allowed_token(env: Env, token: Address) {
        let admin: Address = env.storage().instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic!("Not initialized"));
        admin.require_auth();

        let mut allowed: Vec<Address> = env.storage().instance()
            .get(&DataKey::AllowedTokens)
            .unwrap_or_else(|| Vec::new(&env));

        // Check if token is already allowed
        for i in 0..allowed.len() {
            if allowed.get(i).unwrap() == token {
                return; // Already allowed
            }
        }

        allowed.push_back(token.clone());
        env.storage().instance().set(&DataKey::AllowedTokens, &allowed);

        env.events().publish((symbol_short!("allow"), token), true);
    }

    /// Remove a token from the allowed list
    pub fn remove_allowed_token(env: Env, token: Address) {
        let admin: Address = env.storage().instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic!("Not initialized"));
        admin.require_auth();

        let mut allowed: Vec<Address> = env.storage().instance()
            .get(&DataKey::AllowedTokens)
            .unwrap_or_else(|| Vec::new(&env));

        let mut new_allowed = Vec::new(&env);
        for i in 0..allowed.len() {
            let current_token = allowed.get(i).unwrap();
            if current_token != token {
                new_allowed.push_back(current_token);
            }
        }

        env.storage().instance().set(&DataKey::AllowedTokens, &new_allowed);

        env.events().publish((symbol_short!("allow"), token), false);
    }

    /// Check if a token is allowed
    pub fn is_token_allowed(env: Env, token: Address) -> bool {
        let allowed: Vec<Address> = env.storage().instance()
            .get(&DataKey::AllowedTokens)
            .unwrap_or_else(|| Vec::new(&env));

        for i in 0..allowed.len() {
            if allowed.get(i).unwrap() == token {
                return true;
            }
        }
        false
    }

    /// Block an address
    pub fn block_address(env: Env, address: Address) {
        let admin: Address = env.storage().instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic!("Not initialized"));
        admin.require_auth();

        let mut blocked: Vec<Address> = env.storage().instance()
            .get(&DataKey::BlockedAddresses)
            .unwrap_or_else(|| Vec::new(&env));

        blocked.push_back(address.clone());
        env.storage().instance().set(&DataKey::BlockedAddresses, &blocked);

        env.events().publish((symbol_short!("block"), address), true);
    }

    /// Check if an address is blocked
    pub fn is_address_blocked(env: Env, address: Address) -> bool {
        let blocked: Vec<Address> = env.storage().instance()
            .get(&DataKey::BlockedAddresses)
            .unwrap_or_else(|| Vec::new(&env));

        for i in 0..blocked.len() {
            if blocked.get(i).unwrap() == address {
                return true;
            }
        }
        false
    }

    /// Set client-specific limits
    pub fn set_client_limits(
        env: Env,
        client: Address,
        max_single_transaction: i128,
        daily_withdrawal_limit: i128,
        max_asset_concentration: u32,
    ) {
        let admin: Address = env.storage().instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic!("Not initialized"));
        admin.require_auth();

        if max_asset_concentration > 10000 {
            panic!("Concentration cannot exceed 100%");
        }

        let limits = ClientLimits {
            max_single_transaction,
            daily_withdrawal_limit,
            max_asset_concentration,
        };

        env.storage().persistent()
            .set(&DataKey::ClientLimits(client.clone()), &limits);

        env.events().publish((symbol_short!("limits"), client), limits);
    }

    /// Get client limits
    pub fn get_client_limits(env: Env, client: Address) -> ClientLimits {
        env.storage().persistent()
            .get(&DataKey::ClientLimits(client))
            .unwrap_or(ClientLimits {
                max_single_transaction: i128::MAX,
                daily_withdrawal_limit: i128::MAX,
                max_asset_concentration: 5000, // Default 50%
            })
    }

    /// Check if a transaction is compliant
    pub fn check_transaction(
        env: Env,
        client: Address,
        token: Address,
        amount: i128,
        transaction_type: TransactionType,
    ) -> ComplianceCheck {
        // Check if address is blocked
        if Self::is_address_blocked(env.clone(), client.clone()) {
            return ComplianceCheck {
                passed: false,
                reason: soroban_sdk::String::from_str(&env, "Address is blocked"),
            };
        }

        // Check if token is allowed
        if !Self::is_token_allowed(env.clone(), token.clone()) {
            return ComplianceCheck {
                passed: false,
                reason: soroban_sdk::String::from_str(&env, "Token not allowed"),
            };
        }

        // Get client limits
        let limits = Self::get_client_limits(env.clone(), client.clone());

        // Check transaction amount limit
        if amount > limits.max_single_transaction {
            return ComplianceCheck {
                passed: false,
                reason: soroban_sdk::String::from_str(&env, "Exceeds transaction limit"),
            };
        }

        // Check daily withdrawal limit for withdrawals
        if transaction_type == TransactionType::Withdrawal {
            let today = env.ledger().timestamp() / 86400; // Day number
            let daily_key = DataKey::DailyTransactionCount(client.clone(), today);
            let daily_total: i128 = env.storage().temporary()
                .get(&daily_key)
                .unwrap_or(0);

            if daily_total + amount > limits.daily_withdrawal_limit {
                return ComplianceCheck {
                    passed: false,
                    reason: soroban_sdk::String::from_str(&env, "Exceeds daily limit"),
                };
            }

            // Update daily withdrawal count
            env.storage().temporary().set(&daily_key, &(daily_total + amount));
        }

        ComplianceCheck {
            passed: true,
            reason: soroban_sdk::String::from_str(&env, "Compliant"),
        }
    }

    /// Record a transaction
    pub fn record_transaction(
        env: Env,
        client: Address,
        token: Address,
        amount: i128,
        transaction_type: TransactionType,
    ) {
        let transaction = Transaction {
            client: client.clone(),
            token,
            amount,
            transaction_type,
            timestamp: env.ledger().timestamp(),
        };

        let key = DataKey::TransactionHistory(client.clone());
        let mut history: Vec<Transaction> = env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| Vec::new(&env));

        history.push_back(transaction.clone());
        env.storage().persistent().set(&key, &history);

        env.events().publish(
            (symbol_short!("tx"), client),
            transaction,
        );
    }

    /// Get transaction history for a client
    pub fn get_transaction_history(env: Env, client: Address) -> Vec<Transaction> {
        let key = DataKey::TransactionHistory(client);
        env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| Vec::new(&env))
    }

    /// Check portfolio concentration limits
    pub fn check_concentration(
        env: Env,
        client: Address,
        asset_values: Map<Address, i128>, // token -> value
    ) -> ComplianceCheck {
        let limits = Self::get_client_limits(env.clone(), client);

        let mut total_value: i128 = 0;
        let keys = asset_values.keys();
        
        for i in 0..keys.len() {
            let token = keys.get(i).unwrap();
            let value = asset_values.get(token).unwrap();
            total_value += value;
        }

        if total_value == 0 {
            return ComplianceCheck {
                passed: true,
                reason: soroban_sdk::String::from_str(&env, "Empty portfolio"),
            };
        }

        // Check each asset concentration
        for i in 0..keys.len() {
            let token = keys.get(i).unwrap();
            let value = asset_values.get(token).unwrap();
            let concentration_bps = (value * 10000) / total_value;

            if concentration_bps > limits.max_asset_concentration as i128 {
                return ComplianceCheck {
                    passed: false,
                    reason: soroban_sdk::String::from_str(&env, "Exceeds concentration limit"),
                };
            }
        }

        ComplianceCheck {
            passed: true,
            reason: soroban_sdk::String::from_str(&env, "Within limits"),
        }
    }
}

mod test;
