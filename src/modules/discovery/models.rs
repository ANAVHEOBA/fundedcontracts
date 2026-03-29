use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryRequest {
    pub year: i32,
    pub min_balance_eth: f64,
    pub max_balance_eth: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryResult {
    pub total_found: usize,
    pub contracts_saved: usize,
    pub year: i32,
    pub min_balance: f64,
    pub max_balance: Option<f64>,
}
