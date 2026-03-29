use anyhow::Result;
use tracing::{info, warn, error};
use std::sync::Arc;
use tokio::time::{sleep, Duration};

use crate::services::blockchain::etherscan::EtherscanClient;
use crate::modules::contracts::ContractService;
use crate::services::processors::Transformer;

pub struct LiveProcessor {
    etherscan_client: Arc<EtherscanClient>,
    contract_service: Arc<ContractService>,
    transformer: Transformer,
    update_interval_secs: u64,
}

impl LiveProcessor {
    pub fn new(
        etherscan_client: Arc<EtherscanClient>,
        contract_service: Arc<ContractService>,
        update_interval_secs: u64,
    ) -> Self {
        Self {
            etherscan_client,
            contract_service,
            transformer: Transformer::new(),
            update_interval_secs,
        }
    }
    
    /// Update balance for a single contract
    pub async fn update_contract_balance(&self, address: &str) -> Result<()> {
        // Fetch latest balance from Etherscan
        let balance_wei = self.etherscan_client.get_balance(address).await?;
        
        // Validate balance
        let validated_balance = self.transformer.validate_balance(&balance_wei)?;
        
        // Update in database
        self.contract_service.update_balance(address, &validated_balance).await?;
        
        Ok(())
    }
    
    /// Update balances for multiple contracts
    pub async fn update_contracts(&self, addresses: Vec<String>) -> Result<usize> {
        info!("🔄 Updating {} contracts from Etherscan", addresses.len());
        
        let mut updated = 0;
        let mut failed = 0;
        
        for address in addresses {
            match self.update_contract_balance(&address).await {
                Ok(_) => {
                    updated += 1;
                    if updated % 10 == 0 {
                        info!("📝 Updated {} contracts...", updated);
                    }
                }
                Err(e) => {
                    failed += 1;
                    warn!("Failed to update contract {}: {}", address, e);
                }
            }
        }
        
        info!("✅ Update complete: {} updated, {} failed", updated, failed);
        Ok(updated)
    }
    
    /// Run continuous live updates
    pub async fn run_continuous(&self, min_balance_eth: f64) -> Result<()> {
        info!("🔁 Starting continuous live processor (interval: {}s)", self.update_interval_secs);
        
        loop {
            // Get contracts from database that need updating
            match self.contract_service.get_funded_contracts(min_balance_eth, 100).await {
                Ok(contracts) => {
                    if contracts.is_empty() {
                        info!("No contracts to update, waiting...");
                    } else {
                        let addresses: Vec<String> = contracts.iter()
                            .map(|c| c.address.clone())
                            .collect();
                        
                        match self.update_contracts(addresses).await {
                            Ok(count) => {
                                info!("Updated {} contracts", count);
                            }
                            Err(e) => {
                                error!("Update batch failed: {}", e);
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Failed to fetch contracts: {}", e);
                }
            }
            
            // Wait before next update cycle
            info!("💤 Sleeping for {} seconds...", self.update_interval_secs);
            sleep(Duration::from_secs(self.update_interval_secs)).await;
        }
    }
}
