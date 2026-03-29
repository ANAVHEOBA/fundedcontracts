use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ExecuteResponse {
    pub execution_id: String,
    pub state: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StatusResponse {
    pub execution_id: String,
    pub state: String,
    pub submitted_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResultsResponse {
    pub execution_id: String,
    pub query_id: u64,
    pub state: String,
    pub result: ResultData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResultData {
    pub rows: Vec<serde_json::Value>,
    pub metadata: ResultMetadata,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResultMetadata {
    pub column_names: Vec<String>,
    pub row_count: usize,
    pub result_set_bytes: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Contract {
    pub address: String,
    pub balance: String,
    pub tx_count: Option<i64>,
}
