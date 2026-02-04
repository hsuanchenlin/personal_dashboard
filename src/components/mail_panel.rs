use leptos::prelude::*;

use crate::components::panel::Panel;
use crate::server_fns::mail::get_mail_summary;

#[component]
pub fn MailPanel() -> impl IntoView {
    let mail_resource = Resource::new(|| (), |_| get_mail_summary());

    view! {
        <Panel title="Mail">
            <Suspense fallback=move || view! { <p class="loading">"Loading mail..."</p> }>
                {move || Suspend::new(async move {
                    match mail_resource.await {
                        Ok(summary) => view! {
                            <div class="mail-summary">
                                <div class="unread-badge">
                                    <span class="count">{summary.unread_count}</span>
                                    <span class="label">" unread"</span>
                                </div>
                            </div>
                            <ul class="email-list">
                                {summary.recent_emails.into_iter().map(|email| {
                                    let read_class = if email.read { "email-item read" } else { "email-item unread" };
                                    view! {
                                        <li class=read_class>
                                            <div class="email-from">{email.from}</div>
                                            <div class="email-subject">{email.subject}</div>
                                            <div class="email-preview">{email.preview}</div>
                                            <div class="email-time">{email.timestamp}</div>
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
