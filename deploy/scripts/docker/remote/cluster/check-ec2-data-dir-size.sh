#!/usr/bin/env bash
# Print disk usage of Eld node data directories on the EC2 host.
# Host, user, key, and port come from deploy/.env.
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

: "${EC2_HOST:?EC2_HOST is not set in $ENV_FILE}"
: "${EC2_USER:?EC2_USER is not set in $ENV_FILE}"
: "${EC2_SSH_KEY_FILE:?EC2_SSH_KEY_FILE is not set in $ENV_FILE}"
: "${EC2_SSH_PORT:?EC2_SSH_PORT is not set in $ENV_FILE}"

if [[ "$EC2_SSH_KEY_FILE" != /* ]]; then
  EC2_SSH_KEY_FILE="${REPO_ROOT}/${EC2_SSH_KEY_FILE}"
fi

if [[ ! -f "$EC2_SSH_KEY_FILE" ]]; then
  echo "missing SSH key file: $EC2_SSH_KEY_FILE" >&2
  exit 1
fi

REMOTE_CMD='
set -euo pipefail

echo "Eld node data directory sizes"
echo "============================="
echo

for i in 1 2 3 4; do
  echo "=== Node $i (container: tendermint-${i}) ==="

  # Tendermint data
  echo -n "  tendermint data total:  "
  docker exec "tendermint-${i}" du -sh /tendermint-rs/.tendermint/data 2>/dev/null || echo "n/a"

  echo -n "    blockstore:           "
  docker exec "tendermint-${i}" du -sh /tendermint-rs/.tendermint/data/blockstore 2>/dev/null || echo "n/a"

  echo -n "    state:                "
  docker exec "tendermint-${i}" du -sh /tendermint-rs/.tendermint/data/state 2>/dev/null || echo "n/a"

  echo -n "    tx_index.db:          "
  docker exec "tendermint-${i}" du -sh /tendermint-rs/.tendermint/data/tx_index.db 2>/dev/null || echo "n/a"

  echo -n "    evidence.db:          "
  docker exec "tendermint-${i}" du -sh /tendermint-rs/.tendermint/data/evidence.db 2>/dev/null || echo "n/a"

  echo -n "    cs.wal:               "
  docker exec "tendermint-${i}" du -sh /tendermint-rs/.tendermint/data/cs.wal 2>/dev/null || echo "n/a"

  # App data (mounted inside the same container)
  echo -n "  app data total:         "
  docker exec "tendermint-${i}" du -sh /app/data 2>/dev/null || echo "n/a"

  echo -n "    rocksdb:              "
  docker exec "tendermint-${i}" du -sh /app/data/rocksdb 2>/dev/null || echo "n/a"

  # Optional: show top-level contents if rocksdb path is wrong
  echo -n "    /app/data contents:   "
  docker exec "tendermint-${i}" sh -c "ls -1 /app/data 2>/dev/null | tr \"\\n\" \" \" " 2>/dev/null || echo "n/a"

  echo
done

echo "Done."
'

exec ssh -i "$EC2_SSH_KEY_FILE" -p "$EC2_SSH_PORT" -o StrictHostKeyChecking=accept-new \
  "${EC2_USER}@${EC2_HOST}" \
  "$REMOTE_CMD"