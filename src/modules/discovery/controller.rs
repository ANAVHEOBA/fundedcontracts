use axum::{
    extract::{Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    Json,
};
use std::sync::Arc;

use super::models::{DiscoveryRequest, DiscoveryResult};
use super::schema::{DiscoveryQuery, ExportQuery, DiscoveryStats};
use crate::modules::contracts::controller::AppState;

/// GET /api/discovery/demo - Demo discovery (no Dune API needed)
pub async fn discover_demo(
    State(state): State<Arc<AppState>>,
    Query(params): Query<DiscoveryQuery>,
) -> Result<Json<DiscoveryResult>, (StatusCode, String)> {
    let request = DiscoveryRequest {
        year: params.year,
        min_balance_eth: params.min_balance,
        max_balance_eth: params.max_balance,
    };
    
    let result = state
        .demo_discovery
        .discover_by_year_demo(request)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(result))
}

/// GET /api/discovery/export/csv - Export contracts to CSV
pub async fn export_contracts_csv(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ExportQuery>,
) -> Result<Response, (StatusCode, String)> {
    let limit = params.limit.unwrap_or(1000).min(10000);
    
    let min_balance_wei = params.min_balance.map(|eth| {
        let wei = (eth * 1e18) as u128;
        wei.to_string()
    });
    
    let max_balance_wei = params.max_balance.map(|eth| {
        let wei = (eth * 1e18) as u128;
        wei.to_string()
    });
    
    // Get contracts from database
    let contracts = state
        .contract_repo
        .get_with_filters(
            min_balance_wei.as_deref(),
            max_balance_wei.as_deref(),
            limit,
            0,
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    // Build CSV
    let mut csv = String::from("address,balance_wei,balance_eth,transaction_count,created_at,last_updated,is_verified,contract_name\n");
    
    for contract in contracts {
        let balance_wei = contract.balance.to_string();
        let balance_eth = balance_wei.parse::<f64>().unwrap_or(0.0) / 1e18;
        
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            contract.address,
            balance_wei,
            balance_eth,
            contract.transaction_count,
            contract.created_at.to_rfc3339(),
            contract.last_updated.to_rfc3339(),
            contract.is_verified,
            contract.contract_name.unwrap_or_else(|| "".to_string())
        ));
    }
    
    // Return CSV response
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"contracts.csv\""),
        ],
        csv,
    )
        .into_response())
}

/// GET /api/discovery/stats - Get discovery statistics
pub async fn get_discovery_stats(
    State(state): State<Arc<AppState>>,
) -> Result<Json<DiscoveryStats>, (StatusCode, String)> {
    // Get all contracts
    let contracts = state
        .contract_repo
        .get_with_filters(None, None, 100000, 0)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let total_contracts = contracts.len() as i64;
    
    let mut total_balance_wei: f64 = 0.0;
    let mut contracts_above_100 = 0;
    let mut contracts_above_1000 = 0;
    
    for contract in &contracts {
        let balance_wei = contract.balance.to_string().parse::<f64>().unwrap_or(0.0);
        let balance_eth = balance_wei / 1e18;
        
        total_balance_wei += balance_wei;
        
        if balance_eth >= 100.0 {
            contracts_above_100 += 1;
        }
        if balance_eth >= 1000.0 {
            contracts_above_1000 += 1;
        }
    }
    
    let total_balance_eth = total_balance_wei / 1e18;
    let avg_balance_eth = if total_contracts > 0 {
        total_balance_eth / total_contracts as f64
    } else {
        0.0
    };
    
    Ok(Json(DiscoveryStats {
        total_contracts,
        total_balance_eth,
        avg_balance_eth,
        contracts_above_100_eth: contracts_above_100,
        contracts_above_1000_eth: contracts_above_1000,
    }))
}
