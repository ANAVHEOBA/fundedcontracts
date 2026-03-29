use anyhow::Result;
use tracing::{info, warn, error};
use std::sync::Arc;

use crate::services::blockchain::dune::DuneClient;
use crate::modules::contracts::ContractService;
use crate::services::processors::Transformer;

pub struct BulkProcessor {
    dune_client: Arc<DuneClient>,
    contract_service: Arc<ContractService>,
    transformer: Transformer,
    min_balance_eth: f64,
}

impl BulkProcessor {
    pub fn new(
        dune_client: Arc<DuneClient>,
        contract_service: Arc<ContractService>,
        min_balance_eth: f64,
    ) -> Self {
        Self {
            dune_client,
            contract_service,
            transformer: Transformer::new(),
            min_balance_eth,
        }
    }
    
    /// Run bulk discovery from Dune
    pub async fn run_bulk_discovery(&self, query_id: u64) -> Result<usize> {
        info!("🔍 Starting bulk discovery from Dune (query_id: {})", query_id);
        
        // Execute Dune query and wait for results
        let results = self.dune_client.execute_and_wait(query_id, 300).await?;
        
        info!("📊 Received {} rows from Dune", results.result.metadata.row_count);
        
        let mut processed = 0;
        let mut saved = 0;
        
        // Process each contract
        for row in results.result.rows {
            processed += 1;
            
            // Extract address and balance from Dune result
            let address = match row.get("address").and_then(|v| v.as_str()) {
                Some(addr) => addr,
                None => {
                    warn!("Row {} missing address field", processed);
                    continue;
                }
            };
            
            let balance = match row.get("balance").and_then(|v| v.as_str()) {
                Some(bal) => bal,
                None => {
                    warn!("Row {} missing balance field", processed);
                    continue;
                }
            };
            
            // Transform and validate
            match self.transformer.enrich_contract_data(address, balance) {
                Ok((normalized_address, validated_balance, balance_eth)) => {
                    // Filter by minimum balance
                    if balance_eth < self.min_balance_eth {
                        continue;
                    }
                    
                    // Save to database
                    match self.contract_service.discover_contract(&normalized_address, &validated_balance).await {
                        Ok(_) => {
                            saved += 1;
                            if saved % 100 == 0 {
                                info!("💾 Saved {} contracts so far...", saved);
                            }
                        }
                        Err(e) => {
                            error!("Failed to save contract {}: {}", normalized_address, e);
                        }
                    }
                }
                Err(e) => {
                    warn!("Failed to transform contract data: {}", e);
                }
            }
        }
        
        info!("✅ Bulk discovery complete: processed {}, saved {}", processed, saved);
        Ok(saved)
    }
    
    /// Run daily bulk job
    pub async fn run_daily_job(&self, query_id: u64) -> Result<()> {
        info!("🌅 Starting daily bulk discovery job");
        
        match self.run_bulk_discovery(query_id).await {
            Ok(count) => {
                info!("✨ Daily job complete: discovered {} new contracts", count);
                Ok(())
            }
            Err(e) => {
                error!("❌ Daily job failed: {}", e);
                Err(e)
            }
        }
    }
}
