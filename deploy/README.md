# deploy

CI scripts and Docker Compose for the unified node. Each node is one `eld-tendermint` process. The ABCI app runs inside that process.

## Layout

| Path | Purpose |
|---|---|
| [`scripts/ci.sh`](scripts/ci.sh) | Workspace CI gate (fmt, Clippy, build, test, cargo audit, cargo deny, gitleaks) — same as GitHub Actions |
| [`docker/Dockerfile.faucet`](docker/Dockerfile.faucet) | Faucet image |
| [`docker/local/cluster/`](docker/local/cluster/) | Four local nodes. Config is `nodes/N/tendermint` (Tendermint files plus `config.json` and `consensus_config.json`) |
| [`docker/local/single/`](docker/local/single/) | One local node. Own Tendermint config; wallets from the cluster directory |
| [`docker/remote/cluster/`](docker/remote/cluster/) | Four-node tree copied to `~/cluster` on EC2. [`compose.ghcr.unified.yaml`](docker/remote/cluster/compose.ghcr.unified.yaml) pulls `TM_RS_IMAGE` |
| [`.env.example`](.env.example) | Image tags and the snapshot query token |

Start and stop scripts live next to the stack they run.

## CI

From the repo root:

```sh
./deploy/scripts/ci.sh
```

Rustc and Clippy warnings are errors. Install [cargo-audit](https://github.com/rustsec/rustsec) 0.22.2+, [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) 0.20.2+, and [gitleaks](https://github.com/gitleaks/gitleaks). Policy lives in `deny.toml` and `.cargo/audit.toml`.

## Secrets (not committed)

Before the first local run, each node needs key material:

- `deploy/docker/local/cluster/wallets/wallets.json`
- `deploy/docker/local/cluster/nodes/N/tendermint/node_key.json` and `priv_validator_key.json` (N = 1..4)
- `deploy/docker/local/single/tendermint/node_key.json` and `priv_validator_key.json` for the single node

Create them locally. They are gitignored.

```sh
cp deploy/.env.example deploy/.env
```

Set `TM_RS_IMAGE` and `ELD_SNAPSHOT_QUERY_TOKEN`. Override the env file with `DEPLOY_ENV_FILE`.

## Local 4-node

The compose files are listed in [`docker/local/cluster/README.md`](docker/local/cluster/README.md). Each start script runs one `eld-tendermint` process per node. Stop any other cluster first (same container names and host ports).

Local image `eld-tendermint-rs:latest` (project `deploy-local`, not pulled):

```sh
./deploy/scripts/docker/local/cluster/cluster-build-all-local.sh
./deploy/scripts/docker/local/cluster/cluster-start-without-history-all-local.sh
./deploy/scripts/docker/local/cluster/cluster-start-with-history-all-local.sh
./deploy/scripts/docker/local/cluster/cluster-stop-all-local.sh
```

The same local image on project `deploy` (so older `deploy_*` volumes still attach). `--with-faucet` is optional. Stop leaves volumes in place:

```sh
./deploy/scripts/docker/local/cluster/cluster-start-without-history.sh
./deploy/scripts/docker/local/cluster/cluster-start-with-history.sh
./deploy/scripts/docker/local/cluster/cluster-stop.sh
```

Pulled image `TM_RS_IMAGE` on project `deploy`:

```sh
./deploy/scripts/docker/local/cluster/cluster-start-without-history.ghcr.sh
./deploy/scripts/docker/local/cluster/cluster-stop.sh
```

Pulled image `TM_RS_IMAGE` on project `deploy-tm-rs`. `--with-faucet` and `--with-analytics` are optional. The `.ghcr.tm-rs` analytics image is pulled. The `.tm-rs` analytics image is built locally:

```sh
./deploy/scripts/docker/local/cluster/cluster-start-without-history.ghcr.tm-rs.sh
./deploy/scripts/docker/local/cluster/cluster-stop.ghcr.tm-rs.sh
./deploy/scripts/docker/local/cluster/cluster-start-without-history.tm-rs.sh
./deploy/scripts/docker/local/cluster/cluster-stop.tm-rs.sh
```

`cluster-build-all-local.sh` accepts `--no-cache`. A start-without-history script wipes that compose project's volumes and runs `eld-tendermint unsafe-reset-all` before `up`.

`nodes/N/tendermint` is mounted at the Tendermint config path and at `/app/config`. Node 1 has `"indexer": true` in `config.json`. Nodes 2–4 leave the app indexer off, and their Tendermint `config.toml` sets `indexer = "null"`.

## Ports (host)

| Node | REST | P2P | RPC |
|------|------|-----|-----|
| 1 | 9001 | 26656 | 26657 |
| 2 | 9002 | 26666 | 26667 |
| 3 | 9003 | 26676 | 26677 |
| 4 | 9004 | 26686 | 26687 |

Inside the Compose network, each node's RPC still listens on `26657`.

## Local single node

`docker/local/single/compose.yaml` starts one `eld-tendermint-rs:latest` process, with the same host ports as cluster node 1. `./tendermint` holds that node's Tendermint config, `config.json`, and `consensus_config.json`. Wallets come from the cluster directory. Project name is `eld-single`.

```sh
./deploy/scripts/docker/local/cluster/cluster-build-all-local.sh
./deploy/scripts/docker/local/single/single-start-without-history.sh
./deploy/scripts/docker/local/single/single-start-with-history.sh
./deploy/scripts/docker/local/single/single-stop.sh
```

`compose.ghcr.yaml` is the same node with `TM_RS_IMAGE`:

```sh
./deploy/scripts/docker/local/single/single-start-without-history.ghcr.sh
```

## EC2

Copying the cluster to the host is in [`../deploy.md`](../deploy.md). The host compose file is `compose.ghcr.unified.yaml`.
