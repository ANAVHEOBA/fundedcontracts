use anyhow::Result;
use tracing::{info, warn};
use crate::utils::ethereum::{wei_to_eth, is_valid_address, normalize_address};

pub struct Transformer;

impl Transformer {
    pub fn new() -> Self {
        Self
    }
    
    /// Validate and normalize contract address
    pub fn validate_address(&self, address: &str) -> Result<String> {
        if !is_valid_address(address) {
            return Err(anyhow::anyhow!("Invalid Ethereum address: {}", address));
        }
        Ok(normalize_address(address))
    }
    
    /// Validate balance (must be non-negative)
    pub fn validate_balance(&self, balance_wei: &str) -> Result<String> {
        let balance: u128 = balance_wei.parse()
            .map_err(|_| anyhow::anyhow!("Invalid balance value: {}", balance_wei))?;
        
        if balance == 0 {
            warn!("Contract has zero balance");
        }
        
        Ok(balance.to_string())
    }
    
    /// Filter contracts by minimum balance
    pub fn filter_by_balance(&self, balance_wei: &str, min_balance_eth: f64) -> bool {
        match wei_to_eth(balance_wei) {
            Ok(balance_eth) => balance_eth >= min_balance_eth,
            Err(_) => false,
        }
    }
    
    /// Convert Wei to ETH for display
    pub fn wei_to_eth_display(&self, balance_wei: &str) -> String {
        match wei_to_eth(balance_wei) {
            Ok(eth) => format!("{:.4}", eth),
            Err(_) => "0.0000".to_string(),
        }
    }
    
    /// Enrich contract data with computed fields
    pub fn enrich_contract_data(&self, address: &str, balance_wei: &str) -> Result<(String, String, f64)> {
        let normalized_address = self.validate_address(address)?;
        let validated_balance = self.validate_balance(balance_wei)?;
        let balance_eth = wei_to_eth(&validated_balance)
            .map_err(|e| anyhow::anyhow!(e))?;
        
        info!(
            "Enriched contract {} with balance {} ETH",
            normalized_address, balance_eth
        );
        
        Ok((normalized_address, validated_balance, balance_eth))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_validate_address() {
        let transformer = Transformer::new();
        
        // Valid address
        let result = transformer.validate_address("0xde0b295669a9fd93d5f28d9ec85e40f4cb697bae");
        assert!(result.is_ok());
        
        // Invalid address
        let result = transformer.validate_address("invalid");
        assert!(result.is_err());
    }
    
    #[test]
    fn test_filter_by_balance() {
        let transformer = Transformer::new();
        
        // 10 ETH in Wei
        let balance = "10000000000000000000";
        assert!(transformer.filter_by_balance(balance, 1.0));
        assert!(!transformer.filter_by_balance(balance, 20.0));
    }
}
