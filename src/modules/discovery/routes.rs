use axum::{
    routing::get,
    Router,
};
use std::sync::Arc;

use super::controller;
use crate::modules::contracts::controller::AppState;

pub fn routes(_state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        // Demo discovery (simulates Dune without API)
        .route("/api/discovery/demo", get(controller::discover_demo))
        // Export contracts to CSV
        .route("/api/discovery/export/csv", get(controller::export_contracts_csv))
        // Get discovery status/stats
        .route("/api/discovery/stats", get(controller::get_discovery_stats))
}
