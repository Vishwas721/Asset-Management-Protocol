#!/bin/bash

# Asset Management Protocol Deployment Script
# This script deploys all four contracts to Stellar testnet

set -e  # Exit on error

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
NETWORK="testnet"
RPC_URL="https://soroban-testnet.stellar.org"
NETWORK_PASSPHRASE="Test SDF Network ; September 2015"

echo -e "${GREEN}=== Asset Management Protocol Deployment ===${NC}\n"

# Check prerequisites
if ! command -v soroban &> /dev/null; then
    echo -e "${RED}Error: Soroban CLI not found. Install with: cargo install soroban-cli${NC}"
    exit 1
fi

# Check if wallet is configured
if [ -z "$SOROBAN_SECRET_KEY" ]; then
    echo -e "${YELLOW}Warning: SOROBAN_SECRET_KEY not set${NC}"
    echo "Please set your secret key: export SOROBAN_SECRET_KEY=S..."
    exit 1
fi

# Build contracts
echo -e "${YELLOW}Step 1: Building contracts...${NC}"
cargo build --release --target wasm32-unknown-unknown
echo -e "${GREEN}✓ Build complete${NC}\n"

# Contract paths
PORTFOLIO_WASM="target/wasm32-unknown-unknown/release/portfolio_manager.wasm"
ACCESS_WASM="target/wasm32-unknown-unknown/release/access_control.wasm"
FEE_WASM="target/wasm32-unknown-unknown/release/fee_manager.wasm"
COMPLIANCE_WASM="target/wasm32-unknown-unknown/release/compliance.wasm"

# Deploy Access Control
echo -e "${YELLOW}Step 2: Deploying Access Control contract...${NC}"
ACCESS_ID=$(soroban contract deploy \
    --wasm "$ACCESS_WASM" \
    --source "$SOROBAN_SECRET_KEY" \
    --rpc-url "$RPC_URL" \
    --network-passphrase "$NETWORK_PASSPHRASE")
echo -e "${GREEN}✓ Access Control deployed: $ACCESS_ID${NC}\n"

# Deploy Fee Manager
echo -e "${YELLOW}Step 3: Deploying Fee Manager contract...${NC}"
FEE_ID=$(soroban contract deploy \
    --wasm "$FEE_WASM" \
    --source "$SOROBAN_SECRET_KEY" \
    --rpc-url "$RPC_URL" \
    --network-passphrase "$NETWORK_PASSPHRASE")
echo -e "${GREEN}✓ Fee Manager deployed: $FEE_ID${NC}\n"

# Deploy Compliance
echo -e "${YELLOW}Step 4: Deploying Compliance contract...${NC}"
COMPLIANCE_ID=$(soroban contract deploy \
    --wasm "$COMPLIANCE_WASM" \
    --source "$SOROBAN_SECRET_KEY" \
    --rpc-url "$RPC_URL" \
    --network-passphrase "$NETWORK_PASSPHRASE")
echo -e "${GREEN}✓ Compliance deployed: $COMPLIANCE_ID${NC}\n"

# Deploy Portfolio Manager
echo -e "${YELLOW}Step 5: Deploying Portfolio Manager contract...${NC}"
PORTFOLIO_ID=$(soroban contract deploy \
    --wasm "$PORTFOLIO_WASM" \
    --source "$SOROBAN_SECRET_KEY" \
    --rpc-url "$RPC_URL" \
    --network-passphrase "$NETWORK_PASSPHRASE")
echo -e "${GREEN}✓ Portfolio Manager deployed: $PORTFOLIO_ID${NC}\n"

# Save deployment info
DEPLOYMENT_FILE="deployment-info.json"
cat > "$DEPLOYMENT_FILE" << EOF
{
  "network": "$NETWORK",
  "deployment_date": "$(date -u +"%Y-%m-%dT%H:%M:%SZ")",
  "contracts": {
    "access_control": "$ACCESS_ID",
    "fee_manager": "$FEE_ID",
    "compliance": "$COMPLIANCE_ID",
    "portfolio_manager": "$PORTFOLIO_ID"
  },
  "rpc_url": "$RPC_URL",
  "network_passphrase": "$NETWORK_PASSPHRASE"
}
EOF

echo -e "${GREEN}=== Deployment Complete ===${NC}\n"
echo -e "Contract IDs saved to: ${YELLOW}$DEPLOYMENT_FILE${NC}\n"
echo "Contract Addresses:"
echo "  Access Control:    $ACCESS_ID"
echo "  Fee Manager:       $FEE_ID"
echo "  Compliance:        $COMPLIANCE_ID"
echo "  Portfolio Manager: $PORTFOLIO_ID"
echo ""
echo -e "${YELLOW}Next Steps:${NC}"
echo "1. Initialize Access Control:"
echo "   soroban contract invoke --id $ACCESS_ID -- initialize --admin <ADMIN_ADDRESS>"
echo ""
echo "2. Initialize Fee Manager:"
echo "   soroban contract invoke --id $FEE_ID -- initialize --admin <ADMIN_ADDRESS>"
echo ""
echo "3. Initialize Compliance:"
echo "   soroban contract invoke --id $COMPLIANCE_ID -- initialize --admin <ADMIN_ADDRESS> --min-portfolio-value 10000 --max-portfolio-value 1000000000"
echo ""
echo "4. Initialize Portfolio Manager:"
echo "   soroban contract invoke --id $PORTFOLIO_ID -- initialize --manager <MANAGER_ADDRESS> --access-control $ACCESS_ID --fee-manager $FEE_ID --compliance $COMPLIANCE_ID"
echo ""
echo -e "${GREEN}Deployment information saved to $DEPLOYMENT_FILE${NC}"
