# deploy

Local development infrastructure for [`eld-chain`](../README.md): CI scripts, Docker Compose layouts, and per-node config mounts.

## Layout

| Path | Purpose |
|---|---|
| [`scripts/ci.sh`](scripts/ci.sh) | Workspace CI gate (fmt, Clippy, build, test, cargo audit, cargo deny, gitleaks) — same as GitHub Actions |
| [`docker/Dockerfile.app`](docker/Dockerfile.app), [`Dockerfile.eld-base`](docker/Dockerfile.eld-base) | Local `eld-app` image build |
| [`docker/Dockerfile.release`](docker/Dockerfile.release) | GHCR release image (`linux/amd64`, `linux/arm64`) |
| [`docker/local/cluster/`](docker/local/cluster/) | Four `eld-app` + four Tendermint pairs. Checked-in config is `nodes/N/{app,tendermint}` |
| [`docker/remote/cluster/`](docker/remote/cluster/) | Same tree copied to `~/cluster` on EC2. [`compose.ghcr.tm-rs.yaml`](docker/remote/cluster/compose.ghcr.tm-rs.yaml) pulls the GHCR app and rust-Tendermint images |
| [`docker/local/single/`](docker/local/single/) | One app + one Tendermint. Own one-validator Tendermint config; app files and keys from cluster node 1 |
| [`.env.example`](.env.example) | Template for image tags and external paths used by build scripts |

Image builds and CI stay in [`scripts/`](scripts/). Start and stop scripts live next to the stack they run: [`scripts/docker/local/cluster/`](scripts/docker/local/cluster/), [`scripts/docker/local/single/`](scripts/docker/local/single/), and [`scripts/docker/remote/cluster/`](scripts/docker/remote/cluster/). Supported runtime is Docker Compose (single node or 4-node).

## CI

From the repo root:

```sh
./deploy/scripts/ci.sh
```

Rustc and Clippy warnings are errors. Install [cargo-audit](https://github.com/rustsec/rustsec) 0.22.2+, [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) 0.20.2+, and [gitleaks](https://github.com/gitleaks/gitleaks). Policy lives in `deny.toml` and `.cargo/audit.toml`.

---

# Local 4-node Docker Compose

Four `eld-app` + four Tendermint pairs on one machine (`docker/local/cluster/compose.yaml`). The app image is built locally. That Compose file is the only checked-in copy of app and Tendermint config (`nodes/`).

ABCI listen ports differ per app (`26658`, `26668`, `26678`, `26688`). Do not collapse those onto one port.

## Prerequisites

- Docker Compose v2
- `deploy/.env` (gitignored). Copy the template once:

```sh
cp deploy/.env.example deploy/.env
```

Set `TENDERMINT_VERSION_TAG` and `NODE_APP_VERSION_TAG` in `.env`. Tags include the OS, for example `macos-0.0.16` and `macos-0.0.42` → images `eld-tendermint:macos-0.0.16` and `eld-app:macos-0.0.42`. Build and compose scripts read that file (override with `DEPLOY_ENV_FILE`).

## Secrets (not committed)

Before first run, each node needs local key material under `deploy/docker/local/cluster/`:

- `wallets/wallets.json`
- `nodes/N/app/p2p_keypair.json` (N = 1..4)
- `nodes/N/tendermint/node_key.json` and `priv_validator_key.json`

Create them locally. They are gitignored.

## Images

```sh
./deploy/scripts/build-docker-image-eld-node
# Force a full cargo rebuild (no Docker layer cache):
./deploy/scripts/build-docker-image-eld-node-no-cache
```

The node script is a two-stage flow: `Dockerfile.eld-base` compiles `eld-node` (`eld-base:<NODE_APP_VERSION_TAG>`), then `Dockerfile.app` is `FROM eld_base` and tags `eld-app:<NODE_APP_VERSION_TAG>`. Compose only runs the runtime image; the base image is a build cache, not a compose service.

## Publish

A tag matching `eld-app-v*.*.*` starts [`.github/workflows/eld-app-image.yml`](../.github/workflows/eld-app-image.yml). CI runs first. The image job then publishes `linux/amd64` and `linux/arm64` as one manifest:

`ghcr.io/eldnetwork/eld-chain:eld-app-v0.0.42`

```sh
git tag -a eld-app-v0.0.42 -m "eld-app v0.0.42"
git push origin eld-app-v0.0.42
```

`Dockerfile.release` is a release build (`cargo build --release --locked -p eld-node`). The local `eld-app` image stays a debug build from `Dockerfile.eld-base` and `Dockerfile.app`. The process working directory is `/app`, so the same config, wallet, and data mounts apply.

## Run

Start and stop scripts load `deploy/.env` (or `DEPLOY_ENV_FILE`) and pass it to Compose so `eld-app` / `eld-tendermint` tags match `NODE_APP_VERSION_TAG` and `TENDERMINT_VERSION_TAG`. They do not rebuild images.

To include the faucet in the compose service:
* Set `FAUCET_VERSION_TAG` in `.env`
* Add a wallet named `wallet-faucet-1` in `deploy/docker/local/cluster/faucet/wallets.
* Add `--with-faucet` to the cluster start script

For a local (non-GHCR) image, build from the repo root first:

```sh
DOCKER_BUILDKIT=1 docker build \
  --build-context "eld_tm=$(cd ../eld-tendermint-rs && pwd)" \
  -f deploy/docker/Dockerfile.faucet \
  -t "eld-faucet:${FAUCET_VERSION_TAG}" .
```

To start a cluster with existing data i.e. keeping chain and Tendermint volumes (restart containers only):

```sh
./deploy/scripts/docker/local/cluster/cluster-start-with-history.sh
// or
./deploy/scripts/docker/local/cluster/cluster-start-with-history.sh --with-faucet
```

To wipe volumes and start from genesis (fresh state):

```sh
./deploy/scripts/docker/local/cluster/cluster-start-without-history.sh
// or
./deploy/scripts/docker/local/cluster/cluster-start-without-history.sh --with-faucet
```
After the wipe this runs `tendermint unsafe_reset_all` on each Tendermint service so a new `data/priv_validator_state.json` exists before `up` is called:


To stop containers and the compose network (while keeping volumes):

```sh
./deploy/scripts/docker/local/cluster/cluster-stop.sh
```

This always stops the faucet if it is running. For the rust-Tendermint GHCR stack (`compose.ghcr.tm-rs.yaml`, project `deploy-tm-rs`):

```sh
./deploy/scripts/docker/local/cluster/cluster-start-without-history.ghcr.tm-rs.sh
./deploy/scripts/docker/local/cluster/cluster-start-without-history.ghcr.tm-rs.sh --with-faucet
./deploy/scripts/docker/local/cluster/cluster-start-without-history.ghcr.tm-rs.sh --with-analytics
./deploy/scripts/docker/local/cluster/cluster-start-without-history.ghcr.tm-rs.sh --with-faucet --with-analytics
./deploy/scripts/docker/local/cluster/cluster-stop.ghcr.tm-rs.sh
```

`--with-analytics` on the GHCR script pulls `ghcr.io/eldnetwork/eld-analytics:${ANALYTICS_TAG_GHCR}`. A tag `eld-analytics-v*` publishes that image. The local rust-Tendermint script still builds `eld-analytics:local`. First disk sample is after 3 minutes, then every 30 minutes. Stop always tears down faucet and analytics profiles if present, and deletes the `deploy-tm-rs_analytics-data` volume (chain / Tendermint volumes stay).

### Local app + GHCR rust-Tendermint

`compose.tm-rs.yaml` runs local `eld-app:${NODE_APP_VERSION_TAG}` with `${TM_RS_IMAGE}` from GHCR (same `deploy-tm-rs` project). Build the app image from this checkout first. Stop the Go-Tendermint `deploy` stack first (same container names and host ports).

```sh
./deploy/scripts/build-docker-image-eld-node
# or force a full cargo rebuild:
./deploy/scripts/build-docker-image-eld-node-no-cache
./deploy/scripts/docker/local/cluster/cluster-start-without-history.tm-rs.sh
# optional: --with-faucet and/or --with-analytics
./deploy/scripts/docker/local/cluster/cluster-stop.tm-rs.sh
```

### Local app + local rust-Tendermint

`compose-all-local.yaml` (project `deploy-local`) runs `eld-app:latest` and `eld-tendermint-rs:latest` built from this checkout and the sibling `../eld-tendermint-rs` checkout. It does not pull those images. Stop any other local cluster first (same container names and host ports). Volumes stay off `deploy` and `deploy-tm-rs`.

```sh
./deploy/scripts/docker/local/cluster/cluster-build-all-local.sh
./deploy/scripts/docker/local/cluster/cluster-start-without-history-all-local.sh
./deploy/scripts/docker/local/cluster/cluster-stop-all-local.sh
```

`cluster-build-all-local.sh` accepts `--no-cache`. The start script wipes `deploy-local` volumes and runs `eld-tendermint unsafe-reset-all` before `up`. Stop leaves those volumes in place.

## Ports (host)

| Pair | REST | ABCI | TM P2P | TM RPC |
|------|------|------|--------|--------|
| 1 | 9001 | 26658 | 26656 | 26657 |
| 2 | 9002 | 26668 | 26666 | 26667 |
| 3 | 9003 | 26678 | 26676 | 26677 |
| 4 | 9004 | 26688 | 26686 | 26687 |

Inside the Compose network, each Tendermint RPC still listens on `26657` (`TENDERMINT_RPC_URL=http://tendermint-N:26657`).

The Compose project name is `deploy`, so existing named volumes (`deploy_eld-data-*`, `deploy_tendermint-data-*`) still attach.

## Local single pair

`docker/local/single/compose.yaml` starts `eld-app-1` and `tendermint-1` only, with the same host ports as cluster node 1. App config and wallets come from cluster node 1. Tendermint uses `docker/local/single/tendermint/` (one validator, no peers). `node_key.json` and `priv_validator_key.json` in that directory are local copies of cluster node 1's keys, gitignored, so `unsafe_reset_all` can rewrite them. The four-node files under `docker/local/cluster/nodes/` are unchanged.

Same three actions as the cluster, against the single Compose project (`eld-single`). `single-start-without-history.sh` resets only `tendermint-1` and does not touch the 4-node volumes.

```sh
./deploy/scripts/docker/local/single/single-start-with-history.sh
./deploy/scripts/docker/local/single/single-start-without-history.sh
./deploy/scripts/docker/local/single/single-stop.sh
```

`docker/local/single/compose.ghcr.yaml` is the same pair with GHCR images (`ghcr.io/eldnetwork/eld-chain:eld-app-v0.0.42` and `ghcr.io/eldnetwork/eld-tendermint`). It still uses project `eld-single` and the cluster node 1 app mounts.

```sh
./deploy/scripts/docker/local/single/single-start-without-history.ghcr.sh
```

## EC2 release

A tag push publishes the GHCR image and does not deploy. Local image tags stay in `deploy/.env` and are not the EC2 tag. Copying the cluster to the host is in [`../deploy.md`](../deploy.md).
