use crate::components::copy_button::CopyButton;
use crate::components::icons::IconChevronDown;
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use viz_core::code_examples::{CodeBundle, CodeLanguage};
use viz_core::docs::highlight::{CodeLang, highlight_lines};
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
            <summary class="pseudocode-summary">
                <span>"Pseudocode"</span>
                <span class="disclosure-chevron"><IconChevronDown /></span>
            </summary>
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
pub fn CodeCard(bundle: Signal<CodeBundle>, active_line: Signal<Option<usize>>) -> impl IntoView {
    let selected_lang = use_context::<RwSignal<CodeLanguage>>()
        .unwrap_or_else(|| RwSignal::new(CodeLanguage::Rust));
    let copied = RwSignal::new(false);

    Effect::new(move |_| {
        let _ = selected_lang.get();
        let _ = bundle.get();
        copied.set(false);
    });

    let get_copy_text = Callback::new(move |()| {
        let lang = selected_lang.get_untracked();
        bundle
            .get_untracked()
            .lines(lang)
            .iter()
            .map(|l| l.text)
            .collect::<Vec<_>>()
            .join("\n")
    });

    view! {
        <details class="pseudocode-card code-card" open=true>
            <summary class="pseudocode-summary">
                <span>"Code"</span>
                <span class="disclosure-chevron"><IconChevronDown /></span>
            </summary>
            <div class="code-toolbar">
                <div class="code-lang-tabs" role="group" aria-label="Code language">
                    {CodeLanguage::ALL
                        .iter()
                        .copied()
                        .map(|lang| {
                            let is_active = move || selected_lang.get() == lang;
                            view! {
                                <button
                                    type="button"
                                    aria-pressed=move || if is_active() { "true" } else { "false" }
                                    class=move || {
                                        if is_active() {
                                            "code-lang-btn code-lang-btn-active"
                                        } else {
                                            "code-lang-btn"
                                        }
                                    }
                                    on:click=move |_| selected_lang.set(lang)
                                >
                                    {lang.label()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <CopyButton get_text=get_copy_text copied=copied />
            </div>
            <div class="code-anim-scroll" tabindex="0" role="region" aria-label="Algorithm code">
                <ol class="pseudocode-list code-anim-list">
                    {move || {
                        let active = active_line.get();
                        let lang = selected_lang.get();
                        let hl_lang = match lang {
                            CodeLanguage::Rust => CodeLang::Rust,
                            CodeLanguage::Java => CodeLang::Java,
                            CodeLanguage::Python => CodeLang::Python,
                        };
                        bundle
                            .get()
                            .lines(lang)
                            .iter()
                            .map(|line| {
                                let is_active = active.is_some() && line.step == active;
                                let tokens = highlight_lines(hl_lang, line.text)
                                    .into_iter()
                                    .next()
                                    .unwrap_or_default()
                                    .into_iter()
                                    .map(|tok| {
                                        view! {
                                            <span class=tok.kind.css_class()>{tok.text.to_string()}</span>
                                        }
                                    })
                                    .collect_view();
                                view! {
                                    <li class=if is_active {
                                        "pseudo-line pseudo-line-active"
                                    } else {
                                        "pseudo-line"
                                    }>
                                        <code>{tokens}</code>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ol>
            </div>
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
