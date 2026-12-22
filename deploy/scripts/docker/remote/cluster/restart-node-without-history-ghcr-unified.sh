#!/usr/bin/env bash
# SSH to the EC2 host, wipe one tendermint node's volumes, and start that
# node again from genesis. The other nodes, faucet, and analytics stay up.
# The restarted node catches up from the peers that kept running.
# Connection settings come from deploy/.env.
# On the host, compose, nodes, and image tags come from ~/cluster
# (written by copy-cluster-to-ec2.sh).
#
# Usage: restart-node-without-history-ghcr-unified.sh tendermint-1
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEPLOY_DIR="$(cd "${SCRIPT_DIR}/../../../.." && pwd)"
REPO_ROOT="$(cd "${DEPLOY_DIR}/.." && pwd)"
ENV_FILE="${DEPLOY_DIR}/.env"

if [[ $# -ne 1 ]]; then
  echo "Usage: $0 tendermint-1|tendermint-2|tendermint-3|tendermint-4" >&2
  exit 1
fi

case "$1" in
  tendermint-1|tendermint-2|tendermint-3|tendermint-4) ;;
  *)
    echo "Unknown service: $1" >&2
    echo "Usage: $0 tendermint-1|tendermint-2|tendermint-3|tendermint-4" >&2
    exit 1
    ;;
esac

if [[ ! -f "$ENV_FILE" ]]; then
  echo "missing env file: $ENV_FILE" >&2
  exit 1
fi
# shellcheck disable=SC1090
source "$ENV_FILE"

require_env() {
  local name="$1"
  local value="${!name:-}"
  if [[ -z "$value" ]]; then
    echo "$name is not set in $ENV_FILE" >&2
    exit 1
  fi
}

require_env EC2_HOST
require_env EC2_USER
require_env EC2_SSH_KEY_FILE
require_env EC2_SSH_PORT

if [[ "$EC2_SSH_KEY_FILE" != /* ]]; then
  EC2_SSH_KEY_FILE="${REPO_ROOT}/${EC2_SSH_KEY_FILE}"
fi
if [[ ! -f "$EC2_SSH_KEY_FILE" ]]; then
  echo "missing SSH key file: $EC2_SSH_KEY_FILE" >&2
  exit 1
fi

REMOTE="${EC2_USER}@${EC2_HOST}"
SSH=(ssh -i "$EC2_SSH_KEY_FILE" -p "$EC2_SSH_PORT" -o StrictHostKeyChecking=accept-new)

"${SSH[@]}" "$REMOTE" bash -s -- "$1" <<'EOF'
set -euo pipefail

SERVICE="$1"
NODE_INDEX="${SERVICE#tendermint-}"
CLUSTER_DIR="${HOME}/cluster"
ENV_FILE="${CLUSTER_DIR}/.env"
COMPOSE_FILE="${CLUSTER_DIR}/compose.ghcr.unified.yaml"
# Matches `name:` in compose.ghcr.unified.yaml.
PROJECT="deploy-unified"

if [[ ! -f "$ENV_FILE" ]]; then
  echo "missing env file on host: $ENV_FILE" >&2
  exit 1
fi
if [[ ! -f "$COMPOSE_FILE" ]]; then
  echo "missing compose file on host: $COMPOSE_FILE" >&2
  exit 1
fi
# shellcheck disable=SC1090
source "$ENV_FILE"

require_env() {
  local name="$1"
  local value="${!name:-}"
  if [[ -z "$value" ]]; then
    echo "$name is not set in $ENV_FILE" >&2
    exit 1
  fi
}

require_env ELD_SNAPSHOT_QUERY_TOKEN
require_env TM_RS_IMAGE

compose() {
  # stdin is the remote script. Compose must not read it, or `up` never runs.
  docker compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" \
    "$@" </dev/null
}

wipe_volume() {
  local volume="$1"
  local mount="$2"
  if ! docker volume inspect "$volume" >/dev/null 2>&1; then
    echo "volume ${volume} is already absent"
    return 0
  fi
  # Analytics may still mount this volume read-only, so the volume itself
  # cannot be removed. Delete its contents and leave the other containers up.
  docker run --rm --user root --entrypoint bash \
    -v "${volume}:${mount}" \
    "$TM_RS_IMAGE" \
    -c "find '${mount}' -mindepth 1 -maxdepth 1 -exec rm -rf {} +"
}

echo "Restarting ${SERVICE} on ${HOSTNAME} without history using ${TM_RS_IMAGE}"
compose stop "$SERVICE"
compose rm -f "$SERVICE"

wipe_volume "${PROJECT}_tendermint-data-${NODE_INDEX}" /tendermint-home
wipe_volume "${PROJECT}_eld-data-${NODE_INDEX}" /app-data

echo "eld-tendermint unsafe-reset-all on ${SERVICE}"
compose run --rm --no-deps "$SERVICE" \
  eld-tendermint unsafe-reset-all --home /tendermint-rs/.tendermint
# A fresh volume is root-owned. The tendermint image runs as uid 1000 and does not seed /app/data.
compose run --rm --no-deps --user root --entrypoint chown "$SERVICE" \
  1000:1000 /app/data

compose up -d --no-deps "$SERVICE"

echo "Started ${SERVICE} on ${HOSTNAME} with fresh state (history wiped). Other containers were left running."
EOF
