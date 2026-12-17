//! App HTTP server.
//!
//! The listener lives in `eld-abci-app`. `eld-node` keeps this module so
//! `runtime` still binds and serves the same routes.

pub(crate) use eld_abci_app::http_server::{bind_content_server, ContentServerBindContext};
