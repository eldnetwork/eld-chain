#!/usr/bin/env bash
# SSH to the EC2 host, wipe ~/cluster volumes, and start the 4-node
# rust-Tendermint compose from genesis.
# Connection settings come from deploy/.env.
# On the host, compose, nodes, and image tags come from ~/cluster
# (written by copy-cluster-to-ec2.sh).
#
# Optional flags (combinable), applied on the host:
#   --with-faucet      enable the faucet Compose profile
#   --with-analytics   enable the analytics sidecar profile
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEPLOY_DIR="$(cd "${SCRIPT_DIR}/../../../.." && pwd)"
REPO_ROOT="$(cd "${DEPLOY_DIR}/.." && pwd)"
ENV_FILE="${DEPLOY_DIR}/.env"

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

"${SSH[@]}" "$REMOTE" bash -s -- "$@" <<'EOF'
set -euo pipefail

CLUSTER_DIR="${HOME}/cluster"
ENV_FILE="${CLUSTER_DIR}/.env"
COMPOSE_FILE="${CLUSTER_DIR}/compose.ghcr.unified.yaml"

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
require_env NODE_APP_VERSION_TAG_GHCR
require_env TM_RS_IMAGE

FAUCET_PROFILE=()
ANALYTICS_PROFILE=()

for arg in "$@"; do
  case "$arg" in
    --with-faucet)
      require_env FAUCET_VERSION_TAG
      WALLET="${CLUSTER_DIR}/faucet/wallets.json"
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
  # Bash 3.2 + set -u treats an empty "${arr[@]}" as unbound.
  # stdin is the remote script. Compose must not read it, or `up` never runs.
  docker compose -f "$COMPOSE_FILE" --env-file "$ENV_FILE" \
    ${FAUCET_PROFILE[@]+"${FAUCET_PROFILE[@]}"} \
    ${ANALYTICS_PROFILE[@]+"${ANALYTICS_PROFILE[@]}"} \
    "$@" </dev/null
}

echo "Starting 4-node compose on ${HOSTNAME} without history using ghcr.io/eldnetwork/eld-chain:${NODE_APP_VERSION_TAG_GHCR} and ${TM_RS_IMAGE}"
if [[ ${#ANALYTICS_PROFILE[@]} -gt 0 ]]; then
  echo "Analytics image ghcr.io/eldnetwork/eld-analytics:${ANALYTICS_TAG_GHCR}"
fi
compose down --volumes --remove-orphans

for i in 1 2 3 4; do
  echo "eld-tendermint unsafe-reset-all on tendermint-${i}"
  compose run --rm --no-deps "tendermint-${i}" \
    eld-tendermint unsafe-reset-all --home /tendermint-rs/.tendermint
  # A fresh volume is root-owned. The tendermint image runs as uid 1000 and does not seed /app/data.
  compose run --rm --no-deps --user root --entrypoint chown "tendermint-${i}" \
    1000:1000 /app/data
done

compose up -d

echo "Started 4-node rust-Tendermint compose on ${HOSTNAME} with fresh state (history wiped)."
EOF
