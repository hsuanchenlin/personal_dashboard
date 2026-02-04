use crate::models::news::NewsArticle;
use leptos::prelude::*;

#[server(GetNewsFeed)]
pub async fn get_news_feed() -> Result<Vec<NewsArticle>, ServerFnError> {
    let use_real = std::env::var("USE_REAL_APIS")
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    if use_real {
        match crate::providers::hn::fetch_hn_top_stories().await {
            Ok(articles) => Ok(articles),
            Err(e) => {
                eprintln!("HN API error, falling back to mock: {e}");
                use crate::providers::{mock::MockDataProvider, traits::NewsProvider};
                Ok(MockDataProvider.get_news_feed())
            }
        }
    } else {
        use crate::providers::{mock::MockDataProvider, traits::NewsProvider};
        Ok(MockDataProvider.get_news_feed())
    }
}
