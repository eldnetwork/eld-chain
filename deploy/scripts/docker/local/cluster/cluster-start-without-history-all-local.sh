#!/usr/bin/env bash
# Wipe deploy-local volumes and start the 4-node compose from genesis.
# Images are the local tags from cluster-build-all-local.sh (eld-app:latest and
# eld-tendermint-rs:latest). Does not build or pull. Does not touch project
# `deploy` or `deploy-tm-rs` volumes.
# Stop any other local cluster first: container names and host ports match.
# The ABCI mode is ELD_ABCI_APP on x-tm-env in compose-all-local.yaml.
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

for image in eld-app:latest eld-tendermint-rs:latest; do
  if ! docker image inspect "$image" >/dev/null 2>&1; then
    echo "Missing local image ${image}." >&2
    echo "Build it first: ${SCRIPT_DIR}/cluster-build-all-local.sh" >&2
    exit 1
  fi
done

compose() {
  docker compose -f "$COMPOSE_FILE" --env-file "$DEPLOY_ENV_FILE" "$@"
}

ABCI_MODE="$(
  compose config --format json \
    | python3 -c 'import json,sys; print(json.load(sys.stdin)["services"]["tendermint-1"]["environment"]["ELD_ABCI_APP"])'
)"
case "$ABCI_MODE" in
  proxy | local) ;;
  *)
    echo "ELD_ABCI_APP in ${COMPOSE_FILE} must be local or proxy, got ${ABCI_MODE}" >&2
    exit 1
    ;;
esac

echo "Starting 4-node local compose without history (${ABCI_MODE}) using eld-app:latest and eld-tendermint-rs:latest"
# Down with the proxy profile so eld-app containers from a previous proxy run are removed.
COMPOSE_PROFILES=proxy compose down --volumes --remove-orphans
if [[ "$ABCI_MODE" == "proxy" ]]; then
  export COMPOSE_PROFILES=proxy
else
  unset COMPOSE_PROFILES
fi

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
