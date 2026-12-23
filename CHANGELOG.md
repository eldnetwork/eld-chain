# Changelog

All notable changes to **eld-chain** (this workspace: `eld-cli`, `eld-faucet`, `eld-analytics`) are documented here. The node process is `eld-tendermint` in sibling `eld-tendermint-rs`. Off-chain HTTP helpers live in sibling `eld-app-client`; protocol types live in sibling `eld-app-common`.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Git tags, GHCR image tags, and `Cargo.toml` versions use the same number.
Crates are unpublished (`publish = false`).

## [Unreleased]

### Removed

- Vendored `abci-rs` and `tendermint-proto` 0.23.7, and the `[patch.crates-io]` lines that selected them. This workspace has no ABCI app; the client only needs the crates.io event types. The Eld ABCI patches stay in sibling `eld-tendermint-rs`.
- `node_app` (`eld-node`). The only node process is the unified `eld-tendermint` binary. App-state and consensus unit tests now live in sibling `eld-abci-app`. Compose runs that one process per node.

### Added

- `eld-cli chain summary` shows the current chain summary header from the node `summary` RPC. `view-summary` is the hidden alias.
- `eld-faucet` — HTTP server that signs test-fund transfers from a local wallet ([faucet/README.md](faucet/README.md)).
- `eld-cli` — command-line client over `ChainClient` ([cli/README.md](cli/README.md)).
- Grouped `eld-cli` commands (`wallet`, `account`, `tx`, `chain`, `namespace`, `pinboard`, `cado`). The old flat verbs stay as hidden aliases.
- `eld-cli` flags `--output text|json`, `--wallets`, and `--yes`.
- Tag `eld-cli-v*` (for example `eld-cli-v0.0.4`) builds `eld-cli` for Linux x86_64 and arm64, and for macOS arm64 and x86_64, and attaches the binaries to a draft GitHub Release. Publishing that draft is a manual step in the GitHub UI (`.github/workflows/cli.yml`).
- Tag `eld-analytics-v*` (for example `eld-analytics-v0.0.9`) publishes `ghcr.io/eldnetwork/eld-analytics` with that same tag (`.github/workflows/analytics-image.yml`).
- `eld-cli` asks for a node address the first time a command needs one, and for a faucet address only on `faucet`. `eld-cli config node` and `eld-cli config faucet` update those addresses later.
- `eld-cli reset` deletes the client config and wallet file after a warning. Without a terminal it requires `--yes`.

### Removed

- Dependabot (`.github/dependabot.yml`).
- `eld-common` (`common/`). Workspace crates depend on sibling `eld-app-common` directly (same public signatures as the former crate).
- `eld-client` (`client/`). Workspace crates depend on sibling `eld-app-client` directly (same public signatures as the former crate).

### Changed

- GitHub Actions checks out sibling `eld-tendermint-rs` at `v0.34.24-eld-tm-rs.28`, which includes `eld-app-common` and `eld-app-client`. The previous pin (`v0.34.24-eld-tm-rs.22`) did not have those crates, so CI failed while placing the checkout.
- Cluster start scripts that used to launch Tendermint plus a separate ABCI app now start only `eld-tendermint`, whether the image is built locally or pulled as `TM_RS_IMAGE`.
- `eld-node` builds the ABCI connections with `eld-abci-app`'s `build_abci_connections` and still listens on the ABCI port. Startup (persisted state, genesis account cache, shared app state) is unchanged.
- Default `RUST_LOG` / compose filters include `eld_abci_app=info` so indexer sync/prune worker logs stay visible after that code moved out of `eld-node`.
- `eld-node` `config` (`AppConfig`, `ConsensusConfig`, `NodeRuntimeConfig`, `StorageLimits`, `resolve_db_path`, loaders), `errors`, `node_identity`, `sys_disk`, `broadcast_log`, `api::pagination`, `storage` (minus pinboard prune/GC workers), `app_state` (minus unit tests; committed-head CADO lookup moved here from `api/cado`), `capacity`, `indexer` (`TransactionIndexer`, sync/prune threads, wire types), `abci_interface::{chain_tip, snapshot, info, mempool, content, consensus}` (Consensus connection + block methods + tx processors; unit tests stay local), and `ContentTempStorage` live in sibling `eld-abci-app` and are re-exported (same signatures). Indexer still starts via dedicated `std::thread::spawn` workers. Needs a tm-rs pin that includes Eld-patched `abci-rs` / `tendermint-proto` 0.23.7. Workspace `rocksdb` is `0.24` (`eld-node` + `eld-analytics`) to match.
- Content-channel blob cap in `eld-node` uses `eld_tendermint_proto::constants::MAX_BLOB_BYTES` instead of a local `1024 * 1024` duplicate. Needs a sibling `eld-tendermint-rs` that exports that const (bump the checkout pin after that lands).
- `ProtocolConstants::local_dev` and consensus tests use `eld_tendermint_proto::constants::BLOCKS_PER_EPOCH`. Callers path-dep sibling `eld-app-common` / proto (faucet/analytics images need the `eld_tm` build context).
- Node app GHCR images bake `ELD_APP_VERSION` from the publishing git tag (`eld-app-v*.*.*`) so `abci_info` reports that tag without a separate env var.
- Bump `serde_json` to `1.0.157` for RustSec advisories on `1.0.151`.
- Bump `serde`, `serde_derive`, and `serde_core` to `1.0.230`.
- `eld-faucet` signs with the built-in fee schedule. It reads `config/faucet_config.json` for `node_host` and `chain_id`, binds `0.0.0.0:8080`, uses Tendermint port `26657`, and serves `/health` and `/faucet/request`.
- `eld-cli faucet` is a top-level command (was `tx faucet`). The argument is a hex address or a local wallet name.
- `eld-cli` no longer has a `completions` command.
- `eld-cli pinboard list-wallet` is now `pinboard list-by-address`. The argument is a wallet address. The hidden alias `pinboard-list-by-wallet` is unchanged.
- `eld-cli` no longer reads `config/consensus_config.json`. Fees used when signing are the built-in defaults. `chain_id` lives in `eld-cli-config.json`.
- `eld-cli` stores config and wallets in the user directories (XDG on Linux, `~/Library/Application Support/eld` on macOS). `--home` is gone. `--cli-config` and `--wallets` still override those paths.
- `eld-analytics` allows any browser origin (`Access-Control-Allow-Origin: *`).
- `eld-cli` is version `0.0.4`. `eld-faucet` is version `0.0.3`. `eld-node` is version `0.0.42`. `eld-analytics` is version `0.0.9`. The other crates stay `0.0.1`.
- Node app GHCR images publish from git tags `eld-app-v*.*.*` (for example `eld-app-v0.0.42`).
- `Coin` no longer implements SCALE. Amounts stay on serde (JSON decimal strings and bincode). `eld-common` warns on missing docs for `Address`, `Tx`, `Wallet`, the typed IDs, and `EldError`.

### Fixed

- `zstd` is 0.14.3, which drops the vulnerable 0.13 line. `eld-faucet` uses `actix-web` 4.17 so its compression dependency is that same `zstd`.
- `eld-cli` query commands no longer open the wallet file. `chain validators` and the other reads work when `wallets.json` is missing. The file is opened only when a command signs.

## [0.0.1] - 2026-09-26

First tagged workspace release. Image: `ghcr.io/eldnetwork/eld-chain:v0.0.1`.
This is experimental: protocol constants are local-dev values, not mainnet economics.

### Added

- Workspace crates:
  - `eld-common` — protocol types, validation, `Wallet`, CADO, capacity proofs, pinboard/namespaces (later moved to sibling `eld-app-common`; this crate was removed).
  - `eld-client` — Tendermint RPC, app REST, faucet, `ChainClient`, CWD config, wallet files (later moved to sibling `eld-app-client`; this crate was removed).
  - `eld-node` — Tendermint ABCI application (RocksDB, libp2p, Axum REST).
- Local Docker Compose: single-node and 4-node stacks under `deploy/docker/local/`, plus start/stop scripts.
- GHCR multi-arch release image (`linux/amd64`, `linux/arm64`) via `.github/workflows/eld-app-image.yml` on `v*.*.*` tags.
- Single-node Compose that pulls `ghcr.io/eldnetwork/eld-chain` and `ghcr.io/eldnetwork/eld-tendermint`.
- CI gate (`./deploy/scripts/ci.sh` and GitHub Actions): fmt, Clippy (warnings as errors), build, test, `cargo audit`, `cargo deny`, gitleaks.
- Dependabot, `CODEOWNERS`, issue/PR templates, `SECURITY.md`.
- Protocol constants loaded from genesis and reloaded from DB on node restart.

### Changed

- GHCR release tags are semver only (no digest suffix on the published tag).
- Compose and deploy scripts read image tags from an env file (no leading spaces so Compose can parse them).
- EC2 deploy workflow and related scripts added under `deploy/`.

### Fixed

- EC2 release env file written without leading spaces so Compose can read image tags.

### Security

- Report consensus, transaction, wallet, or capacity-proof issues via [GitHub Security Advisories](SECURITY.md), not public issues.
- Wallet files are unencrypted Ed25519 keys; do not commit `wallets.json`.

[Unreleased]: https://github.com/eldnetwork/eld-chain/compare/v0.0.1...HEAD
[0.0.1]: https://github.com/eldnetwork/eld-chain/releases/tag/v0.0.1