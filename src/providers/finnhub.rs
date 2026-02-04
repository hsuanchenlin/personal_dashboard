use crate::models::stock::{PortfolioSummary, StockHolding};
use serde::Deserialize;

#[derive(Deserialize)]
struct FinnhubQuote {
    c: f64,  // current price
    d: f64,  // change
    dp: f64, // change percent
}

struct HoldingSpec {
    symbol: String,
    shares: f64,
    name: String,
}

fn parse_holdings(raw: &str) -> Vec<HoldingSpec> {
    raw.split(',')
        .filter_map(|entry| {
            let parts: Vec<&str> = entry.trim().splitn(3, ':').collect();
            if parts.len() == 3 {
                Some(HoldingSpec {
                    symbol: parts[0].to_string(),
                    shares: parts[1].parse().ok()?,
                    name: parts[2].to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

pub async fn fetch_portfolio() -> Result<PortfolioSummary, String> {
    let api_key =
        std::env::var("FINNHUB_API_KEY").map_err(|_| "FINNHUB_API_KEY not set".to_string())?;
    let holdings_raw = std::env::var("PORTFOLIO_HOLDINGS")
        .map_err(|_| "PORTFOLIO_HOLDINGS not set".to_string())?;

    let specs = parse_holdings(&holdings_raw);
    if specs.is_empty() {
        return Err("No valid holdings in PORTFOLIO_HOLDINGS".into());
    }

    let client = reqwest::Client::new();

    let mut handles = Vec::new();
    for spec in &specs {
        let client = client.clone();
        let symbol = spec.symbol.clone();
        let api_key = api_key.clone();
        handles.push(tokio::spawn(async move {
            let url = format!(
                "https://finnhub.io/api/v1/quote?symbol={symbol}&token={api_key}"
            );
            let quote: FinnhubQuote = client
                .get(&url)
                .send()
                .await?
                .json()
                .await?;
            Ok::<(String, FinnhubQuote), reqwest::Error>((symbol, quote))
        }));
    }

    let mut holdings = Vec::new();
    for (i, handle) in handles.into_iter().enumerate() {
        match handle.await {
            Ok(Ok((_, quote))) => {
                holdings.push(StockHolding {
                    symbol: specs[i].symbol.clone(),
                    name: specs[i].name.clone(),
                    shares: specs[i].shares,
                    price: quote.c,
                    change: quote.d,
                    change_percent: quote.dp,
                });
            }
            Ok(Err(e)) => {
                return Err(format!("Failed to fetch quote for {}: {e}", specs[i].symbol));
            }
            Err(e) => {
                return Err(format!("Task join error for {}: {e}", specs[i].symbol));
            }
        }
    }

    let total_value: f64 = holdings.iter().map(|h| h.shares * h.price).sum();
    let total_change: f64 = holdings.iter().map(|h| h.shares * h.change).sum();
    let total_cost: f64 = holdings
        .iter()
        .map(|h| h.shares * (h.price - h.change))
        .sum();
    let total_change_percent = if total_cost != 0.0 {
        (total_change / total_cost) * 100.0
    } else {
        0.0
    };

    Ok(PortfolioSummary {
        total_value,
        total_change,
        total_change_percent,
        holdings,
    })
}
