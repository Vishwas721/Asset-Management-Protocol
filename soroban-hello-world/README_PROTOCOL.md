# Professional Asset Management Protocol on Stellar

## 🎯 Overview

This repository contains a comprehensive **Professional Asset Management Protocol** built on Stellar using Soroban smart contracts. The protocol enables professional asset managers to manage client portfolios with built-in compliance, fee management, and access control.

### 📚 Documentation

- **[Asset Management Protocol Guide](ASSET_MANAGEMENT_PROTOCOL.md)** - Complete protocol documentation with API reference
- **[Integration Example](INTEGRATION_EXAMPLE.md)** - Step-by-step integration guide with real-world scenarios

### 🏗️ Protocol Components

This protocol consists of four interconnected smart contracts:

1. **Portfolio Manager** (`contracts/portfolio-manager`) - Core portfolio operations including deposits, withdrawals, rebalancing, and asset transfers
2. **Access Control** (`contracts/access-control`) - Role-based permissions (Admin, Manager, Auditor, Client) and manager-client relationships
3. **Fee Manager** (`contracts/fee-manager`) - Automated management and performance fee calculation with high water mark protection
4. **Compliance** (`contracts/compliance`) - Regulatory compliance checks, transaction limits, and audit trails

### ✨ Key Features

- 🔐 **Role-based Access Control** - Secure permission management for multiple stakeholders
- 💰 **Professional Fee Structure** - Management fees (up to 5% annually) and performance fees (up to 30%)
- ✅ **Built-in Compliance** - Token whitelisting, transaction limits, concentration limits, and address blocking
- 📊 **Portfolio Management** - Multi-asset portfolios with automated rebalancing
- 🔍 **Audit Trails** - Complete transaction history for regulatory compliance
- ⚡ **High Water Mark** - Client-friendly performance fee calculation

## Project Structure

```text
.
├── contracts
│   ├── portfolio-manager/     # Core portfolio management contract
│   │   ├── src/
│   │   │   ├── lib.rs        # Main contract logic
│   │   │   └── test.rs       # Contract tests
│   │   └── Cargo.toml
│   ├── access-control/        # Permission management contract
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   └── test.rs
│   │   └── Cargo.toml
│   ├── fee-manager/           # Fee calculation contract
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   └── test.rs
│   │   └── Cargo.toml
│   ├── compliance/            # Compliance & regulatory contract
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   └── test.rs
│   │   └── Cargo.toml
│   └── hello-world/           # Example contract (reference)
├── Cargo.toml                 # Workspace configuration
├── Makefile                   # Build and test commands
├── ASSET_MANAGEMENT_PROTOCOL.md
├── INTEGRATION_EXAMPLE.md
└── README.md
```

## 🚀 Quick Start

### Prerequisites

- Rust toolchain
- Soroban CLI
- Stellar account (testnet or mainnet)

### Installation

```bash
# Install Rust target for WebAssembly
rustup target add wasm32-unknown-unknown

# Install Soroban CLI
cargo install soroban-cli

# Clone the repository
git clone <repository-url>
cd soroban-hello-world
```

### Build All Contracts

```bash
# Using Make
make build

# Or using Cargo directly
cargo build --release --target wasm32-unknown-unknown
```

### Run Tests

```bash
# Test all contracts
make test

# Test individual contracts
make test-portfolio
make test-access
make test-fees
make test-compliance
```

## 📖 Usage Example

```rust
// 1. Initialize contracts
access_control.initialize(admin);
fee_manager.initialize(admin);
compliance.initialize(admin, min_value, max_value);
portfolio_manager.initialize(manager, access_control_id, fee_manager_id, compliance_id);

// 2. Setup manager and client
access_control.grant_role(manager, Role::Manager);
access_control.assign_manager(manager, client);
fee_manager.set_fee_config(manager, 150, 2000); // 1.5% mgmt, 20% perf

// 3. Create and fund portfolio
portfolio_manager.create_portfolio(client, manager);
portfolio_manager.deposit(client, token, amount, from);

// 4. Manage portfolio
portfolio_manager.rebalance(client, manager, target_allocations);

// 5. Calculate and collect fees
let fees = fee_manager.calculate_total_fees(manager, client, value, days);
fee_manager.collect_fees(manager, token);
```

For a complete integration example, see [INTEGRATION_EXAMPLE.md](INTEGRATION_EXAMPLE.md).

## 🛠️ Development Commands

| Command | Description |
|---------|-------------|
| `make build` | Build all contracts |
| `make test` | Run all tests |
| `make fmt` | Format code |
| `make lint` | Run clippy linter |
| `make clean` | Clean build artifacts |
| `make docs` | Generate documentation |
| `make help` | Show all available commands |

## 🔒 Security

This protocol implements multiple security layers:

- **Authorization Checks**: All sensitive operations require proper signatures
- **Role Validation**: Manager permissions verified before client operations
- **Compliance Gates**: Transactions validated before execution
- **Fee Caps**: Maximum limits on management (5%) and performance (30%) fees
- **Audit Trails**: Complete transaction history maintained

## 🧪 Testing

Each contract includes comprehensive test coverage:

```bash
# Run all tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_create_portfolio

# Generate test coverage report (requires cargo-tarpaulin)
make coverage
```

## 📝 License

This project is provided as-is for educational and development purposes.

## ⚠️ Disclaimer

This is a reference implementation that has not been audited. Do not use with real funds without proper security audits and testing.

## 🤝 Contributing

Contributions are welcome! Please ensure:
- All tests pass
- Code is properly formatted (`make fmt`)
- New features include tests
- Documentation is updated

## 📞 Support

For questions or issues, please open an issue in the repository.
