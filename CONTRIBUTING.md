# Contributing

This repo is the Eld workspace: the CLI (`eld-cli` in `cli/`), the faucet (`eld-faucet` in `faucet/`), and analytics. The node process is `eld-tendermint` in sibling [`eld-tendermint-rs`](https://github.com/eldnetwork/eld-tendermint-rs). Off-chain HTTP helpers live in sibling [`eld-app-client`](https://github.com/eldnetwork/eld-tendermint-rs/tree/main/crates/app-client); protocol types live in sibling [`eld-app-common`](https://github.com/eldnetwork/eld-tendermint-rs/tree/main/crates/app-common). Crates are not on crates.io yet (`publish = false`).

## Pull requests

- Keep PRs focused. Prefer one concern per PR.
- Run `./deploy/scripts/ci.sh` before opening a PR.
- Update [CHANGELOG.md](CHANGELOG.md) under `[Unreleased]` when behavior or docs that operators/clients rely on change.
- Do not commit wallets, `p2p_keypair.json`, or other secrets.

## Layout

| Directory | Package | Role |
|---|---|---|
| `cli/` | `eld-cli` | Command-line client |
| `faucet/` | `eld-faucet` | Dev faucet HTTP server |
| `analytics/` | `eld-analytics` | Disk / RPC metrics helper |

Sibling libraries: `eld-app-client`, `eld-app-common`, and the node (`eld-tendermint`, `eld-abci-app`). Package names are hyphenated; library imports use underscores (`eld_app_client`, `eld_app_common`). `eld-cli`, `eld-faucet`, and `eld-analytics` are binary-only.

Each crate directory includes `LICENSE`, `README.md`, and `NOTICE` where third-party code needs it. Hex/ID rules live in the sibling [`eld-app-common` README](https://github.com/eldnetwork/eld-tendermint-rs/blob/main/crates/app-common/README.md#id-and-hex-conventions).

## Docs to update with code

When changing public API or wire behavior, update the relevant crate README and, if IDs or hex rules change, the [`eld-app-common` README](https://github.com/eldnetwork/eld-tendermint-rs/blob/main/crates/app-common/README.md#id-and-hex-conventions). Local cluster setup is documented in [deploy/README.md](deploy/README.md).
