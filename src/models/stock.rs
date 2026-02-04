use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StockHolding {
    pub symbol: String,
    pub name: String,
    pub shares: f64,
    pub price: f64,
    pub change: f64,
    pub change_percent: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PortfolioSummary {
    pub total_value: f64,
    pub total_change: f64,
    pub total_change_percent: f64,
    pub holdings: Vec<StockHolding>,
}
