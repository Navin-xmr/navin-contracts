#!/usr/bin/env bash
# Shared network config; sourced by deploy-testnet.sh, init-testnet.sh and simulate.sh.
#
# STELLAR_NETWORK selects the target: local | testnet | mainnet (default: testnet).
# Call select_stellar_network after sourcing to set the RPC URL, passphrase,
# friendbot URL and CLI network name for that target. Explicit STELLAR_RPC_URL,
# STELLAR_NETWORK_PASSPHRASE or STELLAR_FRIENDBOT_URL values take precedence.

STELLAR_NETWORK="${STELLAR_NETWORK:-testnet}"
STELLAR_IDENTITY="${STELLAR_IDENTITY:-navin-testnet}"

select_stellar_network() {
  case "$STELLAR_NETWORK" in
    local)
      STELLAR_CLI_NETWORK="local"
      STELLAR_RPC_URL="${STELLAR_RPC_URL:-http://localhost:8000/rpc}"
      STELLAR_NETWORK_PASSPHRASE="${STELLAR_NETWORK_PASSPHRASE:-Standalone Network ; February 2017}"
      STELLAR_FRIENDBOT_URL="${STELLAR_FRIENDBOT_URL:-http://localhost:8000/friendbot}"
      ;;
    testnet)
      STELLAR_CLI_NETWORK="testnet"
      STELLAR_RPC_URL="${STELLAR_RPC_URL:-https://soroban-testnet.stellar.org:443}"
      STELLAR_NETWORK_PASSPHRASE="${STELLAR_NETWORK_PASSPHRASE:-Test SDF Network ; September 2015}"
      STELLAR_FRIENDBOT_URL="${STELLAR_FRIENDBOT_URL:-https://friendbot.stellar.org}"
      ;;
    mainnet)
      # No friendbot on mainnet: identities must be created and funded by the operator.
      STELLAR_CLI_NETWORK="mainnet"
      STELLAR_RPC_URL="${STELLAR_RPC_URL:-https://soroban.stellar.org:443}"
      STELLAR_NETWORK_PASSPHRASE="${STELLAR_NETWORK_PASSPHRASE:-Public Global Stellar Network ; September 2015}"
      STELLAR_FRIENDBOT_URL="${STELLAR_FRIENDBOT_URL:-}"
      ;;
    *)
      echo "Error: unknown STELLAR_NETWORK='$STELLAR_NETWORK'. Use local | testnet | mainnet." >&2
      return 1
      ;;
  esac
  export STELLAR_NETWORK STELLAR_CLI_NETWORK STELLAR_RPC_URL STELLAR_NETWORK_PASSPHRASE STELLAR_FRIENDBOT_URL
}

require_stellar_cli() {
  if ! command -v stellar > /dev/null 2>&1; then
    echo "Error: stellar CLI not found. Please install it first." >&2
    return 1
  fi
}
