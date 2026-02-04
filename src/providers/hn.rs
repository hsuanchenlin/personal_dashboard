use crate::models::news::NewsArticle;
use serde::Deserialize;

#[derive(Deserialize)]
struct HnItem {
    id: u64,
    #[serde(default)]
    title: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    time: i64,
}

pub async fn fetch_hn_top_stories() -> Result<Vec<NewsArticle>, String> {
    let client = reqwest::Client::new();

    let ids: Vec<u64> = client
        .get("https://hacker-news.firebaseio.com/v0/topstories.json")
        .send()
        .await
        .map_err(|e| format!("Failed to fetch top stories: {e}"))?
        .json()
        .await
        .map_err(|e| format!("Failed to parse top story IDs: {e}"))?;

    let ids: Vec<u64> = ids.into_iter().take(15).collect();

    let mut handles = Vec::new();
    for id in ids {
        let client = client.clone();
        handles.push(tokio::spawn(async move {
            let url = format!(
                "https://hacker-news.firebaseio.com/v0/item/{id}.json"
            );
            client.get(&url).send().await?.json::<HnItem>().await
        }));
    }

    let mut articles = Vec::new();
    for (i, handle) in handles.into_iter().enumerate() {
        match handle.await {
            Ok(Ok(item)) => {
                let published = chrono::DateTime::from_timestamp(item.time, 0)
                    .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_default();

                articles.push(NewsArticle {
                    id: (i + 1) as u32,
                    title: item.title,
                    source: "Hacker News".into(),
                    url: if item.url.is_empty() {
                        format!("https://news.ycombinator.com/item?id={}", item.id)
                    } else {
                        item.url
                    },
                    topic: "HN".into(),
                    published,
                });
            }
            _ => continue,
        }
    }

    Ok(articles)
}
