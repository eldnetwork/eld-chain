# Eld chain

![Rust](https://img.shields.io/badge/rust-1.88.0-orange?logo=rust)
![Linux](https://img.shields.io/badge/platform-Linux-black?logo=linux)
![macOS](https://img.shields.io/badge/platform-macOS-black?logo=apple)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![CI](https://github.com/eldnetwork/eld-chain/actions/workflows/ci.yml/badge.svg)](https://github.com/eldnetwork/eld-chain/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/eldnetwork/eld-chain)](https://github.com/eldnetwork/eld-chain/releases/latest)
[![Stars](https://img.shields.io/github/stars/eldnetwork/eld-chain)](https://github.com/eldnetwork/eld-chain/stargazers)

Eld is an L1 for ephemeral, content-addressed storage: data is accessed by content-address key, kept only for a TTL, then expires by protocol.

This repository is the chain implementation — off-chain client (eld-client), the command-line client (eld-cli), and the Tendermint ABCI node (eld-node). Protocol types live in sibling [`eld-app-common`](https://github.com/eldnetwork/eld-tendermint-rs/tree/main/crates/app-common). It is not the website, docs site, or explorer.

| Want | Go here |
| --- | --- |
| Protocol narrative, CLI, capacity providers | [docs.eld.network](https://docs.eld.network) |
| Marketing / product overview | [www.eld.network](https://www.eld.network) |
| Live chain UI | [explorer.eld.network](https://explorer.eld.network) |
| This codebase (node, client, types) | this repo |

Testnet is live; crate versions here are unpublished (publish = false) and protocol constants are local-dev values, not mainnet economics.

## Quick start

**Build and test the workspace**:

### Configure nodes

To run a local node (Docker Compose). 

Set env vars:
```
cp deploy/.env.example deploy/.env   # set image tags
```
Next, create local wallets + Tendermint/P2P keys (gitignored). See `deploy/README.md`.

### Run nodes
Using published images, single tendermint + node-app pair, fresh genesis
```
./deploy/scripts/docker/local/single/single-start-without-history.ghcr.sh
```

eld-app-1 is then on `REST 9001` and Tendermint-1 `RPC 26657`. 
Stop with `./deploy/scripts/docker/local/single/single-stop.sh`. 

To build images locally or run the 4-node cluster, use the scripts mentioned in `deploy/README.md`.

### Talk to a local node

With that node up, talk to it with [`eld-cli`](cli/README.md):

```sh
cargo run -p eld-cli -- wallet create my-wallet
cargo run -p eld-cli -- faucet 0xYourAddress
cargo run -p eld-cli -- account get 0xYourAddress
```

The first command that needs a node asks for the node address and writes `eld-cli-config.json` under the user config directory (`~/.config/eld` on Linux, `~/Library/Application Support/eld` on macOS). `wallet create` writes `wallets.json` under the user data directory on Linux and under Application Support on macOS.

`wallet create` prints the address to pass to `faucet` and `account get`. `faucet` also accepts the wallet name. Flags, aliases, and exit codes are in [cli/README.md](cli/README.md).


## This repository

Off-chain client helpers (`eld-client`), the command-line client (`eld-cli`), and the ABCI node application (`eld-node`) for the Eld blockchain. Protocol types live in sibling `eld-app-common`.

Library crates ship `LICENSE`, `README.md`, `NOTICE`, and (where relevant) `CHANGELOG.md` and `TYPE_DESIGN.md` so a future crates.io/docs.rs package is self-contained. Crates here are not published yet (`publish = false`).

## Crates

| Directory | Package | Role |
|---|---|---|
| [`client/`](client/README.md) | `eld-client` | Tendermint RPC, app REST, faucet HTTP, `ChainClient`, CWD config, wallet files |
| [`cli/`](cli/README.md) | `eld-cli` | Command-line client over `ChainClient` |
| [`faucet/`](faucet/README.md) | `eld-faucet` | HTTP faucet that signs test-fund transfers from a local wallet |
| [`node_app/`](node_app/README.md) | `eld-node` | ABCI application (Tendermint, RocksDB, libp2p, Axum REST) |

Protocol types: sibling [`eld-app-common`](https://github.com/eldnetwork/eld-tendermint-rs/tree/main/crates/app-common) (`eld_app_common`). Library imports use underscores (`eld_client`, `eld_app_common`). `eld-cli`, `eld-faucet`, and `eld-node` are binary crates, not libraries.


## Architecture

[`eld-app-common`](https://github.com/eldnetwork/eld-tendermint-rs/tree/main/crates/app-common) (sibling `eld-tendermint-rs`) is the protocol library: addresses, coins, nonces, transactions and payloads, CADO paths, capacity-proof types (including on-disk `SlotAllocator`), pinboard and namespace types, signing `Wallet` identity, validation, constants, and errors.

[`eld-client`](client/README.md) is the off-chain process library. Wire HTTP, config, and `ChainClient` live in sibling [`eld-app-client`](https://github.com/eldnetwork/eld-tendermint-rs/tree/main/crates/app-client) and are re-exported here:

- `api::abci` — Tendermint RPC / ABCI (`AbciHttpApi`, queries, `broadcast_tx_commit`)
- `api::rest` — node app REST (`AppApi` plus pinboard/namespace JSON DTOs) and the dev faucet
- `config` / `endpoint` — CWD JSON (`ClientConfig`, `ClientSetup`) and URL resolution
- `facade` / `wallet_store_config` — `ChainClient` and `wallets.json` path helpers

Config loaders return `Result`; binaries can exit after they see an error.

[`eld-cli`](cli/README.md) is the command-line binary on top of `ChainClient`.

[`eld-faucet`](faucet/README.md) is the HTTP faucet binary. It signs transfers with `ChainClient` and a local wallet file.

[`eld-node`](node_app/README.md) is the ABCI application. Runtime data (`data/`, `tx_responses/`), wallets, and P2P key files are not shipped in git. Compose mounts them from [`deploy/docker/local/`](deploy/docker/local/).

**Supported runtimes: Docker Compose (single or 4-node). Bare-metal binary is not supported.**

Hex and ID conventions: [eld-app-common README](https://github.com/eldnetwork/eld-tendermint-rs/blob/main/crates/app-common/README.md#id-and-hex-conventions) (canonical; [TYPE_DESIGN.md](TYPE_DESIGN.md) points there).

## Encoding

v0 uses two codecs. This is the current client/node map, not a frozen spec.

| Codec | Edges |
|---|---|
| **serde_json** | Transaction body and Ed25519 signing (`serde_json` of the tx with an empty sig, then append `chain_id`). Mempool and block bytes are UTF-8 hex of that JSON. Same codec for Tendermint / app / faucet HTTP, CLI config, wallets, and on-disk slot maps. `Coin` amounts are decimal strings on this path. |
| **bincode** | CADO payload bytes (`Account`, staking accounts, `EpochRecord`, `NamespaceRecord`, CADO envelope). The node also uses bincode for GossipSub `SyncMsg` and persisted pinboard metadata. |

A later canonical transaction encoding would be a breaking change.

## Repository documentation

| File | Purpose |
|---|---|
| [CONTRIBUTING.md](CONTRIBUTING.md) | PR workflow, layout, CI |
| [CHANGELOG.md](CHANGELOG.md) | Workspace release notes (git tags / GHCR) |
| [SECURITY.md](SECURITY.md) | Vulnerability reporting, wallet hygiene |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Community standards |
| [deploy/README.md](deploy/README.md) | Local four-node Docker Compose and CI scripts |
| [eld-app-common hex/IDs](https://github.com/eldnetwork/eld-tendermint-rs/blob/main/crates/app-common/README.md#id-and-hex-conventions) | Hex and typed ID conventions |

## Setup

Rust 1.88.0 (see `rust-toolchain.toml`). Install [gitleaks](https://github.com/gitleaks/gitleaks), [cargo-audit](https://github.com/rustsec/rustsec) 0.22.2+, and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) (`brew install gitleaks cargo-audit cargo-deny` on macOS).

```sh
./deploy/scripts/ci.sh
```

That runs the same checks as GitHub Actions: `cargo fmt --check`, Clippy, build, test, `cargo audit`, `cargo deny`, and gitleaks. Rustc and Clippy warnings are treated as errors.

## Configuration

Binaries read endpoint and runtime settings from `config/config.json` (client fields are used by `eld-client`; the node also reads P2P, capacity, and indexer fields from the same file). See [`eld-app-client` config example](https://github.com/eldnetwork/eld-tendermint-rs/blob/main/crates/app-client/config/config.json.example) for client fields.

Wallet files (`wallets/wallets.json`) hold unencrypted Ed25519 private keys; do not commit them. Sample non-secret configs live under `deploy/docker/local/`; do not add `p2p_keypair.json` or `wallets.json`.

Protocol constants in `eld_app_common::constants::protocol` (minimum stake, validators per epoch, blocks per epoch, block reward) are local-dev values, not mainnet economics.

## Usage

Path-depend from another crate in your workspace:

```toml
eld-app-common = { path = "../eld-tendermint-rs/crates/app-common" }
eld_client = { path = "../client", package = "eld-client" }
```

Or depend on `eld-client` from this repository with git (types come from the sibling `eld-app-common` path pin):

```toml
eld_client = { git = "https://github.com/eldnetwork/eld-chain", package = "eld-client" }
```

```rust
use eld_app_common::Address;

let address = Address::parse_hex_str("0x1234567890abcdef1234567890abcdef12345678")?;
```

## License

MIT. Copyright Eld network.

`Coin` (in sibling `eld-app-common`) is adapted from IOHK rust-cardano (MIT) and Crypto.com (Apache-2.0). See [NOTICE](NOTICE), [eld-app-common NOTICE](https://github.com/eldnetwork/eld-tendermint-rs/blob/main/crates/app-common/NOTICE), and the file header.
