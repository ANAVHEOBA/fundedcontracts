use reqwest::Client;
use anyhow::{Result, anyhow};
use std::sync::Arc;
use tracing::{info, warn, error};

use crate::services::rate_limiter::RateLimiter;
use super::models::*;

pub struct EtherscanClient {
    client: Client,
    api_key: String,
    base_url: String,
    rate_limiter: Arc<RateLimiter>,
}

impl EtherscanClient {
    pub fn new(api_key: String, rate_limiter: Arc<RateLimiter>) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url: "https://api.etherscan.io/v2/api".to_string(), // V2 API
            rate_limiter,
        }
    }
    
    /// Get ETH balance for an address
    pub async fn get_balance(&self, address: &str) -> Result<String> {
        self.rate_limiter.wait().await;
        
        let url = format!(
            "{}?chainid=1&module=account&action=balance&address={}&tag=latest&apikey={}",
            self.base_url, address, self.api_key
        );
        
        info!("Fetching balance for address: {}", address);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let status = response.status();
            error!("Etherscan API error: {}", status);
            return Err(anyhow!("Failed to get balance: {}", status));
        }
        
        let result: EtherscanResponse<String> = response.json().await?;
        
        if result.status != "1" {
            warn!("Etherscan API returned error: {} - {}", result.status, result.message);
            return Err(anyhow!("API error: {} - {}", result.status, result.message));
        }
        
        Ok(result.result)
    }
    
    /// Get transaction list for an address
    pub async fn get_transactions(
        &self,
        address: &str,
        start_block: u64,
        end_block: u64,
    ) -> Result<Vec<Transaction>> {
        self.rate_limiter.wait().await;
        
        let url = format!(
            "{}?chainid=1&module=account&action=txlist&address={}&startblock={}&endblock={}&sort=desc&apikey={}",
            self.base_url, address, start_block, end_block, self.api_key
        );
        
        info!("Fetching transactions for address: {}", address);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let status = response.status();
            return Err(anyhow!("Failed to get transactions: {}", status));
        }
        
        let result: EtherscanResponse<Vec<Transaction>> = response.json().await?;
        
        if result.status != "1" {
            // Empty result is ok
            if result.message.contains("No transactions found") {
                return Ok(Vec::new());
            }
            return Err(anyhow!("API error: {}", result.message));
        }
        
        info!("Fetched {} transactions", result.result.len());
        Ok(result.result)
    }
    
    /// Get internal transactions for an address
    pub async fn get_internal_transactions(
        &self,
        address: &str,
        start_block: u64,
        end_block: u64,
    ) -> Result<Vec<Transaction>> {
        self.rate_limiter.wait().await;
        
        let url = format!(
            "{}?chainid=1&module=account&action=txlistinternal&address={}&startblock={}&endblock={}&sort=desc&apikey={}",
            self.base_url, address, start_block, end_block, self.api_key
        );
        
        info!("Fetching internal transactions for address: {}", address);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;
        
        let result: EtherscanResponse<Vec<Transaction>> = response.json().await?;
        
        if result.status != "1" {
            if result.message.contains("No transactions found") {
                return Ok(Vec::new());
            }
            return Err(anyhow!("API error: {}", result.message));
        }
        
        Ok(result.result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_etherscan_client_creation() {
        let rate_limiter = Arc::new(RateLimiter::new(5, 1));
        let client = EtherscanClient::new("test_key".to_string(), rate_limiter);
        assert_eq!(client.api_key, "test_key");
    }
}
