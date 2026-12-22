#!/usr/bin/env bash
# Build eld-tendermint-rs:latest for compose-all-local.yaml and the local
# single compose. The image is the sibling ../eld-tendermint-rs Dockerfile.
#
# Usage:
#   ./deploy/scripts/docker/local/cluster/cluster-build-all-local.sh
#   ./deploy/scripts/docker/local/cluster/cluster-build-all-local.sh --no-cache
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"

LOCAL_TM_IMAGE="eld-tendermint-rs:latest"

NO_CACHE=()
if [[ "${1:-}" == "--no-cache" ]]; then
  NO_CACHE=(--no-cache)
  echo "Building without Docker layer cache"
elif [[ -n "${1:-}" ]]; then
  echo "Unknown argument: $1 (expected --no-cache or nothing)" >&2
  exit 1
fi

TM_RS_DIR="$(cd "${REPO_ROOT}/../eld-tendermint-rs" && pwd)"
if [[ ! -f "${TM_RS_DIR}/Dockerfile" ]]; then
  echo "Missing ${TM_RS_DIR}/Dockerfile" >&2
  exit 1
fi

echo "Building ${LOCAL_TM_IMAGE} from ${TM_RS_DIR}/Dockerfile"
DOCKER_BUILDKIT=1 docker build \
  ${NO_CACHE[@]+"${NO_CACHE[@]}"} \
  -f "${TM_RS_DIR}/Dockerfile" \
  -t "$LOCAL_TM_IMAGE" \
  "$TM_RS_DIR"

echo "Tagged ${LOCAL_TM_IMAGE}"
