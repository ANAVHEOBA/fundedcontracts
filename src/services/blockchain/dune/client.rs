use reqwest::Client;
use anyhow::{Result, anyhow};
use std::time::Duration;
use tokio::time::sleep;
use tracing::{info, warn, error};

use super::models::*;

pub struct DuneClient {
    client: Client,
    api_key: String,
    base_url: String,
}

impl DuneClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url: "https://api.dune.com/api/v1".to_string(),
        }
    }
    
    /// Execute a saved query by ID
    pub async fn execute_query(&self, query_id: u64) -> Result<ExecuteResponse> {
        let url = format!("{}/query/{}/execute", self.base_url, query_id);
        
        info!("Executing Dune query {}", query_id);
        
        let response = self.client
            .post(&url)
            .header("X-Dune-API-Key", &self.api_key)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            error!("Dune API error: {} - {}", status, body);
            return Err(anyhow!("Failed to execute query: {} - {}", status, body));
        }
        
        let result = response.json().await?;
        info!("Query execution started successfully");
        Ok(result)
    }
    
    /// Execute query with parameters
    pub async fn execute_query_with_params(
        &self, 
        query_id: u64, 
        params: serde_json::Value
    ) -> Result<ExecuteResponse> {
        let url = format!("{}/query/{}/execute", self.base_url, query_id);
        
        info!("Executing Dune query {} with parameters", query_id);
        
        let response = self.client
            .post(&url)
            .header("X-Dune-API-Key", &self.api_key)
            .json(&params)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow!("Failed to execute query: {} - {}", status, body));
        }
        
        let result = response.json().await?;
        Ok(result)
    }
    
    /// Check execution status
    pub async fn get_status(&self, execution_id: &str) -> Result<StatusResponse> {
        let url = format!("{}/execution/{}/status", self.base_url, execution_id);
        
        let response = self.client
            .get(&url)
            .header("X-Dune-API-Key", &self.api_key)
            .send()
            .await?;
        
        let result = response.json().await?;
        Ok(result)
    }
    
    /// Get execution results
    pub async fn get_results(&self, execution_id: &str) -> Result<ResultsResponse> {
        let url = format!("{}/execution/{}/results", self.base_url, execution_id);
        
        let response = self.client
            .get(&url)
            .header("X-Dune-API-Key", &self.api_key)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow!("Failed to get results: {} - {}", status, body));
        }
        
        let result = response.json().await?;
        Ok(result)
    }
    
    /// Execute query and wait for results (with polling)
    pub async fn execute_and_wait(
        &self, 
        query_id: u64,
        max_wait_secs: u64
    ) -> Result<ResultsResponse> {
        // Start execution
        let execution = self.execute_query(query_id).await?;
        info!("Polling for results (execution_id: {})", execution.execution_id);
        
        let start = std::time::Instant::now();
        let max_duration = Duration::from_secs(max_wait_secs);
        
        // Poll for completion
        loop {
            if start.elapsed() > max_duration {
                error!("Query execution timeout after {} seconds", max_wait_secs);
                return Err(anyhow!("Query execution timeout"));
            }
            
            let status = self.get_status(&execution.execution_id).await?;
            
            match status.state.as_str() {
                "QUERY_STATE_COMPLETED" => {
                    info!("Query completed successfully");
                    return self.get_results(&execution.execution_id).await;
                }
                "QUERY_STATE_FAILED" => {
                    error!("Query execution failed");
                    return Err(anyhow!("Query execution failed"));
                }
                "QUERY_STATE_CANCELLED" => {
                    warn!("Query execution cancelled");
                    return Err(anyhow!("Query execution cancelled"));
                }
                state => {
                    info!("Query state: {} - waiting...", state);
                    sleep(Duration::from_secs(2)).await;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_dune_client_creation() {
        let client = DuneClient::new("test_key".to_string());
        assert_eq!(client.api_key, "test_key");
    }
}
