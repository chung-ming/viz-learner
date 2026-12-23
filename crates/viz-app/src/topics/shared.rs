use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use wasm_bindgen::JsValue;

pub fn query_param(name: &str) -> Option<String> {
    use_query_map().get_untracked().get(name)
}

pub fn replace_topic_query(algo_slug: &str, step: usize) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(pathname) = window.location().pathname() else {
        return;
    };
    let Ok(history) = window.history() else {
        return;
    };
    let next_url = format!("{pathname}?algo={algo_slug}&step={step}");
    let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&next_url));
}

#[component]
pub fn PseudocodeCard(
    lines: Signal<Vec<&'static str>>,
    active_line: Signal<Option<usize>>,
) -> impl IntoView {
    view! {
        <details class="pseudocode-card" open=true>
            <summary class="pseudocode-summary">"Pseudocode"</summary>
            <ol class="pseudocode-list">
                {move || {
                    let active = active_line.get();
                    lines
                        .get()
                        .iter()
                        .enumerate()
                        .map(|(idx, text)| {
                            view! {
                                <li class=if active == Some(idx) {
                                    "pseudo-line pseudo-line-active"
                                } else {
                                    "pseudo-line"
                                }>
                                    <code>{*text}</code>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ol>
        </details>
    }
}

#[component]
pub fn InfoCard(
    title: &'static str,
    entries: Signal<Vec<(&'static str, String)>>,
) -> impl IntoView {
    view! {
        <section class="complexity-card">
            <span class="eyebrow">{title}</span>
            <dl class="complexity-grid">
                {move || {
                    entries
                        .get()
                        .into_iter()
                        .map(|(label, value)| {
                            view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{value}</dd>
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </dl>
        </section>
    }
}
