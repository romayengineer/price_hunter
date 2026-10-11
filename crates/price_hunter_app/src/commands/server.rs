//! Matrix server command: serves the product × provider price matrix for
//! the local UI.

use crate::infra;

/// Serves the product × provider price matrix on http://127.0.0.1:8091 and
/// keeps running until interrupted.
pub async fn matrix_server() -> anyhow::Result<()> {
    let (store, _pb) = infra::connect()?;
    price_hunter_server::serve(store).await
}
