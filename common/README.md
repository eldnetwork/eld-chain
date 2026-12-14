# eld-common

Thin facade over [`eld-app-common`](https://github.com/eldnetwork/eld-tendermint-rs/tree/main/crates/app-common) for the [Eld](https://github.com/eldnetwork/eld-chain) workspace.

Protocol types, transactions, CADO, capacity, validation, and wallet identity live in **`eld-app-common`** (sibling `eld-tendermint-rs` checkout). This crate re-exports that surface so existing `eld_common::…` imports keep working.

Also provides helpers that cannot live in `eld-app-common` yet:

- `to_timespec` — needs `tendermint::Time`
- `create_event_attribute` — adapts into `abci-rs` for the socket ABCI app

HTTP clients, config, and wallet file I/O live in [`eld-client`](../client/README.md). Experimental; not on crates.io (`publish = false`).

## Add to your project

From the same workspace:

```toml
eld_common = { path = "../common", package = "eld-common" }
```

Rust imports use the underscore crate name: `eld_common`.

## Quick start

```rust
use eld_common::Address;

fn main() -> Result<(), eld_common::error::EldError> {
    let address = Address::parse_hex_str("0x1234567890abcdef1234567890abcdef12345678")?;
    assert_eq!(address.hex().len(), 40);
    Ok(())
}
```

## Documentation

| File | Purpose |
|---|---|
| [eld-app-common README](https://github.com/eldnetwork/eld-tendermint-rs/blob/main/crates/app-common/README.md) | Modules, encoding, wallets |
| [TYPE_DESIGN.md](TYPE_DESIGN.md) | Hex and typed ID conventions |
| [CHANGELOG.md](../CHANGELOG.md) | Workspace release notes |
| [LICENSE](LICENSE) / [NOTICE](NOTICE) | MIT + third-party attribution |

## License

MIT. Copyright Eld network. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
