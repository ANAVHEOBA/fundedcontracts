use fundedcontracts::{
    config::Settings,
    services::blockchain::{dune::DuneClient, etherscan::EtherscanClient},
    services::rate_limiter::RateLimiter,
    modules::contracts::{ContractRepository, ContractService},
};
use axum::{routing::get, Router, Json, response::IntoResponse};
use std::sync::Arc;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    // Initialize tracing FIRST
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"))
        )
        .init();
    
    tracing::info!("🚀 Starting Funded Contracts Scraper");
    
    // Run the actual application
    if let Err(e) = run().await {
        tracing::error!("❌ Application error: {}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Load configuration
    tracing::info!("📝 Loading configuration...");
    let settings = Settings::from_env()
        .map_err(|e| format!("Failed to load settings: {}", e))?;
    
    tracing::info!("✅ Configuration loaded");
    tracing::info!("Min balance filter: {} ETH", settings.min_balance_eth);
    
    // Initialize database connection
    tracing::info!("🔌 Connecting to database...");
    let db_pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&settings.database_url)
        .await
        .map_err(|e| format!("Database connection failed: {}", e))?;
    tracing::info!("✅ Database connected");
    
    // Run migrations
    tracing::info!("🔄 Running database migrations...");
    sqlx::migrate!("./migrations")
        .run(&db_pool)
        .await
        .map_err(|e| format!("Migration failed: {}", e))?;
    tracing::info!("✅ Migrations completed");
    
    // Initialize repositories and services
    let contract_repo = ContractRepository::new(db_pool.clone());
    let contract_service = Arc::new(ContractService::new(contract_repo));
    
    // Initialize API clients
    let _dune_client = Arc::new(DuneClient::new(settings.dune_api_key.clone()));
    let rate_limiter = Arc::new(RateLimiter::new(settings.etherscan_rate_limit, 1));
    let etherscan_client = Arc::new(EtherscanClient::new(settings.etherscan_api_key.clone(), rate_limiter));
    
    tracing::info!("✅ API clients initialized");
    
    // Test Etherscan client with a known contract
    tracing::info!("🧪 Testing Etherscan API...");
    let test_address = "0xde0b295669a9fd93d5f28d9ec85e40f4cb697bae"; // Ethereum Foundation
    match etherscan_client.get_balance(test_address).await {
        Ok(balance) => {
            let eth_balance = balance.parse::<f64>().unwrap_or(0.0) / 1e18;
            tracing::info!("✅ Etherscan test successful! Balance: {:.4} ETH", eth_balance);
            
            // Save to database
            match contract_service.discover_contract(test_address, &balance).await {
                Ok(contract) => {
                    tracing::info!("✅ Contract saved to database: {}", contract.address);
                }
                Err(e) => {
                    tracing::warn!("⚠️  Failed to save contract: {}", e);
                }
            }
        }
        Err(e) => {
            tracing::warn!("⚠️  Etherscan test failed: {}", e);
        }
    }
    
    // Get contract count
    match contract_service.get_total_count().await {
        Ok(count) => {
            tracing::info!("📊 Total contracts in database: {}", count);
        }
        Err(e) => {
            tracing::warn!("⚠️  Failed to get contract count: {}", e);
        }
    }
    
    // Create shared application state
    use fundedcontracts::modules::{contracts, analytics, discovery};
    
    let contract_repo_arc = Arc::new(contracts::ContractRepository::new(db_pool.clone()));
    
    let app_state = Arc::new(contracts::controller::AppState {
        contract_repo: contract_repo_arc.clone(),
        analytics_repo: Arc::new(analytics::AnalyticsRepository::new(db_pool.clone())),
        demo_discovery: Arc::new(discovery::DemoDiscoveryService::new(contract_repo_arc)),
    });
    
    // Create router by merging module routes
    let app = Router::new()
        .route("/health", get(health_check))
        .merge(contracts::routes::routes(app_state.clone()))
        .merge(analytics::routes::routes(app_state.clone()))
        .merge(discovery::routes::routes(app_state.clone()))
        .with_state(app_state);
    
    // Start API server
    let addr = "0.0.0.0:3000";
    tracing::info!("🌐 Starting API server on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("✨ Application started successfully!");
    tracing::info!("📡 API available at http://{}", addr);
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

/// Health check endpoint
async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "funded-contracts-api"
    }))
}

