use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Contract {
    pub id: i32,
    pub address: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub balance: Decimal,
    #[serde(with = "rust_decimal::serde::str_option")]
    pub balance_usd: Option<Decimal>,
    pub created_at: DateTime<Utc>,
    pub first_seen: DateTime<Utc>,
    pub last_updated: DateTime<Utc>,
    pub transaction_count: i32,
    pub is_verified: bool,
    pub contract_name: Option<String>,
    pub compiler_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewContract {
    pub address: String,
    pub balance: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateContract {
    pub balance: String,
    pub transaction_count: Option<i32>,
    pub is_verified: Option<bool>,
    pub contract_name: Option<String>,
}
