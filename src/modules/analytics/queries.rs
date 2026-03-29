use sqlx::{PgPool, Row};
use anyhow::Result;
use chrono::NaiveDate;

use super::models::{RecentlyFundedContract, FundingTrend, FundingSource, TopFundedContract};

pub struct AnalyticsRepository {
    pool: PgPool,
}

impl AnalyticsRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    /// Get recently funded contracts (last 24 hours)
    pub async fn get_recently_funded(&self, min_value_wei: &str) -> Result<Vec<RecentlyFundedContract>> {
        let rows = sqlx::query(
            r#"
            SELECT 
                c.address,
                c.balance,
                COUNT(t.id) as recent_tx_count,
                COALESCE(SUM(t.value), 0) as total_received_24h
            FROM contracts c
            JOIN transactions t ON c.address = t.to_address
            WHERE t.timestamp > NOW() - INTERVAL '24 hours'
            GROUP BY c.address, c.balance
            HAVING COALESCE(SUM(t.value), 0) > $1::numeric
            ORDER BY total_received_24h DESC
            "#
        )
        .bind(min_value_wei)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows.into_iter().map(|r| RecentlyFundedContract {
            address: r.get("address"),
            balance: r.get("balance"),
            recent_tx_count: r.get("recent_tx_count"),
            total_received_24h: r.get("total_received_24h"),
        }).collect())
    }
    
    /// Get funding trends over time
    pub async fn get_funding_trends(&self, days: i32) -> Result<Vec<FundingTrend>> {
        let rows = sqlx::query(
            r#"
            SELECT 
                DATE(timestamp) as date,
                COUNT(DISTINCT to_address) as contracts_funded,
                COALESCE(SUM(value), 0) as total_eth_received,
                COALESCE(AVG(value), 0) as avg_funding_amount
            FROM transactions
            WHERE value > 0 
              AND timestamp > NOW() - INTERVAL '1 day' * $1
            GROUP BY DATE(timestamp)
            ORDER BY date DESC
            "#
        )
        .bind(days)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows.into_iter().map(|r| FundingTrend {
            date: r.get::<NaiveDate, _>("date"),
            contracts_funded: r.get("contracts_funded"),
            total_eth_received: r.get("total_eth_received"),
            avg_funding_amount: r.get("avg_funding_amount"),
        }).collect())
    }
    
    /// Get contract funding sources
    pub async fn get_funding_sources(&self, min_balance_wei: &str) -> Result<Vec<FundingSource>> {
        let rows = sqlx::query(
            r#"
            SELECT 
                t.to_address as contract_address,
                t.from_address as funder_address,
                COUNT(*) as funding_count,
                SUM(t.value) as total_funded
            FROM transactions t
            WHERE t.to_address IN (
                SELECT address FROM contracts WHERE balance > $1::numeric
            )
            GROUP BY t.to_address, t.from_address
            HAVING SUM(t.value) > $1::numeric
            ORDER BY total_funded DESC
            "#
        )
        .bind(min_balance_wei)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows.into_iter().map(|r| FundingSource {
            contract_address: r.get("contract_address"),
            funder_address: r.get("funder_address"),
            funding_count: r.get("funding_count"),
            total_funded: r.get("total_funded"),
        }).collect())
    }
    
    /// Get top funded contracts from view
    pub async fn get_top_funded(&self, limit: i64) -> Result<Vec<TopFundedContract>> {
        let rows = sqlx::query(
            r#"
            SELECT 
                address,
                balance,
                balance_usd,
                transaction_count,
                created_at,
                age_days,
                last_updated
            FROM top_funded_contracts
            LIMIT $1
            "#
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows.into_iter().map(|r| TopFundedContract {
            address: r.get("address"),
            balance: r.get("balance"),
            balance_usd: r.get("balance_usd"),
            transaction_count: r.get("transaction_count"),
            created_at: r.get("created_at"),
            age_days: r.get("age_days"),
            last_updated: r.get("last_updated"),
        }).collect())
    }
}
