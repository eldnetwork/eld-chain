#!/usr/bin/env bash
# Stop the local 4-node stack (compose project deploy): the Tendermint
# containers, the faucet when it is running, and the compose network.
# Named volumes are left in place so cluster-start-with-history.sh can resume.
# compose.ghcr.yaml uses the same project name, so this also stops that stack.
# Does not pull images.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"
COMPOSE_FILE="$DEPLOY_DIR/docker/local/cluster/compose.yaml"

echo "Stopping 4-node compose (eld-tendermint-rs:latest)"
docker compose -f "$COMPOSE_FILE" --env-file "$DEPLOY_ENV_FILE" --profile faucet down --remove-orphans

echo "Stopped 4-node compose (volumes kept)."
