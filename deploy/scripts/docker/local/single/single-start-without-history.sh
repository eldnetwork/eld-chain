#!/usr/bin/env bash
# Wipe named volumes and start the local single node from genesis.
# Image is eld-tendermint-rs:latest from cluster-build-all-local.sh.
# Project name is eld-single, so this does not touch the 4-node volumes.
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

echo "Starting single compose without history using eld-tendermint-rs:latest"
compose down --volumes --remove-orphans

echo "eld-tendermint unsafe-reset-all on tendermint-1"
compose run --rm --no-deps tendermint-1 \
  eld-tendermint unsafe-reset-all --home /tendermint-rs/.tendermint
compose run --rm --no-deps --user root --entrypoint chown tendermint-1 \
  1000:1000 /app/data

compose up -d

echo "Started single compose with fresh state (history wiped)."
