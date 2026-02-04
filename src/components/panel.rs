use leptos::prelude::*;

#[component]
pub fn Panel(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="panel">
            <div class="panel-header">
                <h2>{title}</h2>
            </div>
            <div class="panel-body">
                {children()}
            </div>
        </section>
    }
}
