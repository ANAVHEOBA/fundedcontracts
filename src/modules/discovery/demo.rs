/// Demo/Mock implementation for testing without Dune API
/// This simulates what the real Dune query would return

use anyhow::Result;
use chrono::Utc;

use crate::modules::contracts::{ContractRepository, NewContract};
use super::models::{DiscoveryRequest, DiscoveryResult};

pub struct DemoDiscoveryService {
    contract_repo: std::sync::Arc<ContractRepository>,
}

impl DemoDiscoveryService {
    pub fn new(contract_repo: std::sync::Arc<ContractRepository>) -> Self {
        Self { contract_repo }
    }
    
    /// Demo: Simulate discovering contracts by year
    /// In production, this would call Dune API
    pub async fn discover_by_year_demo(
        &self,
        request: DiscoveryRequest,
    ) -> Result<DiscoveryResult> {
        tracing::info!(
            "🎭 DEMO MODE: Simulating discovery for year {} with balance {}-{} ETH",
            request.year,
            request.min_balance_eth,
            request.max_balance_eth.unwrap_or(f64::MAX)
        );
        
        // Simulate some contracts that would be returned by Dune
        let demo_contracts = vec![
            ("0x1f9840a85d5af5bf1d1762f925bdaddc4201f984", 150_000.0), // Uniswap
            ("0x7a250d5630b4cf539739df2c5dacb4c659f2488d", 85_000.0),  // Uniswap Router
            ("0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2", 120_000.0), // WETH
            ("0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48", 95_000.0),  // USDC
            ("0xdac17f958d2ee523a2206206994597c13d831ec7", 110_000.0), // USDT
        ];
        
        let mut contracts_saved = 0;
        let total_found = demo_contracts.len();
        
        for (address, balance_eth) in &demo_contracts {
            // Filter by balance range
            if *balance_eth < request.min_balance_eth {
                continue;
            }
            if let Some(max) = request.max_balance_eth {
                if *balance_eth > max {
                    continue;
                }
            }
            
            // Convert to Wei
            let balance_wei = ((balance_eth * 1e18) as u128).to_string();
            
            let new_contract = NewContract {
                address: address.to_lowercase(),
                balance: balance_wei,
                created_at: Utc::now(),
            };
            
            match self.contract_repo.insert(&new_contract).await {
                Ok(_) => {
                    contracts_saved += 1;
                    tracing::info!("✅ Saved demo contract: {} ({} ETH)", address, balance_eth);
                }
                Err(e) => {
                    tracing::warn!("⚠️  Failed to save contract {}: {}", address, e);
                }
            }
        }
        
        Ok(DiscoveryResult {
            total_found,
            contracts_saved,
            year: request.year,
            min_balance: request.min_balance_eth,
            max_balance: request.max_balance_eth,
        })
    }
}
