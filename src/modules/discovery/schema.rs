use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct DiscoveryQuery {
    pub year: i32,
    pub min_balance: f64,
    pub max_balance: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct ExportQuery {
    pub min_balance: Option<f64>,
    pub max_balance: Option<f64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct DiscoveryStats {
    pub total_contracts: i64,
    pub total_balance_eth: f64,
    pub avg_balance_eth: f64,
    pub contracts_above_100_eth: i64,
    pub contracts_above_1000_eth: i64,
}
