.PHONY: build test clean deploy-all install

# Build all contracts
build:
	@echo "Building all asset management contracts..."
	cargo build --release --target wasm32-unknown-unknown
	@echo "Build complete!"

# Run all tests
test:
	@echo "Running tests for all contracts..."
	cargo test
	@echo "All tests passed!"

# Test individual contracts
test-portfolio:
	cd contracts/portfolio-manager && cargo test

test-access:
	cd contracts/access-control && cargo test

test-fees:
	cd contracts/fee-manager && cargo test

test-compliance:
	cd contracts/compliance && cargo test

# Clean build artifacts
clean:
	cargo clean
	@echo "Cleaned build artifacts"

# Format code
fmt:
	cargo fmt --all

# Run clippy for linting
lint:
	cargo clippy --all-targets -- -D warnings

# Check all contracts
check:
	cargo check --all-targets

# Build and test
all: build test

# Install dependencies
install:
	rustup target add wasm32-unknown-unknown
	cargo install soroban-cli

# Deploy contracts (requires Soroban CLI configuration)
deploy-all: build
	@echo "Deploying all contracts..."
	@echo "Make sure to configure your Soroban network settings first"
	@echo "Use: soroban config network add --global testnet ..."

# Generate documentation
docs:
	cargo doc --no-deps --open

# Run tests with coverage (requires cargo-tarpaulin)
coverage:
	cargo tarpaulin --all-features --workspace --timeout 120 --out Html

# Watch for changes and rebuild
watch:
	cargo watch -x 'build --release --target wasm32-unknown-unknown'

# Help
help:
	@echo "Asset Management Protocol - Available commands:"
	@echo ""
	@echo "  make build          - Build all contracts"
	@echo "  make test           - Run all tests"
	@echo "  make test-portfolio - Test portfolio manager"
	@echo "  make test-access    - Test access control"
	@echo "  make test-fees      - Test fee manager"
	@echo "  make test-compliance- Test compliance"
	@echo "  make clean          - Clean build artifacts"
	@echo "  make fmt            - Format code"
	@echo "  make lint           - Run clippy linter"
	@echo "  make check          - Check all contracts"
	@echo "  make all            - Build and test everything"
	@echo "  make install        - Install required tools"
	@echo "  make docs           - Generate and open documentation"
	@echo "  make help           - Show this help message"
