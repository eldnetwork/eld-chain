#!/usr/bin/env bash
# Stop the local 4-node stack (compose project deploy-local): eld-app and
# Tendermint containers, plus the compose network. Named volumes are left
# in place. Does not touch project `deploy` or `deploy-tm-rs` volumes.
# Does not rebuild or pull images.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"
COMPOSE_FILE="$DEPLOY_DIR/docker/local/cluster/compose-all-local.yaml"

echo "Stopping 4-node local compose (eld-app:latest and eld-tendermint-rs:latest)"
docker compose -f "$COMPOSE_FILE" --env-file "$DEPLOY_ENV_FILE" down --remove-orphans

echo "Stopped 4-node local compose (chain volumes kept)."
