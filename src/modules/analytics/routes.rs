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
        .route("/api/analytics/top-funded", get(controller::get_top_funded))
        .route("/api/analytics/trends", get(controller::get_funding_trends))
        .route("/api/analytics/recently-funded", get(controller::get_recently_funded))
        .route("/api/analytics/funding-sources", get(controller::get_funding_sources))
        .route("/api/analytics/most-active", get(controller::get_most_active))
}
