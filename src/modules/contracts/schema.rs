use serde::{Deserialize, Serialize};
use crate::utils::ethereum::wei_to_eth;
use super::model::Contract;

#[derive(Debug, Deserialize)]
pub struct ContractsQuery {
    pub min_balance: Option<f64>,
    pub max_balance: Option<f64>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct ContractsResponse {
    pub total: i64,
    pub contracts: Vec<ContractResponse>,
}

#[derive(Debug, Serialize)]
pub struct ContractResponse {
    pub address: String,
    pub balance_wei: String,
    pub balance_eth: f64,
    pub balance_usd: Option<String>,
    pub transaction_count: i32,
    pub created_at: String,
    pub last_updated: String,
    pub is_verified: bool,
    pub contract_name: Option<String>,
    pub compiler_version: Option<String>,
}

impl From<Contract> for ContractResponse {
    fn from(c: Contract) -> Self {
        let balance_wei = c.balance.to_string();
        let balance_eth = wei_to_eth(&balance_wei).unwrap_or(0.0);
        
        Self {
            address: c.address,
            balance_wei,
            balance_eth,
            balance_usd: c.balance_usd.map(|d| d.to_string()),
            transaction_count: c.transaction_count,
            created_at: c.created_at.to_rfc3339(),
            last_updated: c.last_updated.to_rfc3339(),
            is_verified: c.is_verified,
            contract_name: c.contract_name,
            compiler_version: c.compiler_version,
        }
    }
}
