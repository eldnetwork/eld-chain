#!/usr/bin/env bash
# Stop the local single node and the compose network.
# Named volumes are left in place so single-start-with-history.sh can resume.
# Does not touch the 4-node stack.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"
COMPOSE_FILE="$DEPLOY_DIR/docker/local/single/compose.yaml"

echo "Stopping single compose (eld-tendermint-rs:latest)"
docker compose -f "$COMPOSE_FILE" --env-file "$DEPLOY_ENV_FILE" down --remove-orphans

echo "Stopped single compose (volumes kept)."
