#!/usr/bin/env bash
# Runs deploy-testnet.sh with a stub stellar CLI (no network access), then checks
# that the generated .env.testnet can be sourced under `set -euo pipefail` and
# restores every value, including a passphrase with spaces and a semicolon.
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

BIN_DIR="$TMP_DIR/bin"
WORK_DIR="$TMP_DIR/work"
WASM_DIR="$WORK_DIR/target/wasm32-unknown-unknown/release"
mkdir -p "$BIN_DIR" "$WASM_DIR"
for wasm in navin_token shipment navin_nft; do
  : > "$WASM_DIR/$wasm.wasm"
done

# Stub stellar CLI: the identity already exists, and each `contract deploy`
# prints a fake contract ID derived from the WASM file name.
cat > "$BIN_DIR/stellar" << 'STUB'
#!/usr/bin/env bash
case "$1 $2" in
  "keys show") exit 0 ;;
  "contract deploy")
    wasm=""
    while [[ $# -gt 0 ]]; do
      if [[ "$1" == "--wasm" ]]; then wasm="$2"; fi
      shift
    done
    printf 'C_%s\n' "$(basename "$wasm" .wasm)"
    ;;
  *) echo "stub stellar: unexpected call: $*" >&2; exit 1 ;;
esac
STUB
chmod +x "$BIN_DIR/stellar"

PASSPHRASE='Custom Test Network ; with spaces'
RPC_URL='https://rpc.example.test:443'

(
  cd "$WORK_DIR"
  PATH="$BIN_DIR:$PATH" \
    STELLAR_IDENTITY=test-identity \
    STELLAR_RPC_URL="$RPC_URL" \
    STELLAR_NETWORK_PASSPHRASE="$PASSPHRASE" \
    bash "$REPO_DIR/scripts/deploy-testnet.sh" > "$TMP_DIR/deploy.log" 2>&1
)

# Source the generated file in a fresh strict shell and print each variable.
actual="$(cd "$WORK_DIR" && bash -c '
  set -euo pipefail
  source .env.testnet
  printf "%s\n" \
    "$TOKEN_CONTRACT_ID" "$SHIPMENT_CONTRACT_ID" "$NFT_CONTRACT_ID" \
    "$STELLAR_IDENTITY" "$STELLAR_RPC_URL" "$STELLAR_NETWORK_PASSPHRASE"
')"

expected="$(printf '%s\n' \
  "C_navin_token" "C_shipment" "C_navin_nft" \
  "test-identity" "$RPC_URL" "$PASSPHRASE")"

if [[ "$actual" != "$expected" ]]; then
  echo "FAIL: sourced .env.testnet values do not match" >&2
  echo "--- expected" >&2
  printf '%s\n' "$expected" >&2
  echo "--- actual" >&2
  printf '%s\n' "$actual" >&2
  exit 1
fi

echo "PASS: .env.testnet sources cleanly and restores all six values"
