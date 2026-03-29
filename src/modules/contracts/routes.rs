use axum::{
    routing::get,
    Router,
};
use std::sync::Arc;

use super::controller;
use crate::modules::contracts::controller::AppState;

pub fn routes(state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/contracts", get(controller::get_contracts))
        .route("/api/contracts/:address", get(controller::get_contract_by_address))
}
