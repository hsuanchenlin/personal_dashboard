use leptos::prelude::*;

use crate::components::job_panel::JobPanel;
use crate::components::mail_panel::MailPanel;
use crate::components::news_panel::NewsPanel;
use crate::components::stock_panel::StockPanel;
use crate::components::youtube_panel::YoutubePanel;

#[component]
pub fn Dashboard() -> impl IntoView {
    view! {
        <div class="dashboard">
            <header class="dashboard-header">
                <h1>"Dashboard"</h1>
            </header>
            <div class="dashboard-grid">
                <div class="grid-full-width">
                    <YoutubePanel/>
                </div>
                <MailPanel/>
                <JobPanel/>
                <NewsPanel/>
                <StockPanel/>
            </div>
        </div>
    }
}
