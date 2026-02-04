use leptos::prelude::*;

use crate::components::panel::Panel;
use crate::server_fns::news::get_news_feed;

#[component]
pub fn NewsPanel() -> impl IntoView {
    let news_resource = Resource::new(|| (), |_| get_news_feed());

    view! {
        <Panel title="News & Topics">
            <Suspense fallback=move || view! { <p class="loading">"Loading news..."</p> }>
                {move || Suspend::new(async move {
                    match news_resource.await {
                        Ok(articles) => view! {
                            <ul class="news-list">
                                {articles.into_iter().map(|article| {
                                    let topic_class = format!("topic-tag topic-{}", article.topic.to_lowercase());
                                    view! {
                                        <li class="news-item">
                                            <div class="news-header">
                                                <span class=topic_class>{article.topic.clone()}</span>
                                                <span class="news-source">{article.source}</span>
                                            </div>
                                            <div class="news-title">{article.title}</div>
                                            <div class="news-time">{article.published}</div>
                                        </li>
                                    }
                                }).collect_view()}
                            </ul>
                        }.into_any(),
                        Err(e) => view! {
                            <p class="error">{format!("Error: {e}")}</p>
                        }.into_any(),
                    }
                })}
            </Suspense>
        </Panel>
    }
}
