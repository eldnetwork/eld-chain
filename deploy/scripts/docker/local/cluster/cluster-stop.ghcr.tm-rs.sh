#!/usr/bin/env bash
# Stop the 4-node stack (compose project deploy-tm-rs): Tendermint, faucet,
# and analytics containers, plus the compose network. Chain / Tendermint /
# faucet named volumes are left in place. The analytics-data volume is removed
# so the next --with-analytics start does not reuse an old CollectionRun store.
# Does not touch project `deploy` volumes. Does not pull images.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=deploy/scripts/_env.sh
source "${SCRIPT_DIR}/../../../_env.sh"
COMPOSE_FILE="$DEPLOY_DIR/docker/local/cluster/compose.ghcr.tm-rs.yaml"
require_env TM_RS_IMAGE

# Matches `name:` in compose.ghcr.tm-rs.yaml.
ANALYTICS_VOLUME="deploy-tm-rs_analytics-data"

echo "Stopping 4-node compose using ${TM_RS_IMAGE}"
docker compose -f "$COMPOSE_FILE" --env-file "$DEPLOY_ENV_FILE" \
  --profile faucet --profile analytics down --remove-orphans

if docker volume inspect "$ANALYTICS_VOLUME" >/dev/null 2>&1; then
  echo "Removing analytics volume ${ANALYTICS_VOLUME}"
  docker volume rm "$ANALYTICS_VOLUME"
else
  echo "No analytics volume ${ANALYTICS_VOLUME} to remove"
fi

echo "Stopped 4-node compose (chain volumes kept; analytics data deleted)."
