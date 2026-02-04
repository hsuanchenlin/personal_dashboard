use leptos::prelude::*;

use crate::components::panel::Panel;
use crate::server_fns::job::get_job_listings;

#[component]
pub fn JobPanel() -> impl IntoView {
    let job_resource = Resource::new(|| (), |_| get_job_listings());

    view! {
        <Panel title="Job Search">
            <Suspense fallback=move || view! { <p class="loading">"Loading jobs..."</p> }>
                {move || Suspend::new(async move {
                    match job_resource.await {
                        Ok(jobs) => view! {
                            <ul class="job-list">
                                {jobs.into_iter().map(|job| {
                                    let status_class = job.status.css_class();
                                    let status_label = job.status.label();
                                    view! {
                                        <li class="job-item">
                                            <div class="job-header">
                                                <span class="job-company">{job.company}</span>
                                                <span class={format!("status-badge {status_class}")}>{status_label}</span>
                                            </div>
                                            <div class="job-title">{job.title}</div>
                                            <div class="job-meta">
                                                <span class="job-location">{job.location}</span>
                                                <span class="job-date">{job.applied_date}</span>
                                            </div>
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
