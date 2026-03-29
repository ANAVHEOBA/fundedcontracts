use anyhow::Result;
use chrono::Utc;
use tracing::info;

use crate::utils::ethereum::{wei_to_eth, is_valid_address};
use super::crud::ContractRepository;
use super::model::{Contract, NewContract, UpdateContract};

pub struct ContractService {
    repo: ContractRepository,
}

impl ContractService {
    pub fn new(repo: ContractRepository) -> Self {
        Self { repo }
    }
    
    /// Discover and save a new contract
    pub async fn discover_contract(&self, address: &str, balance_wei: &str) -> Result<Contract> {
        // Validate address
        if !is_valid_address(address) {
            return Err(anyhow::anyhow!("Invalid Ethereum address: {}", address));
        }
        
        // Convert Wei to ETH for logging
        let balance_eth = wei_to_eth(balance_wei).unwrap_or(0.0);
        info!("Discovering contract {} with balance {} ETH", address, balance_eth);
        
        // Check if contract already exists
        if let Some(_existing) = self.repo.get_by_address(address).await? {
            info!("Contract already exists, updating balance");
            let update = UpdateContract {
                balance: balance_wei.to_string(),
                transaction_count: None,
                is_verified: None,
                contract_name: None,
            };
            return self.repo.update(address, &update).await;
        }
        
        // Create new contract
        let new_contract = NewContract {
            address: address.to_lowercase(),
            balance: balance_wei.to_string(),
            created_at: Utc::now(),
        };
        
        self.repo.insert(&new_contract).await
    }
    
    /// Update contract balance
    pub async fn update_balance(&self, address: &str, new_balance_wei: &str) -> Result<Contract> {
        let balance_eth = wei_to_eth(new_balance_wei).unwrap_or(0.0);
        info!("Updating balance for {} to {} ETH", address, balance_eth);
        
        let update = UpdateContract {
            balance: new_balance_wei.to_string(),
            transaction_count: None,
            is_verified: None,
            contract_name: None,
        };
        
        self.repo.update(address, &update).await
    }
    
    /// Get funded contracts above threshold
    pub async fn get_funded_contracts(&self, min_balance_eth: f64, limit: i64) -> Result<Vec<Contract>> {
        let min_balance_wei = (min_balance_eth * 1e18) as u128;
        let min_balance_str = min_balance_wei.to_string();
        
        info!("Fetching contracts with balance > {} ETH", min_balance_eth);
        
        self.repo.get_funded_contracts(&min_balance_str, limit).await
    }
    
    /// Get contract by address
    pub async fn get_contract(&self, address: &str) -> Result<Option<Contract>> {
        if !is_valid_address(address) {
            return Err(anyhow::anyhow!("Invalid Ethereum address: {}", address));
        }
        
        self.repo.get_by_address(&address.to_lowercase()).await
    }
    
    /// Get total contract count
    pub async fn get_total_count(&self) -> Result<i64> {
        self.repo.count().await
    }
}
