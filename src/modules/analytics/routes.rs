use axum::{
    routing::get,
    Router,
};
use std::sync::Arc;

use super::controller;
use crate::modules::contracts::controller::AppState;

pub fn routes(state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/analytics/top-funded", get(controller::get_top_funded))
        .route("/api/analytics/trends", get(controller::get_funding_trends))
        .route("/api/analytics/recently-funded", get(controller::get_recently_funded))
        .route("/api/analytics/funding-sources", get(controller::get_funding_sources))
        .route("/api/analytics/most-active", get(controller::get_most_active))
}
