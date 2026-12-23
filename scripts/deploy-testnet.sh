#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=testnet-config.sh
source "$SCRIPT_DIR/testnet-config.sh"
select_stellar_network
require_stellar_cli

# This script deploys to local or testnet only. Mainnet deployments need a
# separate, reviewed process.
if [[ "$STELLAR_NETWORK" == "mainnet" ]]; then
  echo "Error: deploy-testnet.sh does not deploy to mainnet. Use local or testnet." >&2
  exit 1
fi

echo "Deploying contracts to Stellar $STELLAR_NETWORK..."
echo "Network: $STELLAR_NETWORK ($STELLAR_RPC_URL)"
echo "Identity: $STELLAR_IDENTITY"
echo "RPC URL: $STELLAR_RPC_URL"

# Check if identity exists, if not generate and fund it
if ! stellar keys show "$STELLAR_IDENTITY" &> /dev/null; then
  echo "Identity '$STELLAR_IDENTITY' not found. Generating new identity..."
  stellar keys generate "$STELLAR_IDENTITY" --network "$STELLAR_CLI_NETWORK"

  if [[ -z "$STELLAR_FRIENDBOT_URL" ]]; then
    echo "Error: no friendbot for $STELLAR_NETWORK; fund '$STELLAR_IDENTITY' before deploying." >&2
    exit 1
  fi
  echo "Funding account from friendbot..."
  ACCOUNT_ADDRESS=$(stellar keys address "$STELLAR_IDENTITY")
  curl -s "$STELLAR_FRIENDBOT_URL?addr=$ACCOUNT_ADDRESS" > /dev/null
  echo "Account funded: $ACCOUNT_ADDRESS"
fi

# Verify WASM files exist
WASM_DIR="target/wasm32-unknown-unknown/release"
TOKEN_WASM="$WASM_DIR/navin_token.wasm"
SHIPMENT_WASM="$WASM_DIR/shipment.wasm"
NFT_WASM="$WASM_DIR/navin_nft.wasm"

if [[ ! -f "$TOKEN_WASM" ]]; then
  echo "Error: Token WASM not found. Run make build first."
  exit 1
fi

if [[ ! -f "$SHIPMENT_WASM" ]]; then
  echo "Error: Shipment WASM not found. Run make build first."
  exit 1
fi

if [[ ! -f "$NFT_WASM" ]]; then
  echo "Error: NFT WASM not found. Run make build first."
  exit 1
fi

# Deploy token contract
echo "Deploying token contract..."
TOKEN_CONTRACT_ID=$(stellar contract deploy \
  --wasm "$TOKEN_WASM" \
  --source-account "$STELLAR_IDENTITY" \
  --rpc-url "$STELLAR_RPC_URL" \
  --network-passphrase "$STELLAR_NETWORK_PASSPHRASE")

echo "Token contract deployed: $TOKEN_CONTRACT_ID"

# Deploy shipment contract
echo "Deploying shipment contract..."
SHIPMENT_CONTRACT_ID=$(stellar contract deploy \
  --wasm "$SHIPMENT_WASM" \
  --source-account "$STELLAR_IDENTITY" \
  --rpc-url "$STELLAR_RPC_URL" \
  --network-passphrase "$STELLAR_NETWORK_PASSPHRASE")

echo "Shipment contract deployed: $SHIPMENT_CONTRACT_ID"

# Deploy NFT contract
echo "Deploying NFT contract..."
NFT_CONTRACT_ID=$(stellar contract deploy \
  --wasm "$NFT_WASM" \
  --source-account "$STELLAR_IDENTITY" \
  --rpc-url "$STELLAR_RPC_URL" \
  --network-passphrase "$STELLAR_NETWORK_PASSPHRASE" \
  -- \
  --admin "$SHIPMENT_CONTRACT_ID" \
  --name "NavinPOD" \
  --symbol "NPOD")

echo "NFT contract deployed: $NFT_CONTRACT_ID"

# Write addresses to .env.testnet
# Each value is shell-quoted (%q) so the file can be sourced by bash even when a
# value contains spaces or shell metacharacters, such as the default passphrase.
ENV_FILE=".env.testnet"
{
  printf 'STELLAR_NETWORK=%q\n' "$STELLAR_NETWORK"
  printf 'TOKEN_CONTRACT_ID=%q\n' "$TOKEN_CONTRACT_ID"
  printf 'SHIPMENT_CONTRACT_ID=%q\n' "$SHIPMENT_CONTRACT_ID"
  printf 'NFT_CONTRACT_ID=%q\n' "$NFT_CONTRACT_ID"
  printf 'STELLAR_IDENTITY=%q\n' "$STELLAR_IDENTITY"
  printf 'STELLAR_RPC_URL=%q\n' "$STELLAR_RPC_URL"
  printf 'STELLAR_NETWORK_PASSPHRASE=%q\n' "$STELLAR_NETWORK_PASSPHRASE"
} > "$ENV_FILE"

echo ""
echo "Deployment complete!"
echo "Contract addresses saved to $ENV_FILE"
echo ""
echo "TOKEN_CONTRACT_ID=$TOKEN_CONTRACT_ID"
echo "SHIPMENT_CONTRACT_ID=$SHIPMENT_CONTRACT_ID"
echo "NFT_CONTRACT_ID=$NFT_CONTRACT_ID"
