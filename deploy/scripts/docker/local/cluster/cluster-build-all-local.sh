#!/usr/bin/env bash
# Build local images for compose-all-local.yaml from the current checkouts:
#   eld-app:latest            this repo (debug eld-node, same Dockerfiles as the versioned app image)
#   eld-base:latest           compile stage for that app image
#   eld-tendermint-rs:latest  sibling ../eld-tendermint-rs (its Dockerfile, release binary)
#
# Usage:
#   ./deploy/scripts/docker/local/cluster/cluster-build-all-local.sh
#   ./deploy/scripts/docker/local/cluster/cluster-build-all-local.sh --no-cache
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"

ELD_BASE_DOCKERFILE="${ELD_BASE_DOCKERFILE:-${DEPLOY_DIR}/docker/Dockerfile.eld-base}"
ELD_APP_DOCKERFILE="${ELD_APP_DOCKERFILE:-${DEPLOY_DIR}/docker/Dockerfile.app}"
LOCAL_BASE_IMAGE="eld-base:latest"
LOCAL_APP_IMAGE="eld-app:latest"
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
if [[ ! -f "${TM_RS_DIR}/crates/proto/Cargo.toml" ]]; then
  echo "Missing ${TM_RS_DIR}/crates/proto/Cargo.toml" >&2
  echo "eld-node and this image build depend on the sibling eld-tendermint-rs checkout." >&2
  exit 1
fi
if [[ ! -f "${TM_RS_DIR}/Dockerfile" ]]; then
  echo "Missing ${TM_RS_DIR}/Dockerfile" >&2
  exit 1
fi

echo "Building compile image ${LOCAL_BASE_IMAGE} from ${ELD_BASE_DOCKERFILE}"
DOCKER_BUILDKIT=1 docker build \
  ${NO_CACHE[@]+"${NO_CACHE[@]}"} \
  --build-context "eld_tm=${TM_RS_DIR}" \
  -f "$ELD_BASE_DOCKERFILE" \
  -t "$LOCAL_BASE_IMAGE" \
  "$REPO_ROOT"

echo "Building runtime image ${LOCAL_APP_IMAGE} FROM ${LOCAL_BASE_IMAGE}"
DOCKER_BUILDKIT=1 docker build \
  ${NO_CACHE[@]+"${NO_CACHE[@]}"} \
  --build-context "eld_base=docker-image://${LOCAL_BASE_IMAGE}" \
  -f "$ELD_APP_DOCKERFILE" \
  -t "$LOCAL_APP_IMAGE" \
  "$REPO_ROOT"

echo "Building ${LOCAL_TM_IMAGE} from ${TM_RS_DIR}/Dockerfile"
DOCKER_BUILDKIT=1 docker build \
  ${NO_CACHE[@]+"${NO_CACHE[@]}"} \
  -f "${TM_RS_DIR}/Dockerfile" \
  -t "$LOCAL_TM_IMAGE" \
  "$TM_RS_DIR"

echo "Tagged ${LOCAL_BASE_IMAGE}, ${LOCAL_APP_IMAGE}, and ${LOCAL_TM_IMAGE}"
