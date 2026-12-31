#!/usr/bin/env bash
set -euo pipefail

# Requires Stellar CLI installed and a funded identity named reloop-admin.
stellar contract build --package reloop-contract
WASM="target/wasm32v1-none/release/reloop_contract.wasm"

stellar network use testnet
stellar keys address reloop-admin >/dev/null

CONTRACT_ID=$(stellar contract deploy \
  --wasm "$WASM" \
  --source reloop-admin \
  --network testnet)

echo "Deployed ReLoop contract: $CONTRACT_ID"
echo "Initialize it with:"
echo "stellar contract invoke --id $CONTRACT_ID --source reloop-admin --network testnet -- initialize --admin \$(stellar keys address reloop-admin)"
echo
echo "Save this contract ID in the frontend configuration. Do not commit secret keys."
