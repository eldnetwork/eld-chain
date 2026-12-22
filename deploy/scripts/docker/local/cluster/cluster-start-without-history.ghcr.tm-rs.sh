#!/usr/bin/env bash
# Wipe deploy-tm-rs volumes and start the 4-node compose from genesis.
# The image is TM_RS_IMAGE from deploy/.env. Compose pulls it. Does not build locally.
# Does not touch project `deploy` volumes.
# Each node is one process. The ABCI app runs inside eld-tendermint.
#
# Optional flags (combinable):
#   --with-faucet      enable the faucet Compose profile
#   --with-analytics   enable the analytics sidecar profile
#                      (ghcr.io/eldnetwork/eld-analytics:${ANALYTICS_TAG_GHCR})
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"
require_env ELD_SNAPSHOT_QUERY_TOKEN
require_env TM_RS_IMAGE
COMPOSE_FILE="$DEPLOY_DIR/docker/local/cluster/compose.ghcr.tm-rs.yaml"

FAUCET_PROFILE=()
ANALYTICS_PROFILE=()

for arg in "$@"; do
  case "$arg" in
    --with-faucet)
      require_env FAUCET_VERSION_TAG
      WALLET="$DEPLOY_DIR/docker/local/cluster/faucet/wallets.json"
      if [[ ! -f "$WALLET" ]]; then
        echo "Missing faucet wallet: $WALLET" >&2
        echo "Create wallet-faucet-1 there before --with-faucet." >&2
        exit 1
      fi
      FAUCET_PROFILE=(--profile faucet)
      ;;
    --with-analytics)
      require_env ANALYTICS_TAG_GHCR
      ANALYTICS_PROFILE=(--profile analytics)
      ;;
    *)
      echo "Unknown option: $arg" >&2
      echo "Usage: $0 [--with-faucet] [--with-analytics]" >&2
      exit 1
      ;;
  esac
done

compose() {
  docker compose -f "$COMPOSE_FILE" --env-file "$DEPLOY_ENV_FILE" \
    ${FAUCET_PROFILE[@]+"${FAUCET_PROFILE[@]}"} \
    ${ANALYTICS_PROFILE[@]+"${ANALYTICS_PROFILE[@]}"} \
    "$@"
}

echo "Starting 4-node compose without history using ${TM_RS_IMAGE}"
if [[ ${#ANALYTICS_PROFILE[@]} -gt 0 ]]; then
  echo "Analytics image ghcr.io/eldnetwork/eld-analytics:${ANALYTICS_TAG_GHCR}"
fi
compose down --volumes --remove-orphans
unset COMPOSE_PROFILES

for i in 1 2 3 4; do
  echo "eld-tendermint unsafe-reset-all on tendermint-${i}"
  compose run --rm --no-deps "tendermint-${i}" \
    eld-tendermint unsafe-reset-all --home /tendermint-rs/.tendermint
  compose run --rm --no-deps --user root --entrypoint chown "tendermint-${i}" \
    1000:1000 /app/data
done

compose up -d

echo "Started 4-node compose with fresh state (history wiped)."
