use sqlx::{PgPool, Row};
use anyhow::Result;
use tracing::info;

use super::model::{Contract, NewContract, UpdateContract};

pub struct ContractRepository {
    pool: PgPool,
}

impl ContractRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    /// Insert a new contract
    pub async fn insert(&self, contract: &NewContract) -> Result<Contract> {
        info!("Inserting contract: {}", contract.address);
        
        let row = sqlx::query(
            r#"
            INSERT INTO contracts (address, balance, created_at)
            VALUES ($1, $2::numeric, $3)
            ON CONFLICT (address) DO UPDATE
            SET balance = EXCLUDED.balance,
                last_updated = NOW()
            RETURNING id, address, balance, balance_usd, created_at, first_seen, 
                      last_updated, transaction_count, is_verified, contract_name, compiler_version
            "#
        )
        .bind(&contract.address)
        .bind(&contract.balance)
        .bind(contract.created_at)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(Contract {
            id: row.get("id"),
            address: row.get("address"),
            balance: row.get::<rust_decimal::Decimal, _>("balance"),
            balance_usd: row.get("balance_usd"),
            created_at: row.get("created_at"),
            first_seen: row.get("first_seen"),
            last_updated: row.get("last_updated"),
            transaction_count: row.get("transaction_count"),
            is_verified: row.get("is_verified"),
            contract_name: row.get("contract_name"),
            compiler_version: row.get("compiler_version"),
        })
    }
    
    /// Get contract by address
    pub async fn get_by_address(&self, address: &str) -> Result<Option<Contract>> {
        let row = sqlx::query(
            r#"
            SELECT id, address, balance, balance_usd, created_at, first_seen, 
                   last_updated, transaction_count, is_verified, contract_name, compiler_version
            FROM contracts
            WHERE address = $1
            "#
        )
        .bind(address)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(row.map(|r| Contract {
            id: r.get("id"),
            address: r.get("address"),
            balance: r.get::<rust_decimal::Decimal, _>("balance"),
            balance_usd: r.get("balance_usd"),
            created_at: r.get("created_at"),
            first_seen: r.get("first_seen"),
            last_updated: r.get("last_updated"),
            transaction_count: r.get("transaction_count"),
            is_verified: r.get("is_verified"),
            contract_name: r.get("contract_name"),
            compiler_version: r.get("compiler_version"),
        }))
    }
    
    /// Update contract
    pub async fn update(&self, address: &str, update: &UpdateContract) -> Result<Contract> {
        info!("Updating contract: {}", address);
        
        let row = sqlx::query(
            r#"
            UPDATE contracts
            SET balance = $2::numeric,
                transaction_count = COALESCE($3, transaction_count),
                is_verified = COALESCE($4, is_verified),
                contract_name = COALESCE($5, contract_name),
                last_updated = NOW()
            WHERE address = $1
            RETURNING id, address, balance, balance_usd, created_at, first_seen, 
                      last_updated, transaction_count, is_verified, contract_name, compiler_version
            "#
        )
        .bind(address)
        .bind(&update.balance)
        .bind(update.transaction_count)
        .bind(update.is_verified)
        .bind(&update.contract_name)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(Contract {
            id: row.get("id"),
            address: row.get("address"),
            balance: row.get::<rust_decimal::Decimal, _>("balance"),
            balance_usd: row.get("balance_usd"),
            created_at: row.get("created_at"),
            first_seen: row.get("first_seen"),
            last_updated: row.get("last_updated"),
            transaction_count: row.get("transaction_count"),
            is_verified: row.get("is_verified"),
            contract_name: row.get("contract_name"),
            compiler_version: row.get("compiler_version"),
        })
    }
    
    /// Get contracts above minimum balance
    pub async fn get_funded_contracts(&self, min_balance: &str, limit: i64) -> Result<Vec<Contract>> {
        let rows = sqlx::query(
            r#"
            SELECT id, address, balance, balance_usd, created_at, first_seen, 
                   last_updated, transaction_count, is_verified, contract_name, compiler_version
            FROM contracts
            WHERE balance::numeric > $1::numeric
            ORDER BY balance DESC
            LIMIT $2
            "#
        )
        .bind(min_balance)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows.into_iter().map(|r| Contract {
            id: r.get("id"),
            address: r.get("address"),
            balance: r.get::<rust_decimal::Decimal, _>("balance"),
            balance_usd: r.get("balance_usd"),
            created_at: r.get("created_at"),
            first_seen: r.get("first_seen"),
            last_updated: r.get("last_updated"),
            transaction_count: r.get("transaction_count"),
            is_verified: r.get("is_verified"),
            contract_name: r.get("contract_name"),
            compiler_version: r.get("compiler_version"),
        }).collect())
    }
    
    /// Get total contract count
    pub async fn count(&self) -> Result<i64> {
        let row = sqlx::query("SELECT COUNT(*) as count FROM contracts")
            .fetch_one(&self.pool)
            .await?;
        
        Ok(row.get("count"))
    }
    
    /// Delete contract
    pub async fn delete(&self, address: &str) -> Result<()> {
        sqlx::query("DELETE FROM contracts WHERE address = $1")
            .bind(address)
            .execute(&self.pool)
            .await?;
        
        Ok(())
    }
    
    /// Get most active contracts
    pub async fn get_most_active(&self, min_tx_count: i32, limit: i64) -> Result<Vec<Contract>> {
        let rows = sqlx::query(
            r#"
            SELECT id, address, balance, balance_usd, created_at, first_seen, 
                   last_updated, transaction_count, is_verified, contract_name, compiler_version
            FROM contracts
            WHERE transaction_count > $1
            ORDER BY transaction_count DESC
            LIMIT $2
            "#
        )
        .bind(min_tx_count)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows.into_iter().map(|r| Contract {
            id: r.get("id"),
            address: r.get("address"),
            balance: r.get::<rust_decimal::Decimal, _>("balance"),
            balance_usd: r.get("balance_usd"),
            created_at: r.get("created_at"),
            first_seen: r.get("first_seen"),
            last_updated: r.get("last_updated"),
            transaction_count: r.get("transaction_count"),
            is_verified: r.get("is_verified"),
            contract_name: r.get("contract_name"),
            compiler_version: r.get("compiler_version"),
        }).collect())
    }
    
    /// Get contracts with pagination and filters
    pub async fn get_with_filters(
        &self,
        min_balance: Option<&str>,
        max_balance: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Contract>> {
        // Build query dynamically based on filters
        let base_query = r#"
            SELECT id, address, balance, balance_usd, created_at, first_seen, 
                   last_updated, transaction_count, is_verified, contract_name, compiler_version
            FROM contracts
            WHERE 1=1
        "#;
        
        let mut conditions = Vec::new();
        let mut bind_values: Vec<String> = Vec::new();
        
        if let Some(min) = min_balance {
            conditions.push(format!(" AND balance::numeric >= ${}::numeric", bind_values.len() + 1));
            bind_values.push(min.to_string());
        }
        
        if let Some(max) = max_balance {
            conditions.push(format!(" AND balance::numeric <= ${}::numeric", bind_values.len() + 1));
            bind_values.push(max.to_string());
        }
        
        let limit_param = bind_values.len() + 1;
        let offset_param = bind_values.len() + 2;
        
        let query = format!(
            "{}{} ORDER BY balance DESC LIMIT ${} OFFSET ${}",
            base_query,
            conditions.join(""),
            limit_param,
            offset_param
        );
        
        let mut q = sqlx::query(&query);
        
        for value in bind_values {
            q = q.bind(value);
        }
        
        let rows = q.bind(limit).bind(offset).fetch_all(&self.pool).await?;
        
        Ok(rows.into_iter().map(|r| Contract {
            id: r.get("id"),
            address: r.get("address"),
            balance: r.get::<rust_decimal::Decimal, _>("balance"),
            balance_usd: r.get("balance_usd"),
            created_at: r.get("created_at"),
            first_seen: r.get("first_seen"),
            last_updated: r.get("last_updated"),
            transaction_count: r.get("transaction_count"),
            is_verified: r.get("is_verified"),
            contract_name: r.get("contract_name"),
            compiler_version: r.get("compiler_version"),
        }).collect())
    }
    
    /// Get total count with filters
    pub async fn count_with_filters(
        &self,
        min_balance: Option<&str>,
        max_balance: Option<&str>,
    ) -> Result<i64> {
        let base_query = "SELECT COUNT(*) as count FROM contracts WHERE 1=1";
        
        let mut conditions = Vec::new();
        let mut bind_values: Vec<String> = Vec::new();
        
        if let Some(min) = min_balance {
            conditions.push(format!(" AND balance::numeric >= ${}::numeric", bind_values.len() + 1));
            bind_values.push(min.to_string());
        }
        
        if let Some(max) = max_balance {
            conditions.push(format!(" AND balance::numeric <= ${}::numeric", bind_values.len() + 1));
            bind_values.push(max.to_string());
        }
        
        let query = format!("{}{}", base_query, conditions.join(""));
        
        let mut q = sqlx::query(&query);
        
        for value in bind_values {
            q = q.bind(value);
        }
        
        let row = q.fetch_one(&self.pool).await?;
        Ok(row.get("count"))
    }
}
