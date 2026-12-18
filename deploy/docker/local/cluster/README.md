# Local 4-node cluster

Each compose file starts four `eld-tendermint` processes. The ABCI app runs inside that process. The files use the same container names (`tendermint-1` through `tendermint-4`) and the same host ports, so stop one stack before starting another.

`nodes/N/tendermint` is mounted as the Tendermint config and as `/app/config`. Wallets are `wallets/wallets.json`. Node 1 has `"indexer": true` in `config.json`. Nodes 2–4 leave the app indexer off, and their `config.toml` sets `indexer = "null"`.

Two files that share a Compose project name share chain data. `deploy` and `deploy-tm-rs` and `deploy-local` are three separate volume sets.

| Compose file | Node image | Volume project | Faucet | Analytics | Start |
|---|---|---|---|---|---|
| [`compose.yaml`](compose.yaml) | local `eld-tendermint-rs:latest`, never pulled | `deploy` | local `eld-faucet` tag, with `--with-faucet` | — | [`cluster-start-without-history.sh`](../../../scripts/docker/local/cluster/cluster-start-without-history.sh), [`cluster-start-with-history.sh`](../../../scripts/docker/local/cluster/cluster-start-with-history.sh) |
| [`compose.ghcr.yaml`](compose.ghcr.yaml) | `TM_RS_IMAGE` from `deploy/.env`, pulled | `deploy` | GHCR faucet image, with `--with-faucet` | — | [`cluster-start-without-history.ghcr.sh`](../../../scripts/docker/local/cluster/cluster-start-without-history.ghcr.sh) |
| [`compose.ghcr.tm-rs.yaml`](compose.ghcr.tm-rs.yaml) | `TM_RS_IMAGE`, pulled | `deploy-tm-rs` | GHCR faucet image | GHCR analytics image | [`cluster-start-without-history.ghcr.tm-rs.sh`](../../../scripts/docker/local/cluster/cluster-start-without-history.ghcr.tm-rs.sh) |
| [`compose.tm-rs.yaml`](compose.tm-rs.yaml) | `TM_RS_IMAGE`, pulled | `deploy-tm-rs` | GHCR faucet image | built from [`analytics/Dockerfile`](../../../../analytics/Dockerfile) | [`cluster-start-without-history.tm-rs.sh`](../../../scripts/docker/local/cluster/cluster-start-without-history.tm-rs.sh) |
| [`compose-all-local.yaml`](compose-all-local.yaml) | local `eld-tendermint-rs:latest`, never pulled | `deploy-local` | — | — | [`cluster-start-without-history-all-local.sh`](../../../scripts/docker/local/cluster/cluster-start-without-history-all-local.sh), [`cluster-start-with-history-all-local.sh`](../../../scripts/docker/local/cluster/cluster-start-with-history-all-local.sh) |

Build the local image with [`cluster-build-all-local.sh`](../../../scripts/docker/local/cluster/cluster-build-all-local.sh) (`--no-cache` is optional). A start-without-history script wipes that project's volumes and runs `eld-tendermint unsafe-reset-all` before `up`. A start-with-history script leaves the volumes in place.

| Volume project | Stop |
|---|---|
| `deploy` | [`cluster-stop.sh`](../../../scripts/docker/local/cluster/cluster-stop.sh) |
| `deploy-tm-rs` | [`cluster-stop.ghcr.tm-rs.sh`](../../../scripts/docker/local/cluster/cluster-stop.ghcr.tm-rs.sh) or [`cluster-stop.tm-rs.sh`](../../../scripts/docker/local/cluster/cluster-stop.tm-rs.sh) |
| `deploy-local` | [`cluster-stop-all-local.sh`](../../../scripts/docker/local/cluster/cluster-stop-all-local.sh) |

Stop leaves chain and Tendermint volumes in place. The `deploy-tm-rs` stop scripts delete the analytics volume.
