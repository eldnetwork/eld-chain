#!/usr/bin/env bash
# Restart the local 4-node compose, keeping named volumes (chain / Tendermint history).
# Does not run unsafe-reset-all. The image is eld-tendermint-rs:latest. Does not pull.
# Each node is one process. The ABCI app runs inside eld-tendermint.
#
# Optional: --with-faucet
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"
require_env ELD_SNAPSHOT_QUERY_TOKEN
COMPOSE_FILE="$DEPLOY_DIR/docker/local/cluster/compose.yaml"

FAUCET_PROFILE=()
if [[ "${1:-}" == "--with-faucet" ]]; then
  require_env FAUCET_VERSION_TAG
  WALLET="$DEPLOY_DIR/docker/local/cluster/faucet/wallets.json"
  if [[ ! -f "$WALLET" ]]; then
    echo "Missing faucet wallet: $WALLET" >&2
    echo "Create wallet-faucet-1 there before --with-faucet." >&2
    exit 1
  fi
  FAUCET_PROFILE=(--profile faucet)
elif [[ -n "${1:-}" ]]; then
  echo "Unknown option: $1" >&2
  echo "Usage: $0 [--with-faucet]" >&2
  exit 1
fi

if ! docker image inspect eld-tendermint-rs:latest >/dev/null 2>&1; then
  echo "Missing local image eld-tendermint-rs:latest." >&2
  echo "Build it first: ${SCRIPT_DIR}/cluster-build-all-local.sh" >&2
  exit 1
fi

compose() {
  docker compose -f "$COMPOSE_FILE" --env-file "$DEPLOY_ENV_FILE" ${FAUCET_PROFILE[@]+"${FAUCET_PROFILE[@]}"} "$@"
}

echo "Starting 4-node compose with history using eld-tendermint-rs:latest"
compose down --remove-orphans
compose up -d

echo "Started 4-node compose (volumes kept)."
