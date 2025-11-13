# Asset Management Protocol - Quick Reference

## Contract Addresses (After Deployment)

Save your deployed contract addresses:

```bash
ACCESS_CONTROL_ID="<your-access-control-id>"
FEE_MANAGER_ID="<your-fee-manager-id>"
COMPLIANCE_ID="<your-compliance-id>"
PORTFOLIO_MANAGER_ID="<your-portfolio-manager-id>"
```

## Common Operations

### Initial Setup

```bash
# 1. Initialize Access Control
soroban contract invoke \
  --id $ACCESS_CONTROL_ID \
  -- initialize \
  --admin <ADMIN_ADDRESS>

# 2. Initialize Fee Manager
soroban contract invoke \
  --id $FEE_MANAGER_ID \
  -- initialize \
  --admin <ADMIN_ADDRESS>

# 3. Initialize Compliance
soroban contract invoke \
  --id $COMPLIANCE_ID \
  -- initialize \
  --admin <ADMIN_ADDRESS> \
  --min-portfolio-value 10000 \
  --max-portfolio-value 1000000000

# 4. Initialize Portfolio Manager
soroban contract invoke \
  --id $PORTFOLIO_MANAGER_ID \
  -- initialize \
  --manager <MANAGER_ADDRESS> \
  --access-control $ACCESS_CONTROL_ID \
  --fee-manager $FEE_MANAGER_ID \
  --compliance $COMPLIANCE_ID
```

### Manager Setup

```bash
# Grant manager role
soroban contract invoke \
  --id $ACCESS_CONTROL_ID \
  -- grant_role \
  --user <MANAGER_ADDRESS> \
  --role Manager

# Configure manager fees (150 bps = 1.5% management, 2000 bps = 20% performance)
soroban contract invoke \
  --id $FEE_MANAGER_ID \
  -- set_fee_config \
  --manager <MANAGER_ADDRESS> \
  --management-fee-bps 150 \
  --performance-fee-bps 2000
```

### Compliance Configuration

```bash
# Add allowed token
soroban contract invoke \
  --id $COMPLIANCE_ID \
  -- add_allowed_token \
  --token <TOKEN_ADDRESS>

# Set client limits
soroban contract invoke \
  --id $COMPLIANCE_ID \
  -- set_client_limits \
  --client <CLIENT_ADDRESS> \
  --max-single-transaction 100000 \
  --daily-withdrawal-limit 500000 \
  --max-asset-concentration 5000

# Block an address
soroban contract invoke \
  --id $COMPLIANCE_ID \
  -- block_address \
  --address <BLOCKED_ADDRESS>
```

### Client Onboarding

```bash
# Assign manager to client
soroban contract invoke \
  --id $ACCESS_CONTROL_ID \
  -- assign_manager \
  --manager <MANAGER_ADDRESS> \
  --client <CLIENT_ADDRESS>

# Create portfolio
soroban contract invoke \
  --id $PORTFOLIO_MANAGER_ID \
  -- create_portfolio \
  --client <CLIENT_ADDRESS> \
  --manager <MANAGER_ADDRESS>

# Set initial high water mark
soroban contract invoke \
  --id $FEE_MANAGER_ID \
  -- set_high_water_mark \
  --client <CLIENT_ADDRESS> \
  --manager <MANAGER_ADDRESS> \
  --value 0
```

### Portfolio Operations

```bash
# Deposit funds
soroban contract invoke \
  --id $PORTFOLIO_MANAGER_ID \
  -- deposit \
  --client <CLIENT_ADDRESS> \
  --token <TOKEN_ADDRESS> \
  --amount 1000000 \
  --from <FROM_ADDRESS>

# Withdraw funds
soroban contract invoke \
  --id $PORTFOLIO_MANAGER_ID \
  -- withdraw \
  --client <CLIENT_ADDRESS> \
  --token <TOKEN_ADDRESS> \
  --amount 500000 \
  --to <TO_ADDRESS>

# Rebalance portfolio
soroban contract invoke \
  --id $PORTFOLIO_MANAGER_ID \
  -- rebalance \
  --client <CLIENT_ADDRESS> \
  --manager <MANAGER_ADDRESS> \
  --target-allocations '[{"token":"<TOKEN1>","target_percentage":6000},{"token":"<TOKEN2>","target_percentage":4000}]'
```

### Fee Operations

```bash
# Calculate management fee
soroban contract invoke \
  --id $FEE_MANAGER_ID \
  -- calculate_management_fee \
  --manager <MANAGER_ADDRESS> \
  --aum 1000000 \
  --days 90

# Calculate performance fee
soroban contract invoke \
  --id $FEE_MANAGER_ID \
  -- calculate_performance_fee \
  --manager <MANAGER_ADDRESS> \
  --client <CLIENT_ADDRESS> \
  --current-value 1200000

# Calculate total fees
soroban contract invoke \
  --id $FEE_MANAGER_ID \
  -- calculate_total_fees \
  --manager <MANAGER_ADDRESS> \
  --client <CLIENT_ADDRESS> \
  --current-value 1200000 \
  --days-since-last-collection 90

# Accrue fees
soroban contract invoke \
  --id $FEE_MANAGER_ID \
  -- accrue_fees \
  --manager <MANAGER_ADDRESS> \
  --token <TOKEN_ADDRESS> \
  --amount 45000

# Collect fees
soroban contract invoke \
  --id $FEE_MANAGER_ID \
  -- collect_fees \
  --manager <MANAGER_ADDRESS> \
  --token <TOKEN_ADDRESS>
```

### Queries

```bash
# Get portfolio
soroban contract invoke \
  --id $PORTFOLIO_MANAGER_ID \
  -- get_portfolio \
  --client <CLIENT_ADDRESS>

# Get asset balance
soroban contract invoke \
  --id $PORTFOLIO_MANAGER_ID \
  -- get_asset_balance \
  --client <CLIENT_ADDRESS> \
  --token <TOKEN_ADDRESS>

# Check if user has role
soroban contract invoke \
  --id $ACCESS_CONTROL_ID \
  -- has_role \
  --user <USER_ADDRESS> \
  --role Manager

# Get manager for client
soroban contract invoke \
  --id $ACCESS_CONTROL_ID \
  -- get_manager \
  --client <CLIENT_ADDRESS>

# Get clients for manager
soroban contract invoke \
  --id $ACCESS_CONTROL_ID \
  -- get_clients \
  --manager <MANAGER_ADDRESS>

# Check compliance
soroban contract invoke \
  --id $COMPLIANCE_ID \
  -- check_transaction \
  --client <CLIENT_ADDRESS> \
  --token <TOKEN_ADDRESS> \
  --amount 100000 \
  --transaction-type Deposit

# Get transaction history
soroban contract invoke \
  --id $COMPLIANCE_ID \
  -- get_transaction_history \
  --client <CLIENT_ADDRESS>

# Get accrued fees
soroban contract invoke \
  --id $FEE_MANAGER_ID \
  -- get_accrued_fees \
  --manager <MANAGER_ADDRESS> \
  --token <TOKEN_ADDRESS>

# Is token allowed
soroban contract invoke \
  --id $COMPLIANCE_ID \
  -- is_token_allowed \
  --token <TOKEN_ADDRESS>

# Is address blocked
soroban contract invoke \
  --id $COMPLIANCE_ID \
  -- is_address_blocked \
  --address <ADDRESS>
```

## Fee Calculations

### Management Fee Formula
```
Annual Fee = AUM × (fee_bps / 10000)
Prorated Fee = Annual Fee × (days / 365)

Example: 
  AUM = $1,000,000
  Fee = 1.5% (150 bps)
  Days = 90
  
  Annual = 1,000,000 × 0.015 = $15,000
  90-day = 15,000 × (90/365) = $3,699
```

### Performance Fee Formula
```
Profit = Current Value - High Water Mark
Performance Fee = Profit × (fee_bps / 10000)

Example:
  Current = $1,200,000
  HWM = $1,000,000
  Fee = 20% (2000 bps)
  
  Profit = 1,200,000 - 1,000,000 = $200,000
  Fee = 200,000 × 0.20 = $40,000
```

## Roles

- **Admin**: Can grant/revoke roles, configure system settings
- **Manager**: Can manage assigned client portfolios, rebalance, collect fees
- **Auditor**: Can view transaction history and compliance records
- **Client**: Can deposit/withdraw from own portfolio

## Limits

- **Management Fee**: Maximum 5% annually (500 basis points)
- **Performance Fee**: Maximum 30% (3000 basis points)
- **Asset Concentration**: Configurable per client (default 50%)
- **Transaction Limits**: Configurable per client
- **Daily Withdrawal Limits**: Configurable per client

## Error Messages

### Access Control
- "Not initialized"
- "User is not a manager"
- "No manager assigned"

### Portfolio Manager
- "Portfolio not found"
- "Asset not found"
- "Insufficient balance"
- "Target allocations must sum to 100%"

### Fee Manager
- "Management fee too high (max 5%)"
- "Performance fee too high (max 30%)"
- "No fees to collect"

### Compliance
- "Address is blocked"
- "Token not allowed"
- "Exceeds transaction limit"
- "Exceeds daily limit"
- "Exceeds concentration limit"

## Environment Variables

```bash
# For deployment
export SOROBAN_SECRET_KEY="S..."
export SOROBAN_RPC_URL="https://soroban-testnet.stellar.org"
export SOROBAN_NETWORK_PASSPHRASE="Test SDF Network ; September 2015"

# For contract interaction
export ACCESS_CONTROL_ID="C..."
export FEE_MANAGER_ID="C..."
export COMPLIANCE_ID="C..."
export PORTFOLIO_MANAGER_ID="C..."
```

## Testing Commands

```bash
# Test all contracts
make test

# Test individual contracts
cargo test --package portfolio-manager
cargo test --package access-control
cargo test --package fee-manager
cargo test --package compliance

# Build for deployment
make build
# or
cargo build --release --target wasm32-unknown-unknown
```

## Network Configuration

### Testnet
```bash
soroban config network add testnet \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"
```

### Mainnet (when ready)
```bash
soroban config network add mainnet \
  --rpc-url https://soroban.stellar.org \
  --network-passphrase "Public Global Stellar Network ; September 2015"
```

## Support & Documentation

- **Full Documentation**: See [ASSET_MANAGEMENT_PROTOCOL.md](ASSET_MANAGEMENT_PROTOCOL.md)
- **Integration Guide**: See [INTEGRATION_EXAMPLE.md](INTEGRATION_EXAMPLE.md)
- **Stellar Docs**: https://developers.stellar.org/docs
- **Soroban Docs**: https://soroban.stellar.org/docs
