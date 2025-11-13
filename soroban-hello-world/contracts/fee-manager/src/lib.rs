#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    ManagementFeeBps(Address), // manager address -> basis points
    PerformanceFeeBps(Address), // manager address -> basis points
    AccruedFees(Address, Address), // (manager, token) -> amount
    LastFeeCollection(Address, Address), // (client, manager) -> timestamp
    HighWaterMark(Address, Address), // (client, manager) -> value
    Initialized,
}

#[derive(Clone)]
#[contracttype]
pub struct FeeConfig {
    pub management_fee_bps: u32,    // Annual management fee in basis points (100 = 1%)
    pub performance_fee_bps: u32,   // Performance fee in basis points (2000 = 20%)
    pub collection_period: u64,     // Minimum time between fee collections (seconds)
}

#[derive(Clone)]
#[contracttype]
pub struct FeeCalculation {
    pub management_fee: i128,
    pub performance_fee: i128,
    pub total_fee: i128,
}

#[contract]
pub struct FeeManager;

#[contractimpl]
impl FeeManager {
    /// Initialize the fee manager
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Initialized) {
            panic!("Already initialized");
        }

        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Initialized, &true);
    }

    /// Set fee configuration for a manager
    pub fn set_fee_config(
        env: Env,
        manager: Address,
        management_fee_bps: u32,
        performance_fee_bps: u32,
    ) {
        let admin: Address = env.storage().instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic!("Not initialized"));
        admin.require_auth();

        // Validate fee ranges (max 5% management, max 30% performance)
        if management_fee_bps > 500 {
            panic!("Management fee too high (max 5%)");
        }
        if performance_fee_bps > 3000 {
            panic!("Performance fee too high (max 30%)");
        }

        env.storage().persistent()
            .set(&DataKey::ManagementFeeBps(manager.clone()), &management_fee_bps);
        env.storage().persistent()
            .set(&DataKey::PerformanceFeeBps(manager.clone()), &performance_fee_bps);

        env.events().publish(
            (symbol_short!("fee_cfg"), manager),
            (management_fee_bps, performance_fee_bps),
        );
    }

    /// Get fee configuration for a manager
    pub fn get_fee_config(env: Env, manager: Address) -> FeeConfig {
        let management_fee_bps: u32 = env.storage().persistent()
            .get(&DataKey::ManagementFeeBps(manager.clone()))
            .unwrap_or(100); // Default 1%
        
        let performance_fee_bps: u32 = env.storage().persistent()
            .get(&DataKey::PerformanceFeeBps(manager))
            .unwrap_or(2000); // Default 20%

        FeeConfig {
            management_fee_bps,
            performance_fee_bps,
            collection_period: 2592000, // 30 days in seconds
        }
    }

    /// Calculate management fee based on AUM and time period
    pub fn calculate_management_fee(
        env: Env,
        manager: Address,
        aum: i128, // Assets under management
        days: u32,
    ) -> i128 {
        let fee_config = Self::get_fee_config(env, manager);
        
        // Annual fee calculation: AUM * fee_bps / 10000 * days / 365
        let annual_fee = aum
            .checked_mul(fee_config.management_fee_bps as i128)
            .unwrap()
            .checked_div(10000)
            .unwrap();
        
        annual_fee
            .checked_mul(days as i128)
            .unwrap()
            .checked_div(365)
            .unwrap()
    }

    /// Calculate performance fee based on profits above high water mark
    pub fn calculate_performance_fee(
        env: Env,
        manager: Address,
        client: Address,
        current_value: i128,
    ) -> i128 {
        let fee_config = Self::get_fee_config(env.clone(), manager.clone());
        
        let hwm_key = DataKey::HighWaterMark(client.clone(), manager.clone());
        let high_water_mark: i128 = env.storage().persistent()
            .get(&hwm_key)
            .unwrap_or(0);

        if current_value > high_water_mark {
            let profit = current_value - high_water_mark;
            let fee = profit
                .checked_mul(fee_config.performance_fee_bps as i128)
                .unwrap()
                .checked_div(10000)
                .unwrap();
            
            // Update high water mark
            env.storage().persistent().set(&hwm_key, &current_value);
            
            fee
        } else {
            0
        }
    }

    /// Calculate total fees for a client portfolio
    pub fn calculate_total_fees(
        env: Env,
        manager: Address,
        client: Address,
        current_value: i128,
        days_since_last_collection: u32,
    ) -> FeeCalculation {
        let management_fee = Self::calculate_management_fee(
            env.clone(),
            manager.clone(),
            current_value,
            days_since_last_collection,
        );

        let performance_fee = Self::calculate_performance_fee(
            env,
            manager,
            client,
            current_value,
        );

        let total_fee = management_fee + performance_fee;

        FeeCalculation {
            management_fee,
            performance_fee,
            total_fee,
        }
    }

    /// Accrue fees for a manager (adds to pending collection)
    pub fn accrue_fees(
        env: Env,
        manager: Address,
        token: Address,
        amount: i128,
    ) {
        let key = DataKey::AccruedFees(manager.clone(), token.clone());
        let current_accrued: i128 = env.storage().persistent()
            .get(&key)
            .unwrap_or(0);
        
        let new_accrued = current_accrued + amount;
        env.storage().persistent().set(&key, &new_accrued);

        env.events().publish(
            (symbol_short!("accrue"), manager, token),
            amount,
        );
    }

    /// Get accrued fees for a manager
    pub fn get_accrued_fees(env: Env, manager: Address, token: Address) -> i128 {
        let key = DataKey::AccruedFees(manager, token);
        env.storage().persistent()
            .get(&key)
            .unwrap_or(0)
    }

    /// Collect accrued fees (transfer to manager)
    pub fn collect_fees(
        env: Env,
        manager: Address,
        token: Address,
    ) -> i128 {
        manager.require_auth();

        let key = DataKey::AccruedFees(manager.clone(), token.clone());
        let accrued: i128 = env.storage().persistent()
            .get(&key)
            .unwrap_or(0);

        if accrued == 0 {
            panic!("No fees to collect");
        }

        // Reset accrued fees
        env.storage().persistent().set(&key, &0i128);

        env.events().publish(
            (symbol_short!("collect"), manager, token),
            accrued,
        );

        accrued
    }

    /// Update last fee collection timestamp
    pub fn update_last_collection(env: Env, client: Address, manager: Address) {
        let key = DataKey::LastFeeCollection(client, manager);
        let timestamp = env.ledger().timestamp();
        env.storage().persistent().set(&key, &timestamp);
    }

    /// Get last fee collection timestamp
    pub fn get_last_collection(env: Env, client: Address, manager: Address) -> u64 {
        let key = DataKey::LastFeeCollection(client, manager);
        env.storage().persistent()
            .get(&key)
            .unwrap_or(0)
    }

    /// Set high water mark for performance fee calculation
    pub fn set_high_water_mark(
        env: Env,
        client: Address,
        manager: Address,
        value: i128,
    ) {
        manager.require_auth();

        let key = DataKey::HighWaterMark(client, manager);
        env.storage().persistent().set(&key, &value);
    }

    /// Get high water mark
    pub fn get_high_water_mark(env: Env, client: Address, manager: Address) -> i128 {
        let key = DataKey::HighWaterMark(client, manager);
        env.storage().persistent()
            .get(&key)
            .unwrap_or(0)
    }
}

mod test;
