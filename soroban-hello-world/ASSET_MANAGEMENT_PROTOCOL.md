# Professional Asset Management Protocol on Stellar

A comprehensive smart contract protocol for professional asset managers to manage client portfolios on the Stellar blockchain using Soroban smart contracts.

## Overview

This protocol provides a complete infrastructure for professional asset management services, including:

- **Portfolio Management**: Create, manage, and rebalance client portfolios
- **Access Control**: Role-based permissions for managers, clients, auditors, and administrators
- **Fee Management**: Automated calculation and collection of management and performance fees
- **Compliance**: Built-in regulatory compliance checks and transaction limits

## Architecture

The protocol consists of four interconnected smart contracts:

### 1. Portfolio Manager (`portfolio-manager`)

The core contract that handles all portfolio operations:

- **Create Portfolio**: Initialize new client portfolios
- **Deposit/Withdraw**: Handle client funds with proper authorization
- **Rebalance**: Execute portfolio rebalancing according to target allocations
- **Asset Transfers**: Move assets between portfolios under manager control
- **Portfolio Queries**: Get portfolio details and asset balances

### 2. Access Control (`access-control`)

Manages permissions and relationships:

- **Role Management**: Grant/revoke Admin, Manager, Auditor, and Client roles
- **Manager Assignment**: Associate clients with their asset managers
- **Authorization**: Verify manager permissions for client operations
- **Client Lists**: Track which clients are managed by each manager

### 3. Fee Manager (`fee-manager`)

Handles all fee-related operations:

- **Fee Configuration**: Set management and performance fee rates per manager
- **Fee Calculation**: 
  - Management fees based on AUM (Assets Under Management) and time
  - Performance fees based on profits above high water mark
- **Fee Accrual**: Track fees owed to managers
- **Fee Collection**: Allow managers to collect earned fees
- **High Water Mark**: Track portfolio peak values for performance fees

### 4. Compliance (`compliance`)

Ensures regulatory compliance:

- **Token Whitelist**: Restrict trading to approved assets
- **Address Blocking**: Block sanctioned or restricted addresses
- **Transaction Limits**: Enforce maximum transaction amounts
- **Daily Limits**: Cap daily withdrawal amounts
- **Concentration Limits**: Prevent over-concentration in single assets
- **Transaction History**: Maintain audit trails
- **Compliance Checks**: Pre-validate transactions before execution

## Key Features

### 🔐 Security
- Multi-signature authorization requirements
- Role-based access control
- Address blocking for sanctioned entities
- Transaction history for audit trails

### 💰 Fee Management
- Flexible fee structures per manager
- Management fees (up to 5% annually)
- Performance fees (up to 30% on profits)
- High water mark protection for clients
- Automated fee calculation and accrual

### ✅ Compliance
- Token whitelisting
- Transaction limits
- Daily withdrawal caps
- Asset concentration limits
- Real-time compliance checking

### 📊 Portfolio Management
- Multi-asset portfolios
- Automated rebalancing
- Inter-portfolio transfers
- Real-time portfolio valuation

## Getting Started

### Prerequisites

- Rust toolchain
- Soroban CLI
- Stellar account with test tokens

### Building the Contracts

```bash
# Build all contracts
cd soroban-hello-world
cargo build --release --target wasm32-unknown-unknown

# Or build individually
cd contracts/portfolio-manager
cargo build --release --target wasm32-unknown-unknown
```

### Running Tests

```bash
# Test all contracts
cargo test

# Test individual contracts
cd contracts/portfolio-manager
cargo test
```

### Deploying

```bash
# Deploy each contract
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/portfolio_manager.wasm \
  --source <YOUR_SECRET_KEY> \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"
```

## Usage Workflow

### 1. Initial Setup

```rust
// Initialize all contracts
access_control.initialize(admin_address);
fee_manager.initialize(admin_address);
compliance.initialize(admin_address, min_portfolio, max_portfolio);
portfolio_manager.initialize(
    manager_address,
    access_control_id,
    fee_manager_id,
    compliance_id
);
```

### 2. Configure Compliance

```rust
// Add allowed tokens
compliance.add_allowed_token(usdc_token);
compliance.add_allowed_token(xlm_token);

// Set client limits
compliance.set_client_limits(
    client_address,
    max_single_tx,      // e.g., 100,000 units
    daily_limit,        // e.g., 500,000 units
    concentration_bps   // e.g., 5000 (50%)
);
```

### 3. Register Managers and Clients

```rust
// Grant manager role
access_control.grant_role(manager_address, Role::Manager);

// Assign manager to client
access_control.assign_manager(manager_address, client_address);
```

### 4. Configure Fees

```rust
// Set fee structure for manager
fee_manager.set_fee_config(
    manager_address,
    100,    // 1% annual management fee
    2000    // 20% performance fee
);
```

### 5. Create and Fund Portfolio

```rust
// Create portfolio for client
portfolio_manager.create_portfolio(client_address, manager_address);

// Client deposits assets
portfolio_manager.deposit(
    client_address,
    token_address,
    amount,
    from_address
);
```

### 6. Portfolio Management

```rust
// Rebalance portfolio
let target_allocations = vec![
    AssetAllocation { token: usdc, target_percentage: 6000 },  // 60%
    AssetAllocation { token: xlm, target_percentage: 4000 }    // 40%
];

portfolio_manager.rebalance(
    client_address,
    manager_address,
    target_allocations
);
```

### 7. Fee Collection

```rust
// Calculate fees
let fees = fee_manager.calculate_total_fees(
    manager_address,
    client_address,
    current_portfolio_value,
    days_since_last_collection
);

// Accrue fees
fee_manager.accrue_fees(manager_address, token_address, fees.total_fee);

// Manager collects fees
fee_manager.collect_fees(manager_address, token_address);
```

## Fee Structure

### Management Fees
- Calculated annually as a percentage of AUM
- Prorated based on days held
- Maximum 5% per year (500 basis points)
- Formula: `AUM × fee_bps / 10000 × days / 365`

### Performance Fees
- Calculated on profits above high water mark
- Only charged when portfolio value exceeds previous peak
- Maximum 30% (3000 basis points)
- Formula: `(current_value - high_water_mark) × fee_bps / 10000`

## Compliance Framework

### Transaction Validation
Every transaction is checked for:
1. ✅ Address not blocked
2. ✅ Token is whitelisted
3. ✅ Amount within single transaction limit
4. ✅ Daily withdrawal limit not exceeded
5. ✅ Asset concentration within limits

### Audit Trail
- All transactions are recorded with:
  - Client address
  - Token address
  - Amount
  - Transaction type (Deposit/Withdrawal/Rebalance)
  - Timestamp

## Security Considerations

### Authorization
- All sensitive operations require proper signatures
- Managers can only act on assigned clients
- Admins control system-wide settings
- Clients control their own withdrawals

### Best Practices
1. Always check compliance before executing transactions
2. Regularly update high water marks
3. Monitor transaction history for suspicious activity
4. Keep token whitelist updated
5. Set appropriate limits for each client's risk profile

## API Reference

### Portfolio Manager

```rust
// Initialize contract
fn initialize(env, manager, access_control, fee_manager, compliance)

// Portfolio operations
fn create_portfolio(env, client, manager)
fn deposit(env, client, token, amount, from)
fn withdraw(env, client, token, amount, to)
fn rebalance(env, client, manager, target_allocations)

// Queries
fn get_portfolio(env, client) -> Portfolio
fn get_asset_balance(env, client, token) -> i128
```

### Access Control

```rust
// Initialization
fn initialize(env, admin)

// Role management
fn grant_role(env, user, role)
fn revoke_role(env, user, role)
fn has_role(env, user, role) -> bool

// Manager-client relationships
fn assign_manager(env, manager, client)
fn get_manager(env, client) -> Address
fn is_authorized(env, manager, client) -> bool
```

### Fee Manager

```rust
// Configuration
fn initialize(env, admin)
fn set_fee_config(env, manager, mgmt_fee_bps, perf_fee_bps)

// Fee calculation
fn calculate_management_fee(env, manager, aum, days) -> i128
fn calculate_performance_fee(env, manager, client, current_value) -> i128
fn calculate_total_fees(env, manager, client, value, days) -> FeeCalculation

// Fee operations
fn accrue_fees(env, manager, token, amount)
fn collect_fees(env, manager, token) -> i128
fn get_accrued_fees(env, manager, token) -> i128
```

### Compliance

```rust
// Configuration
fn initialize(env, admin, min_value, max_value)
fn add_allowed_token(env, token)
fn block_address(env, address)
fn set_client_limits(env, client, max_tx, daily_limit, concentration)

// Compliance checks
fn check_transaction(env, client, token, amount, tx_type) -> ComplianceCheck
fn check_concentration(env, client, asset_values) -> ComplianceCheck
fn is_token_allowed(env, token) -> bool
fn is_address_blocked(env, address) -> bool

// History
fn record_transaction(env, client, token, amount, tx_type)
fn get_transaction_history(env, client) -> Vec<Transaction>
```

## Testing

Each contract includes comprehensive test suites covering:

- Initialization
- Permission management
- Fee calculations
- Compliance validation
- Portfolio operations
- Edge cases and error conditions

Run tests with:
```bash
cargo test -- --nocapture
```

## Future Enhancements

- [ ] Multi-signature wallet integration
- [ ] Automated rebalancing triggers
- [ ] Performance analytics dashboard
- [ ] Tax reporting integration
- [ ] Cross-chain asset support
- [ ] Liquid staking integration
- [ ] Options and derivatives support
- [ ] Risk assessment scoring
- [ ] Automated KYC/AML integration

## License

This project is provided as-is for educational and development purposes.

## Contributing

Contributions are welcome! Please ensure all tests pass and add new tests for any new features.

## Disclaimer

This is a reference implementation. Always conduct thorough security audits before deploying to production. This code has not been audited and should not be used with real funds without proper review.

## Contact

For questions, suggestions, or collaboration opportunities, please open an issue in the repository.
