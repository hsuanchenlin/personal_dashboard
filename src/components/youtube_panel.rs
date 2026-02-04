use leptos::prelude::*;

use crate::components::panel::Panel;

fn extract_video_id(url: &str) -> Option<String> {
    let url = url.trim();
    // https://www.youtube.com/watch?v=VIDEO_ID
    if let Some(pos) = url.find("v=") {
        let rest = &url[pos + 2..];
        let id: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_').collect();
        if !id.is_empty() {
            return Some(id);
        }
    }
    // https://youtu.be/VIDEO_ID
    if let Some(rest) = url.strip_prefix("https://youtu.be/").or_else(|| url.strip_prefix("http://youtu.be/")) {
        let id: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_').collect();
        if !id.is_empty() {
            return Some(id);
        }
    }
    // https://www.youtube.com/embed/VIDEO_ID
    if let Some(pos) = url.find("/embed/") {
        let rest = &url[pos + 7..];
        let id: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_').collect();
        if !id.is_empty() {
            return Some(id);
        }
    }
    // bare video ID (11 chars, alphanumeric + - + _)
    if url.len() == 11 && url.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
        return Some(url.to_string());
    }
    None
}

#[derive(Clone, Debug)]
struct QueueItem {
    video_id: String,
    title: String,
}

#[component]
pub fn YoutubePanel() -> impl IntoView {
    let (queue, set_queue) = signal(Vec::<QueueItem>::new());
    let (current, set_current) = signal(Option::<String>::None);
    let (input_value, set_input_value) = signal(String::new());
    let (error_msg, set_error_msg) = signal(Option::<String>::None);

    let add_video = move || {
        let url = input_value.get();
        match extract_video_id(&url) {
            Some(video_id) => {
                set_error_msg.set(None);
                let title = format!("Video {}", queue.get().len() + 1);
                let is_first = queue.get().is_empty() && current.get().is_none();
                set_queue.update(|q| {
                    q.push(QueueItem {
                        video_id: video_id.clone(),
                        title,
                    });
                });
                if is_first {
                    set_current.set(Some(video_id));
                }
                set_input_value.set(String::new());
            }
            None => {
                set_error_msg.set(Some("Invalid YouTube URL".into()));
            }
        }
    };

    view! {
        <Panel title="YouTube">
            <div class="yt-input-row">
                <input
                    type="text"
                    class="yt-input"
                    placeholder="Paste YouTube URL..."
                    prop:value=input_value
                    on:input=move |ev| {
                        set_input_value.set(event_target_value(&ev));
                        set_error_msg.set(None);
                    }
                    on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                        if ev.key() == "Enter" {
                            add_video();
                        }
                    }
                />
                <button class="yt-add-btn" on:click=move |_| add_video()>"Add"</button>
            </div>
            {move || error_msg.get().map(|msg| view! {
                <p class="yt-error">{msg}</p>
            })}
            <div class="yt-content">
                <div class="yt-player">
                    {move || {
                        match current.get() {
                            Some(vid) => view! {
                                <iframe
                                    class="yt-iframe"
                                    src=format!("https://www.youtube.com/embed/{vid}")
                                ></iframe>
                            }.into_any(),
                            None => view! {
                                <div class="yt-placeholder">"Add a video to get started"</div>
                            }.into_any(),
                        }
                    }}
                </div>
                <div class="yt-queue">
                    <h3 class="yt-queue-title">
                        "Queue "
                        <span class="yt-queue-count">{move || format!("({})", queue.get().len())}</span>
                    </h3>
                    <ul class="yt-queue-list">
                        {move || queue.get().iter().enumerate().map(|(i, item)| {
                            let video_id = item.video_id.clone();
                            let video_id_for_class = item.video_id.clone();
                            let title = item.title.clone();
                            let thumb = format!("https://img.youtube.com/vi/{}/mqdefault.jpg", item.video_id);
                            let is_active = current.get().as_deref() == Some(&video_id_for_class);
                            let item_class = if is_active { "yt-queue-item active" } else { "yt-queue-item" };
                            let vid_for_play = video_id.clone();
                            let idx = i;
                            view! {
                                <li class=item_class>
                                    <button class="yt-queue-btn" on:click=move |_| {
                                        set_current.set(Some(vid_for_play.clone()));
                                    }>
                                        <img class="yt-thumb" src=thumb.clone() alt="thumbnail"/>
                                        <span class="yt-queue-label">{title.clone()}</span>
                                    </button>
                                    <button class="yt-remove-btn" on:click=move |_| {
                                        let removed_id = queue.get()[idx].video_id.clone();
                                        set_queue.update(|q| { q.remove(idx); });
                                        if current.get().as_deref() == Some(&removed_id) {
                                            let q = queue.get();
                                            set_current.set(q.first().map(|item| item.video_id.clone()));
                                        }
                                    }>"×"</button>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </div>
            </div>
        </Panel>
    }
}
