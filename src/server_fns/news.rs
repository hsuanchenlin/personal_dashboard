use crate::models::news::NewsArticle;
use leptos::prelude::*;

#[server(GetNewsFeed)]
pub async fn get_news_feed() -> Result<Vec<NewsArticle>, ServerFnError> {
    use crate::providers::{mock::MockDataProvider, traits::NewsProvider};
    let provider = MockDataProvider;
    Ok(provider.get_news_feed())
}
