use crate::models::stock::PortfolioSummary;
use leptos::prelude::*;

#[server(GetPortfolio)]
pub async fn get_portfolio() -> Result<PortfolioSummary, ServerFnError> {
    use crate::providers::{mock::MockDataProvider, traits::StockProvider};
    let provider = MockDataProvider;
    Ok(provider.get_portfolio())
}
