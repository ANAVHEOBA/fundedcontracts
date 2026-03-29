use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct LimitQuery {
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct DaysQuery {
    pub days: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct MinBalanceQuery {
    pub min_balance: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct ActivityQuery {
    pub min_transactions: Option<i32>,
    pub limit: Option<i64>,
}
