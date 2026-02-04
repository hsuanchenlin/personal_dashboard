use crate::models::stock::PortfolioSummary;
use leptos::prelude::*;

#[server(GetPortfolio)]
pub async fn get_portfolio() -> Result<PortfolioSummary, ServerFnError> {
    let use_real = std::env::var("USE_REAL_APIS")
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    if use_real {
        match crate::providers::finnhub::fetch_portfolio().await {
            Ok(portfolio) => Ok(portfolio),
            Err(e) => {
                eprintln!("Finnhub API error, falling back to mock: {e}");
                use crate::providers::{mock::MockDataProvider, traits::StockProvider};
                Ok(MockDataProvider.get_portfolio())
            }
        }
    } else {
        use crate::providers::{mock::MockDataProvider, traits::StockProvider};
        Ok(MockDataProvider.get_portfolio())
    }
}
