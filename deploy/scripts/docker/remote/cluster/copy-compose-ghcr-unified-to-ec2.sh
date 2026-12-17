#!/usr/bin/env bash
# Copy compose.ghcr.unified.yaml to ~/cluster on the EC2 host.
# SSH settings come from deploy/.env.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEPLOY_DIR="$(cd "${SCRIPT_DIR}/../../../.." && pwd)"
REPO_ROOT="$(cd "${DEPLOY_DIR}/.." && pwd)"
ENV_FILE="${DEPLOY_DIR}/.env"
COMPOSE_FILE="${DEPLOY_DIR}/docker/remote/cluster/compose.ghcr.unified.yaml"

if [[ ! -f "$ENV_FILE" ]]; then
  echo "missing env file: $ENV_FILE" >&2
  exit 1
fi
if [[ ! -f "$COMPOSE_FILE" ]]; then
  echo "missing compose file: $COMPOSE_FILE" >&2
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

"${SSH[@]}" "$REMOTE" "mkdir -p cluster"
scp -i "$EC2_SSH_KEY_FILE" -P "$EC2_SSH_PORT" -o StrictHostKeyChecking=accept-new \
  "$COMPOSE_FILE" "${REMOTE}:cluster/compose.ghcr.unified.yaml"

echo "Copied ${COMPOSE_FILE} to ${REMOTE}:cluster/compose.ghcr.unified.yaml"
