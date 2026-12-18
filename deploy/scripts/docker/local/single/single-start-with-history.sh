#!/usr/bin/env bash
# Restart the local single node, keeping named volumes.
# Image is eld-tendermint-rs:latest from cluster-build-all-local.sh.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"
require_env ELD_SNAPSHOT_QUERY_TOKEN
COMPOSE_FILE="$DEPLOY_DIR/docker/local/single/compose.yaml"

if ! docker image inspect eld-tendermint-rs:latest >/dev/null 2>&1; then
  echo "Missing local image eld-tendermint-rs:latest." >&2
  echo "Build it first: ${SCRIPT_DIR}/../cluster/cluster-build-all-local.sh" >&2
  exit 1
fi

compose() {
  docker compose -f "$COMPOSE_FILE" --env-file "$DEPLOY_ENV_FILE" "$@"
}

echo "Starting single compose with history using eld-tendermint-rs:latest"
compose down --remove-orphans
compose up -d

echo "Started single compose (volumes kept)."
