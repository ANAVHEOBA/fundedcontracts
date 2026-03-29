use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;

use super::schema::{ContractsQuery, ContractsResponse, ContractResponse};

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub contract_repo: Arc<crate::modules::contracts::ContractRepository>,
    pub analytics_repo: Arc<crate::modules::analytics::AnalyticsRepository>,
    pub demo_discovery: Arc<crate::modules::discovery::DemoDiscoveryService>,
}

/// GET /contracts - List contracts with filters
pub async fn get_contracts(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ContractsQuery>,
) -> Result<Json<ContractsResponse>, (StatusCode, String)> {
    let limit = params.limit.unwrap_or(100).min(1000);
    let offset = params.offset.unwrap_or(0);
    
    let min_balance_wei = params.min_balance.map(|eth| {
        let wei = (eth * 1e18) as u128;
        wei.to_string()
    });
    
    let max_balance_wei = params.max_balance.map(|eth| {
        let wei = (eth * 1e18) as u128;
        wei.to_string()
    });
    
    let total = state
        .contract_repo
        .count_with_filters(
            min_balance_wei.as_deref(),
            max_balance_wei.as_deref(),
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let contracts = state
        .contract_repo
        .get_with_filters(
            min_balance_wei.as_deref(),
            max_balance_wei.as_deref(),
            limit,
            offset,
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let contract_responses: Vec<ContractResponse> = contracts
        .into_iter()
        .map(ContractResponse::from)
        .collect();
    
    Ok(Json(ContractsResponse {
        total,
        contracts: contract_responses,
    }))
}

/// GET /contracts/:address - Get specific contract
pub async fn get_contract_by_address(
    State(state): State<Arc<AppState>>,
    Path(address): Path<String>,
) -> Result<Json<ContractResponse>, (StatusCode, String)> {
    let contract = state
        .contract_repo
        .get_by_address(&address)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Contract not found".to_string()))?;
    
    Ok(Json(ContractResponse::from(contract)))
}
