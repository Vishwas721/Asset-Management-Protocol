# Asset Management Protocol - Integration Example

This document provides a step-by-step integration example showing how all four contracts work together to provide a complete asset management solution.

## Scenario

**ABC Asset Management** wants to manage portfolios for their clients using the Stellar blockchain. They need to:
1. Register as professional asset managers
2. Onboard clients with proper compliance checks
3. Set up fee structures
4. Manage client portfolios with proper authorization
5. Collect management and performance fees

## Step-by-Step Integration

### Phase 1: System Initialization

```rust
// Step 1.1: Deploy all contracts
let access_control_id = deploy_contract("access-control");
let fee_manager_id = deploy_contract("fee-manager");
let compliance_id = deploy_contract("compliance");
let portfolio_manager_id = deploy_contract("portfolio-manager");

// Step 1.2: Initialize Access Control
let admin = Address::from_string("GA...");
access_control.initialize(admin);

// Step 1.3: Initialize Fee Manager
fee_manager.initialize(admin);

// Step 1.4: Initialize Compliance with portfolio limits
compliance.initialize(
    admin,
    10_000,           // Minimum portfolio value: $10,000
    100_000_000       // Maximum portfolio value: $100M
);

// Step 1.5: Initialize Portfolio Manager with contract references
let manager = Address::from_string("GB...");
portfolio_manager.initialize(
    manager,
    access_control_id,
    fee_manager_id,
    compliance_id
);
```

### Phase 2: Configure Compliance Rules

```rust
// Step 2.1: Add allowed tokens (stablecoins and major assets)
let usdc = Address::from_string("USDC_TOKEN_ADDRESS");
let xlm = Address::from_string("XLM_TOKEN_ADDRESS");
let btc = Address::from_string("BTC_TOKEN_ADDRESS");

compliance.add_allowed_token(usdc);
compliance.add_allowed_token(xlm);
compliance.add_allowed_token(btc);

// Step 2.2: Set default client limits
let default_limits = ClientLimits {
    max_single_transaction: 1_000_000,     // $1M per transaction
    daily_withdrawal_limit: 5_000_000,     // $5M per day
    max_asset_concentration: 5000,         // 50% max in single asset
};

// These will be customized per client based on their profile
```

### Phase 3: Register Asset Manager

```rust
// Step 3.1: Grant manager role to ABC Asset Management
let abc_manager = Address::from_string("GB_ABC_MANAGER");
access_control.grant_role(abc_manager, Role::Manager);

// Step 3.2: Configure fee structure for ABC Asset Management
fee_manager.set_fee_config(
    abc_manager,
    150,    // 1.5% annual management fee
    2000    // 20% performance fee
);

// Step 3.3: Verify manager registration
assert!(access_control.has_role(abc_manager, Role::Manager));
let fee_config = fee_manager.get_fee_config(abc_manager);
assert_eq!(fee_config.management_fee_bps, 150);
assert_eq!(fee_config.performance_fee_bps, 2000);
```

### Phase 4: Onboard Client

```rust
// Step 4.1: Client information
let client_alice = Address::from_string("GC_ALICE");
let risk_profile = "moderate"; // conservative, moderate, or aggressive

// Step 4.2: Assign manager to client
access_control.assign_manager(abc_manager, client_alice);

// Step 4.3: Set client-specific compliance limits based on risk profile
compliance.set_client_limits(
    client_alice,
    500_000,      // $500K max single transaction (moderate risk)
    2_000_000,    // $2M daily withdrawal limit
    6000          // 60% max concentration (moderate allows more)
);

// Step 4.4: Create portfolio for client
portfolio_manager.create_portfolio(client_alice, abc_manager);

// Step 4.5: Set initial high water mark (starting value)
fee_manager.set_high_water_mark(client_alice, abc_manager, 0);

// Step 4.6: Verify client setup
assert!(access_control.is_authorized(abc_manager, client_alice));
let portfolio = portfolio_manager.get_portfolio(client_alice);
assert_eq!(portfolio.client, client_alice);
```

### Phase 5: Client Deposits Funds

```rust
// Step 5.1: Client deposits $1M USDC
let deposit_amount = 1_000_000_000000; // 1M USDC (6 decimals)

// Step 5.2: Check compliance before deposit
let compliance_check = compliance.check_transaction(
    client_alice,
    usdc,
    deposit_amount,
    TransactionType::Deposit
);

if !compliance_check.passed {
    panic!("Deposit failed compliance: {}", compliance_check.reason);
}

// Step 5.3: Execute deposit
portfolio_manager.deposit(
    client_alice,
    usdc,
    deposit_amount,
    client_alice  // Funds come from client's wallet
);

// Step 5.4: Record transaction for audit trail
compliance.record_transaction(
    client_alice,
    usdc,
    deposit_amount,
    TransactionType::Deposit
);

// Step 5.5: Update high water mark with initial deposit
fee_manager.set_high_water_mark(
    client_alice,
    abc_manager,
    deposit_amount
);

// Step 5.6: Verify deposit
let balance = portfolio_manager.get_asset_balance(client_alice, usdc);
assert_eq!(balance, deposit_amount);
```

### Phase 6: Portfolio Rebalancing

```rust
// Step 6.1: Manager decides on target allocation
// Current: 100% USDC
// Target: 60% USDC, 30% XLM, 10% BTC

let target_allocations = vec![
    AssetAllocation {
        token: usdc,
        target_percentage: 6000  // 60%
    },
    AssetAllocation {
        token: xlm,
        target_percentage: 3000  // 30%
    },
    AssetAllocation {
        token: btc,
        target_percentage: 1000  // 10%
    }
];

// Step 6.2: Execute rebalancing (manager authorized)
portfolio_manager.rebalance(
    client_alice,
    abc_manager,
    target_allocations
);

// Step 6.3: Record rebalance transaction
compliance.record_transaction(
    client_alice,
    usdc,  // Primary token for tracking
    0,     // No net deposit/withdrawal
    TransactionType::Rebalance
);

// Step 6.4: Verify new allocation (in real implementation, 
// this would involve DEX trades)
// After trades execute:
// - 600K USDC
// - 300K XLM equivalent
// - 100K BTC equivalent
```

### Phase 7: Portfolio Growth & Performance Fees

```rust
// Step 7.1: Portfolio grows over time
// After 90 days, portfolio value: $1,200,000 (20% gain)
let days_held = 90;
let current_value = 1_200_000_000000;

// Step 7.2: Calculate management fees
// 1.5% annual = 0.411% for 90 days
let management_fee = fee_manager.calculate_management_fee(
    abc_manager,
    current_value,
    days_held
);
// Expected: ~$4,932 (1,200,000 * 0.015 * 90/365)

// Step 7.3: Calculate performance fees
// 20% of profits above high water mark
let performance_fee = fee_manager.calculate_performance_fee(
    abc_manager,
    client_alice,
    current_value
);
// Expected: $40,000 (200,000 profit * 0.20)

// Step 7.4: Calculate total fees
let total_fees = fee_manager.calculate_total_fees(
    abc_manager,
    client_alice,
    current_value,
    days_held
);
// Expected: ~$44,932 total

// Step 7.5: Accrue fees to manager account
fee_manager.accrue_fees(abc_manager, usdc, total_fees.total_fee);

// Step 7.6: Update last collection timestamp
fee_manager.update_last_collection(client_alice, abc_manager);

// Step 7.7: Manager collects fees
let collected = fee_manager.collect_fees(abc_manager, usdc);
assert_eq!(collected, total_fees.total_fee);

// Step 7.8: Verify high water mark updated to new peak
let new_hwm = fee_manager.get_high_water_mark(client_alice, abc_manager);
assert_eq!(new_hwm, current_value);
```

### Phase 8: Client Withdrawal with Compliance

```rust
// Step 8.1: Client wants to withdraw $100K USDC
let withdrawal_amount = 100_000_000000;

// Step 8.2: Check compliance
let compliance_check = compliance.check_transaction(
    client_alice,
    usdc,
    withdrawal_amount,
    TransactionType::Withdrawal
);

if !compliance_check.passed {
    panic!("Withdrawal blocked: {}", compliance_check.reason);
}

// Step 8.3: Check portfolio concentration after withdrawal
let remaining_portfolio = current_value - withdrawal_amount;
let asset_values = Map::new();
asset_values.set(usdc, 500_000_000000);  // After withdrawal
asset_values.set(xlm, 400_000_000000);   // XLM grew
asset_values.set(btc, 200_000_000000);   // BTC grew

let concentration_check = compliance.check_concentration(
    client_alice,
    asset_values
);

if !concentration_check.passed {
    panic!("Concentration limit exceeded after withdrawal");
}

// Step 8.4: Execute withdrawal
portfolio_manager.withdraw(
    client_alice,
    usdc,
    withdrawal_amount,
    client_alice  // Send to client's wallet
);

// Step 8.5: Record withdrawal
compliance.record_transaction(
    client_alice,
    usdc,
    withdrawal_amount,
    TransactionType::Withdrawal
);

// Step 8.6: Verify withdrawal
let new_balance = portfolio_manager.get_asset_balance(client_alice, usdc);
assert_eq!(new_balance, 500_000_000000);
```

### Phase 9: Compliance Monitoring & Audit

```rust
// Step 9.1: Get full transaction history for client
let history = compliance.get_transaction_history(client_alice);

// Step 9.2: Audit trail shows:
// - Initial deposit: +$1M USDC
// - Rebalancing: Multiple trades
// - Fee collection: -$44,932
// - Withdrawal: -$100K USDC

// Step 9.3: Verify all transactions comply with limits
for transaction in history.iter() {
    let tx = transaction.unwrap();
    println!("Transaction: {:?} {} at {}",
        tx.transaction_type,
        tx.amount,
        tx.timestamp
    );
}

// Step 9.4: Check current compliance status
let limits = compliance.get_client_limits(client_alice);
println!("Client limits: max_tx={}, daily_limit={}, concentration={}%",
    limits.max_single_transaction,
    limits.daily_withdrawal_limit,
    limits.max_asset_concentration / 100
);

// Step 9.5: Verify manager authorization still valid
assert!(access_control.is_authorized(abc_manager, client_alice));
```

### Phase 10: Multi-Client Management

```rust
// Step 10.1: Manager onboards second client
let client_bob = Address::from_string("GD_BOB");

access_control.assign_manager(abc_manager, client_bob);
portfolio_manager.create_portfolio(client_bob, abc_manager);

compliance.set_client_limits(
    client_bob,
    1_000_000,    // Bob has higher limits (aggressive profile)
    5_000_000,
    7000          // 70% concentration allowed
);

// Step 10.2: Get all clients managed by ABC
let clients = access_control.get_clients(abc_manager);
assert_eq!(clients.len(), 2);
assert!(clients.contains(client_alice));
assert!(clients.contains(client_bob));

// Step 10.3: Transfer assets between client portfolios (if needed)
// This might be used for tax-loss harvesting or rebalancing
portfolio_manager.transfer_between_portfolios(
    client_alice,
    client_bob,
    usdc,
    50_000_000000,  // $50K USDC
    abc_manager
);

// Step 10.4: Both portfolios remain compliant
let alice_compliance = compliance.check_concentration(
    client_alice,
    get_portfolio_values(client_alice)
);
assert!(alice_compliance.passed);

let bob_compliance = compliance.check_concentration(
    client_bob,
    get_portfolio_values(client_bob)
);
assert!(bob_compliance.passed);
```

## Key Integration Points

### 1. Authorization Flow
```
Client → Access Control → Portfolio Manager
         ↓
      Verify Role & Assignment
         ↓
      Execute Operation
```

### 2. Compliance Flow
```
Transaction Request → Compliance Check → Execute if Passed
                      ↓
                   Record in History
```

### 3. Fee Flow
```
Portfolio Growth → Calculate Fees → Accrue → Collect
                   ↓
              Update High Water Mark
```

## Error Handling

Each contract provides specific error messages:

```rust
// Access Control errors
- "Not initialized"
- "User is not a manager"
- "No manager assigned"

// Compliance errors
- "Address is blocked"
- "Token not allowed"
- "Exceeds transaction limit"
- "Exceeds daily limit"
- "Exceeds concentration limit"

// Fee Manager errors
- "Management fee too high (max 5%)"
- "Performance fee too high (max 30%)"
- "No fees to collect"

// Portfolio Manager errors
- "Portfolio not found"
- "Asset not found"
- "Insufficient balance"
- "Target allocations must sum to 100%"
```

## Performance Considerations

1. **Gas Optimization**: Batch operations when possible
2. **Storage Efficiency**: Use persistent storage for long-term data
3. **Query Optimization**: Cache frequently accessed data
4. **Fee Calculation**: Perform calculations off-chain when possible, verify on-chain

## Security Checklist

- [ ] All sensitive functions require proper authorization
- [ ] Compliance checks before every transaction
- [ ] Fee limits enforced (max 5% management, 30% performance)
- [ ] Transaction history maintained for audits
- [ ] High water marks prevent duplicate performance fees
- [ ] Concentration limits prevent over-exposure
- [ ] Daily limits prevent rapid asset extraction
- [ ] Token whitelist prevents unauthorized assets

## Monitoring & Maintenance

Regular tasks for operators:

1. **Daily**: Monitor transaction volumes and compliance violations
2. **Weekly**: Review fee accruals and collections
3. **Monthly**: Audit portfolio performance and rebalancing
4. **Quarterly**: Update compliance rules and token whitelist
5. **Annually**: Review and adjust fee structures

## Conclusion

This integration example demonstrates a complete asset management workflow on Stellar, showing how the four contracts work together to provide:

- ✅ Secure access control
- ✅ Automated fee calculation
- ✅ Regulatory compliance
- ✅ Professional portfolio management

The protocol is designed to be flexible, secure, and compliant with professional asset management standards.
