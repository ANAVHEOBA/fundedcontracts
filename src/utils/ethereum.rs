/// Convert Wei to ETH
pub fn wei_to_eth(wei: &str) -> Result<f64, String> {
    let wei_value: u128 = wei.parse()
        .map_err(|_| format!("Invalid Wei value: {}", wei))?;
    
    Ok(wei_value as f64 / 1e18)
}

/// Convert ETH to Wei
pub fn eth_to_wei(eth: f64) -> String {
    let wei = (eth * 1e18) as u128;
    wei.to_string()
}

/// Validate Ethereum address format
pub fn is_valid_address(address: &str) -> bool {
    if !address.starts_with("0x") {
        return false;
    }
    
    if address.len() != 42 {
        return false;
    }
    
    address[2..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Normalize address to lowercase
pub fn normalize_address(address: &str) -> String {
    address.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_wei_to_eth() {
        assert_eq!(wei_to_eth("1000000000000000000").unwrap(), 1.0);
        assert_eq!(wei_to_eth("500000000000000000").unwrap(), 0.5);
    }
    
    #[test]
    fn test_eth_to_wei() {
        assert_eq!(eth_to_wei(1.0), "1000000000000000000");
    }
    
    #[test]
    fn test_is_valid_address() {
        assert!(is_valid_address("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb"));
        assert!(!is_valid_address("0xinvalid"));
        assert!(!is_valid_address("742d35Cc6634C0532925a3b844Bc9e7595f0bEb"));
    }
}
