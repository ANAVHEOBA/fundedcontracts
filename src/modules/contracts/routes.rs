use axum::{
    routing::get,
    Router,
};
use std::sync::Arc;

use super::controller;

pub fn routes<S>(state: Arc<S>) -> Router<Arc<S>>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/api/contracts", get(controller::get_contracts))
        .route("/api/contracts/:address", get(controller::get_contract_by_address))
}
