use anyhow::Result;
use std::sync::Arc;
use tracing::{info, warn};

use crate::services::blockchain::dune::DuneClient;
use crate::modules::contracts::{ContractRepository, NewContract};
use super::models::{DiscoveryRequest, DiscoveryResult};

pub struct DiscoveryService {
    dune_client: Arc<DuneClient>,
    contract_repo: Arc<ContractRepository>,
}

impl DiscoveryService {
    pub fn new(dune_client: Arc<DuneClient>, contract_repo: Arc<ContractRepository>) -> Self {
        Self {
            dune_client,
            contract_repo,
        }
    }
    
    /// Discover contracts by year and balance range using Dune
    pub async fn discover_by_year_and_balance(
        &self,
        request: DiscoveryRequest,
    ) -> Result<DiscoveryResult> {
        info!(
            "Starting discovery for year {} with balance range {}-{} ETH",
            request.year,
            request.min_balance_eth,
            request.max_balance_eth.unwrap_or(f64::MAX)
        );
        
        // Build Dune query parameters
        let max_balance = request.max_balance_eth.unwrap_or(1_000_000.0); // Default 1M ETH max
        
        let params = serde_json::json!({
            "query_parameters": {
                "year": request.year,
                "min_balance_eth": request.min_balance_eth,
                "max_balance_eth": max_balance
            }
        });
        
        // Execute Dune query (replace with your actual query ID)
        // You need to create this query on Dune first and get the ID
        let query_id = std::env::var("DUNE_DISCOVERY_QUERY_ID")
            .unwrap_or_else(|_| "0".to_string())
            .parse::<u64>()?;
        
        if query_id == 0 {
            return Err(anyhow::anyhow!(
                "DUNE_DISCOVERY_QUERY_ID not set in environment. Please create a Dune query first."
            ));
        }
        
        info!("Executing Dune query ID: {}", query_id);
        
        // Execute query with parameters
        let results = self
            .dune_client
            .execute_query_with_params(query_id, params)
            .await?;
        
        // Poll for results (wait up to 5 minutes)
        let execution_id = results.execution_id;
        info!("Query executing... ID: {}", execution_id);
        
        let query_results = self
            .dune_client
            .get_results(&execution_id)
            .await?;
        
        let total_found = query_results.result.metadata.row_count;
        info!("Found {} contracts matching criteria", total_found);
        
        // Process and save contracts
        let mut contracts_saved = 0;
        
        for row in query_results.result.rows {
            // Extract contract data from Dune result
            let address = row["address"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing address field"))?
                .to_string();
            
            let balance_eth = row["balance_eth"]
                .as_f64()
                .ok_or_else(|| anyhow::anyhow!("Missing balance_eth field"))?;
            
            // Convert ETH to Wei for storage
            let balance_wei = ((balance_eth * 1e18) as u128).to_string();
            
            let created_at = if let Some(timestamp) = row.get("created_at") {
                if let Some(ts_str) = timestamp.as_str() {
                    chrono::DateTime::parse_from_rfc3339(ts_str)
                        .map(|dt| dt.with_timezone(&chrono::Utc))
                        .unwrap_or_else(|_| chrono::Utc::now())
                } else {
                    chrono::Utc::now()
                }
            } else {
                chrono::Utc::now()
            };
            
            // Create new contract
            let new_contract = NewContract {
                address: address.to_lowercase(),
                balance: balance_wei,
                created_at,
            };
            
            // Save to database (upsert - update if exists)
            match self.contract_repo.insert(&new_contract).await {
                Ok(_) => {
                    contracts_saved += 1;
                    if contracts_saved % 100 == 0 {
                        info!("Saved {} contracts so far...", contracts_saved);
                    }
                }
                Err(e) => {
                    warn!("Failed to save contract {}: {}", address, e);
                }
            }
        }
        
        info!(
            "Discovery complete! Saved {}/{} contracts",
            contracts_saved, total_found
        );
        
        Ok(DiscoveryResult {
            total_found,
            contracts_saved,
            year: request.year,
            min_balance: request.min_balance_eth,
            max_balance: request.max_balance_eth,
        })
    }
    
    /// Quick discovery for common use cases
    pub async fn discover_rich_contracts_by_year(&self, year: i32) -> Result<DiscoveryResult> {
        self.discover_by_year_and_balance(DiscoveryRequest {
            year,
            min_balance_eth: 100.0, // Contracts with > 100 ETH
            max_balance_eth: None,
        })
        .await
    }
}
