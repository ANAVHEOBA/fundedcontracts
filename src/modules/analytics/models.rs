use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, NaiveDate};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentlyFundedContract {
    pub address: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub balance: Decimal,
    pub recent_tx_count: i64,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_received_24h: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingTrend {
    pub date: NaiveDate,
    pub contracts_funded: i64,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_eth_received: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub avg_funding_amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingSource {
    pub contract_address: String,
    pub funder_address: String,
    pub funding_count: i64,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_funded: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopFundedContract {
    pub address: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub balance: Decimal,
    #[serde(with = "rust_decimal::serde::str_option")]
    pub balance_usd: Option<Decimal>,
    pub transaction_count: i32,
    pub created_at: DateTime<Utc>,
    #[serde(with = "rust_decimal::serde::str_option")]
    pub age_days: Option<Decimal>,
    pub last_updated: DateTime<Utc>,
}
