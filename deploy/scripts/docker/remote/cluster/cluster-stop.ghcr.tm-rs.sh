#!/usr/bin/env bash
# Stop the EC2 4-node cluster.
# The node image is TM_RS_IMAGE. The ABCI app runs inside that process.
# Same command as cluster-stop-ghcr-unified.sh.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec "${SCRIPT_DIR}/cluster-stop-ghcr-unified.sh" "$@"
