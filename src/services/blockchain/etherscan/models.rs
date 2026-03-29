use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct EtherscanResponse<T> {
    pub status: String,
    pub message: String,
    pub result: T,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Transaction {
    #[serde(rename = "blockNumber")]
    pub block_number: String,
    
    #[serde(rename = "timeStamp")]
    pub timestamp: String,
    
    pub hash: String,
    pub from: String,
    pub to: String,
    pub value: String,
    
    #[serde(rename = "gasPrice")]
    pub gas_price: String,
    
    #[serde(rename = "gasUsed")]
    pub gas_used: String,
    
    #[serde(rename = "isError")]
    pub is_error: String,
}
