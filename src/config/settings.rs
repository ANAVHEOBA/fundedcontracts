use std::env;

#[derive(Debug, Clone)]
pub struct Settings {
    // Database
    pub database_url: String,
    
    // API Keys
    pub dune_api_key: String,
    pub etherscan_api_key: String,
    
    // Redis
    pub redis_url: String,
    
    // Application
    pub min_balance_eth: f64,
    pub api_host: String,
    pub api_port: u16,
    
    // Rate Limiting
    pub etherscan_rate_limit: usize,
}

impl Settings {
    pub fn from_env() -> Result<Self, String> {
        dotenv::dotenv().ok();
        
        Ok(Settings {
            database_url: env::var("DATABASE_URL")
                .map_err(|_| "DATABASE_URL not set")?,
            
            dune_api_key: env::var("DUNE_API_KEY")
                .map_err(|_| "DUNE_API_KEY not set")?,
            
            etherscan_api_key: env::var("ETHERSCAN_API_KEY")
                .map_err(|_| "ETHERSCAN_API_KEY not set")?,
            
            redis_url: env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            
            min_balance_eth: env::var("MIN_BALANCE_ETH")
                .unwrap_or_else(|_| "1.0".to_string())
                .parse()
                .unwrap_or(1.0),
            
            api_host: env::var("API_HOST")
                .unwrap_or_else(|_| "0.0.0.0".to_string()),
            
            api_port: env::var("API_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .unwrap_or(8080),
            
            etherscan_rate_limit: env::var("ETHERSCAN_RATE_LIMIT")
                .unwrap_or_else(|_| "5".to_string())
                .parse()
                .unwrap_or(5),
        })
    }
}
