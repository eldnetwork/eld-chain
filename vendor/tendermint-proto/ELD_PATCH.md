# Eld patch

Vendored from crates.io `tendermint-proto` 0.23.7 (Apache-2.0, Informal Systems).

Deltas from upstream:

1. `ResponseEndBlock.updated_frontier` (protobuf tag 4, `int64`).
   `0` means the frontier did not advance this block. Same type as Tendermint
   block height. Matches the Eld Tendermint node proto.
2. Drop unused `prelude` re-exports (`Box`, `alloc::vec` macro) so the crate builds
   under current rustc with the crate’s own `#![deny(warnings)]`.
3. `RequestContent` (request oneof tag 16) and `ResponseContent` (response oneof tag 17).
   `message` is the protobuf encoding of `tendermint.content.Message`. A refusal is
   `ResponseException`, same as the other ABCI calls.
4. `RequestRestoreAppState` (request oneof tag 17) and `ResponseRestoreAppState`
   (response oneof tag 18). Installs summary appstate during restore. Request fields:
   `height`, `app_hash`, `appstate`, `chain_id`. Response fields: `code`, `log`,
   `app_hash`.
