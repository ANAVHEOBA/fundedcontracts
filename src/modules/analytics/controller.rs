use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;

use super::schema::*;

// Re-use AppState from contracts controller
use crate::modules::contracts::controller::AppState;

/// GET /analytics/top-funded
pub async fn get_top_funded(
    State(state): State<Arc<AppState>>,
    Query(params): Query<LimitQuery>,
) -> Result<Json<Vec<super::models::TopFundedContract>>, (StatusCode, String)> {
    let limit = params.limit.unwrap_or(100).min(1000);
    
    let contracts = state
        .analytics_repo
        .get_top_funded(limit)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(contracts))
}

/// GET /analytics/trends
pub async fn get_funding_trends(
    State(state): State<Arc<AppState>>,
    Query(params): Query<DaysQuery>,
) -> Result<Json<Vec<super::models::FundingTrend>>, (StatusCode, String)> {
    let days = params.days.unwrap_or(30).min(365);
    
    let trends = state
        .analytics_repo
        .get_funding_trends(days)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(trends))
}

/// GET /analytics/recently-funded
pub async fn get_recently_funded(
    State(state): State<Arc<AppState>>,
    Query(params): Query<MinBalanceQuery>,
) -> Result<Json<Vec<super::models::RecentlyFundedContract>>, (StatusCode, String)> {
    let min_eth = params.min_balance.unwrap_or(1.0);
    let min_wei = ((min_eth * 1e18) as u128).to_string();
    
    let contracts = state
        .analytics_repo
        .get_recently_funded(&min_wei)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(contracts))
}

/// GET /analytics/funding-sources
pub async fn get_funding_sources(
    State(state): State<Arc<AppState>>,
    Query(params): Query<MinBalanceQuery>,
) -> Result<Json<Vec<super::models::FundingSource>>, (StatusCode, String)> {
    let min_eth = params.min_balance.unwrap_or(10.0);
    let min_wei = ((min_eth * 1e18) as u128).to_string();
    
    let sources = state
        .analytics_repo
        .get_funding_sources(&min_wei)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(sources))
}

/// GET /analytics/most-active
pub async fn get_most_active(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ActivityQuery>,
) -> Result<Json<Vec<crate::modules::contracts::ContractResponse>>, (StatusCode, String)> {
    let min_tx = params.min_transactions.unwrap_or(100);
    let limit = params.limit.unwrap_or(50).min(1000);
    
    let contracts = state
        .contract_repo
        .get_most_active(min_tx, limit)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let responses: Vec<_> = contracts
        .into_iter()
        .map(crate::modules::contracts::ContractResponse::from)
        .collect();
    
    Ok(Json(responses))
}
