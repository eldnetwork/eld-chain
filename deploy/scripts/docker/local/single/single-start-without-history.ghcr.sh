#!/usr/bin/env bash
# Wipe named volumes and start the single node from genesis.
# The image is TM_RS_IMAGE from deploy/.env. Does not build locally.
# Project name is eld-single, so this does not touch the 4-node volumes.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"
require_env ELD_SNAPSHOT_QUERY_TOKEN
require_env TM_RS_IMAGE
COMPOSE_FILE="$DEPLOY_DIR/docker/local/single/compose.ghcr.yaml"

compose() {
  docker compose -f "$COMPOSE_FILE" --env-file "$DEPLOY_ENV_FILE" "$@"
}

echo "Starting single compose without history using ${TM_RS_IMAGE}"
compose down --volumes --remove-orphans

echo "eld-tendermint unsafe-reset-all on tendermint-1"
compose run --rm --no-deps tendermint-1 \
  eld-tendermint unsafe-reset-all --home /tendermint-rs/.tendermint
compose run --rm --no-deps --user root --entrypoint chown tendermint-1 \
  1000:1000 /app/data

compose up -d

echo "Started single compose with fresh state (history wiped)."
