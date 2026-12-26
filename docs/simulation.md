# Transaction Simulation Guide

Simulate Navin Shipment contract calls to estimate success/failure and resource
usage **before** submitting real transactions. No ledger state is modified and
no fees are charged during simulation.

> **Scope note:** this is client-side simulation — `stellar contract invoke`
> (or an RPC `simulateTransaction` call) running the contract off-chain
> against current ledger state to preview the outcome. It is unrelated to
> the on-chain `preflight_check_shipment_available` guard described in
> [`docs/preflight-helpers.md`](preflight-helpers.md), which runs inside the
> contract itself on every real invocation to reject mutations on archived
> shipment data. Simulation can surface the same `ShipmentUnavailable`
> error the preflight helper would raise on submission, but it does not
> replace or duplicate that on-chain check.

---

## Why simulate?

| Concern | What simulation tells you |
|---|---|
| Will the call succeed? | Returns the same error the live call would return |
| How much will it cost? | Minimum fee recommendation in stroops |
| What auth is required? | Lists all required signers |
| Resource budget | CPU instructions, memory bytes, ledger reads/writes |

---

## Prerequisites

1. **Stellar CLI** installed
   ```
   cargo install --locked stellar-cli --features opt
   ```
   Or follow the [official install guide](https://github.com/stellar/stellar-cli?tab=readme-ov-file#install).

2. **Contracts built**
   ```bash
   ./scripts/build.sh
   ```

3. For **testnet/mainnet**: contracts deployed and `SHIPMENT_CONTRACT_ID` set
   ```bash
   ./scripts/deploy-testnet.sh
   source .env.testnet
   ```

---

## Running the simulation script

```bash
# Simulate all core methods in one shot (needs the setup below)
./scripts/simulate.sh

# Simulate a single method
./scripts/simulate.sh initialize
./scripts/simulate.sh create_shipment
./scripts/simulate.sh update_status
./scripts/simulate.sh deposit_escrow
./scripts/simulate.sh raise_dispute
./scripts/simulate.sh report_condition_breach
./scripts/simulate.sh get_contract_config
```

### Environment variables

| Variable | Default | Description |
|---|---|---|
| `STELLAR_NETWORK` | `testnet` | `local` \| `testnet` \| `mainnet`. Selected in `scripts/testnet-config.sh`, which also sets the RPC URL and passphrase. |
| `STELLAR_IDENTITY` | `navin-testnet` | Stellar CLI key alias for the sender (company) calls |
| `CARRIER_IDENTITY` | Same as `STELLAR_IDENTITY` | Stellar CLI key alias for carrier calls (`update_status`, `report_condition_breach`) |
| `SHIPMENT_CONTRACT_ID` | _(required)_ | Deployed shipment contract address |
| `TOKEN_CONTRACT_ID` | _(required for `initialize`)_ | Deployed token contract address |
| `SHIPMENT_ID` | `1` | Existing shipment ID used in per-shipment simulations |
| `RECEIVER_ADDR` | _(required for `all` and `create_shipment`)_ | Receiver address; must differ from the sender and the carrier |
| `CARRIER_ADDR` | _(required for `all`, `create_shipment`, `update_status`, `report_condition_breach`)_ | Carrier address; must differ from the sender and the receiver |
| `SHIPMENT_SCHEMA` | `docs/contract-schema.shipment.json` | Schema used to check flag names before invoking |

### Setup for `all`

`simulate.sh all` runs every method except `initialize`. Simulations do not
change state, so each one is checked against the same ledger state. Before you
run it, the following must already be true:

1. The contract is deployed and initialized (`./scripts/init-testnet.sh`, or
   `initialize` run once on a fresh deployment).
2. The sender identity (`STELLAR_IDENTITY`) holds the company role. The admin
   grants it with `add_company(admin, company)`.
3. `CARRIER_ADDR` holds the carrier role (`add_carrier(admin, carrier)`) and is
   whitelisted by the company (`add_carrier_to_whitelist(company, carrier)`).
4. A shipment with ID `SHIPMENT_ID` (default `1`) exists in status `Created`,
   with sender = the company identity and carrier = `CARRIER_ADDR`, and a
   deadline in the future. Its escrow must not be locked. `deposit_escrow` only
   succeeds on a `Created` shipment.
5. `RECEIVER_ADDR` and `CARRIER_ADDR` are different from each other and from the
   sender. The contract rejects equal participants with
   `InvalidShipmentParticipants`.

Example for the testnet, with a separate carrier key:
```bash
export STELLAR_NETWORK=testnet
source .env.testnet
export CARRIER_IDENTITY=navin-carrier
export CARRIER_ADDR="$(stellar keys address "$CARRIER_IDENTITY")"
export RECEIVER_ADDR="<a third funded address>"
./scripts/simulate.sh all
```

The script checks the participant addresses before it makes any RPC call. It
exits `1` with a message when `RECEIVER_ADDR` or `CARRIER_ADDR` is missing, or
when the three addresses are not distinct.

### Exit status and failures

Each simulation is checked:

- Before calling the CLI, the script compares each `--flag` against the
  method's parameters in [`contract-schema.shipment.json`](contract-schema.shipment.json)
  (requires `jq`; the check is skipped with a note when `jq` or the schema is
  missing). Unknown or missing parameters are reported as an argument error
  and the call is not sent.
- A simulation whose `stellar contract invoke` command exits non-zero is
  reported as `FAILED: <method>`.

The exit status is:

- `0` when every simulation the script ran succeeds.
- `1` when a simulation fails, when an argument is wrong (unknown method, flag
  not in the schema), or when a setting is missing or invalid
  (`SHIPMENT_CONTRACT_ID`, `RECEIVER_ADDR`, `CARRIER_ADDR`, distinct
  participants, unknown `STELLAR_NETWORK`).

The setting checks run before any RPC call. In `all` mode the script keeps
going after a simulation failure so you see every result, then prints a summary
of the failed methods and exits `1`. Use the exit status to gate CI only after
the setup above is in place; otherwise `all` exits `1` by design.

**Example — testnet with custom shipment ID:**
```bash
export STELLAR_NETWORK=testnet
source .env.testnet
SHIPMENT_ID=42 ./scripts/simulate.sh raise_dispute
```

---

## Local development (local node)

`STELLAR_NETWORK` picks the target. `local` points every script at
`http://localhost:8000` and never contacts a public testnet host. Without the
variable, the scripts target testnet.

Start a local Stellar node with Docker (the `stellar/quickstart` image serves
RPC, Horizon and Friendbot on port 8000):
```bash
docker run --rm -d \
  -p 8000:8000 \
  --name stellar-local \
  stellar/quickstart \
  --local
```

Wait for the node to be ready, then:
```bash
# Generate a local identity and fund it from the local friendbot
stellar keys generate local-dev --network local
curl -s "http://localhost:8000/friendbot?addr=$(stellar keys address local-dev)" > /dev/null

# Deploy and initialize contracts on the local node
STELLAR_NETWORK=local STELLAR_IDENTITY=local-dev ./scripts/deploy-testnet.sh
source .env.testnet
STELLAR_NETWORK=local ./scripts/init-testnet.sh

# Simulate methods against the local node
STELLAR_NETWORK=local ./scripts/simulate.sh
```

`deploy-testnet.sh` and `init-testnet.sh` print the selected network before they
act. `deploy-testnet.sh` refuses `mainnet`, and `init-testnet.sh` refuses it too.
`.env.testnet` records the `STELLAR_NETWORK` it was written for, and the init
script re-selects the network from it after sourcing.

---

## How simulation works under the hood

`--send=no` causes the Stellar CLI to:

1. Build the transaction XDR from the provided arguments.
2. Call the RPC `simulateTransaction` endpoint with the unsigned transaction.
3. Parse and print the simulation response (success/error, resource usage, auth).
4. **Stop before signing or broadcasting.**

The same path is used internally when you run `stellar contract invoke` without
`--send=no` — the CLI always simulates first, then prompts before submitting.

---

## Interpreting simulation output

### Successful simulation

```
════════════════════════════════════════════════════════════════
  SIMULATE: create_shipment(sender, receiver, carrier, ...)
════════════════════════════════════════════════════════════════
Simulating...

Authorization required:
  1. sender (address: GC...)
     └─ create_shipment(sender: GC..., ...)

Resources:
  CPU instructions : 1_234_567
  Memory bytes     :    56_789
  Ledger reads     :         8
  Ledger writes    :         4

Min recommended fee: 1234 stroops

OK: create_shipment(sender, receiver, carrier, ...)
```

### Failed simulation

```
════════════════════════════════════════════════════════════════
  SIMULATE: raise_dispute(caller, shipment_id=1, reason_hash)
════════════════════════════════════════════════════════════════
Simulating...

Simulation failed: Error(Contract, #4) — ShipmentNotFound
FAILED: raise_dispute(caller, shipment_id=1, reason_hash)
```

Error codes map directly to `NavinError` variants in
[`contracts/shipment/src/errors.rs`](../contracts/shipment/src/errors.rs).

### Resource fields explained

| Field | Description |
|---|---|
| CPU instructions | Compute budget consumed. Exceeding the limit causes a `Resources` error. |
| Memory bytes | Memory budget. Soroban enforces a per-transaction cap. |
| Ledger reads | Number of ledger entries read. Each read costs a fee. |
| Ledger writes | Number of ledger entries written/created. Higher cost than reads. |
| Min fee (stroops) | Minimum base fee + resource fee. Use this as `--fee` when submitting. |

---

## Simulating without the script

You can simulate any method directly with the Stellar CLI:

```bash
stellar contract invoke \
  --id         "$SHIPMENT_CONTRACT_ID" \
  --source     "$STELLAR_IDENTITY" \
  --network    testnet \
  --send=no \
  -- get_contract_config
```

To simulate with a specific fee budget:
```bash
stellar contract invoke \
  --id         "$SHIPMENT_CONTRACT_ID" \
  --source     "$STELLAR_IDENTITY" \
  --network    testnet \
  --fee        10000 \
  --send=no \
  -- raise_dispute \
  --caller      "$CALLER_ADDR" \
  --shipment_id 1 \
  --reason_hash "0101010101010101010101010101010101010101010101010101010101010101"
```

---

## Core methods reference

| Method | Who can call | Key parameters |
|---|---|---|
| `initialize` | Deployer (once) | `admin`, `token_contract` |
| `create_shipment` | Company | `sender`, `receiver`, `carrier`, `data_hash`, `payment_milestones`, `deadline` |
| `update_status` | Carrier | `caller`, `shipment_id`, `new_status`, `data_hash` |
| `deposit_escrow` | Company | `from`, `shipment_id`, `amount` |
| `confirm_delivery` | Receiver | `receiver`, `shipment_id`, `confirmation_hash` (releases remaining escrow) |
| `release_escrow` | Receiver / Admin | `caller`, `shipment_id` (only for escrow left on records from older contract versions) |
| `raise_dispute` | Sender / Receiver / Carrier | `caller`, `shipment_id`, `reason_hash` |
| `resolve_dispute` | Admin | `admin`, `shipment_id`, `resolution`, `reason_hash` |
| `report_condition_breach` | Carrier (assigned) | `carrier`, `shipment_id`, `breach_type`, `severity`, `data_hash` |
| `get_contract_config` | Anyone | — |
| `update_config` | Admin | `admin`, `new_config` (see `ContractConfig`) |

Flag names must match the contract parameter names exactly (see
[`contract-schema.shipment.json`](contract-schema.shipment.json)); the CLI
rejects unknown flags before simulating.

Unit enum variants (`ShipmentStatus`, `BreachType`, `Severity`, …) are passed
as a bare JSON string, e.g. `--new_status '"InTransit"'` or
`--severity '"Critical"'` — not `'{"InTransit":null}'`.

For a full list of methods and their parameters, see the
[Integration Guide](integration-guide.md).

---

## Troubleshooting

**`stellar` CLI not found**
Install the CLI — see [Prerequisites](#prerequisites).

**`SHIPMENT_CONTRACT_ID is not set`**
Deploy first with `./scripts/deploy-testnet.sh` and `source .env.testnet`.

**Simulation returns `NotInitialized (#2)`**
The contract has not been initialised. Run `./scripts/init-testnet.sh`, or
`simulate.sh initialize` on a fresh deployment.

**`simulate.sh initialize` returns `AlreadyInitialized`**
Expected on a deployment that was already initialised. `initialize` is not part
of `all` for this reason.

**Simulation returns `ShipmentNotFound (#4)`**
The `SHIPMENT_ID` doesn't exist on the network you're targeting. Create a
shipment first or set `SHIPMENT_ID` to a valid ID.

**`FAILED: ... (argument error, not sent to the CLI)`**
A flag name does not match the contract schema. The message lists the
expected parameters; rename the flag to match.

**`Error(Host, ...)`**
This is a host-level error (e.g., insufficient auth, budget exceeded). Add
`--verbose` to the Stellar CLI call for detailed diagnostic output.
