#!/usr/bin/env bash
# Start the EC2 4-node cluster from genesis.
# The node image is TM_RS_IMAGE. The ABCI app runs inside that process.
# Same command as cluster-start-without-history-ghcr-unified.sh.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec "${SCRIPT_DIR}/cluster-start-without-history-ghcr-unified.sh" "$@"
