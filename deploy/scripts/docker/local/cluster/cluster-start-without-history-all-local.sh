#!/usr/bin/env bash
# Wipe deploy-local volumes and start the 4-node compose from genesis.
# The image is the local tag from cluster-build-all-local.sh
# (eld-tendermint-rs:latest). Does not build or pull. Does not touch project
# `deploy` or `deploy-tm-rs` volumes.
# Stop any other local cluster first: container names and host ports match.
# Each node is one process. The ABCI app runs inside eld-tendermint.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"
require_env ELD_SNAPSHOT_QUERY_TOKEN
COMPOSE_FILE="$DEPLOY_DIR/docker/local/cluster/compose-all-local.yaml"

if [[ -n "${1:-}" ]]; then
  echo "Unknown option: $1" >&2
  echo "Usage: $0" >&2
  exit 1
fi

for image in eld-tendermint-rs:latest; do
  if ! docker image inspect "$image" >/dev/null 2>&1; then
    echo "Missing local image ${image}." >&2
    echo "Build it first: ${SCRIPT_DIR}/cluster-build-all-local.sh" >&2
    exit 1
  fi
done

compose() {
  docker compose -f "$COMPOSE_FILE" --env-file "$DEPLOY_ENV_FILE" "$@"
}

echo "Starting 4-node local compose without history using eld-tendermint-rs:latest"
# --remove-orphans drops eld-app containers left by an older compose file.
compose down --volumes --remove-orphans
unset COMPOSE_PROFILES

for i in 1 2 3 4; do
  echo "eld-tendermint unsafe-reset-all on tendermint-${i}"
  compose run --rm --no-deps "tendermint-${i}" \
    eld-tendermint unsafe-reset-all --home /tendermint-rs/.tendermint
  # A fresh volume is root-owned. Both processes run as uid 1000.
  compose run --rm --no-deps --user root --entrypoint chown "tendermint-${i}" \
    1000:1000 /app/data
done

compose up -d

echo "Started 4-node local compose with fresh state (history wiped)."
