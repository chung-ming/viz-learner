use crate::components::icons::{IconCheck, IconChevronDown, IconCode, IconCopy};
use leptos::prelude::*;
use viz_core::docs::CodeSnippet;
use viz_core::docs::highlight::highlight_lines;
use viz_core::docs::inline::{InlineSpan, parse_inline_spans};

const COLLAPSE_THRESHOLD: usize = 12;
const PREVIEW_LINES: usize = 8;

/// Renders inline `` `code` `` and `**bold**` spans as styled HTML elements
/// instead of raw markdown characters.
#[component]
pub fn RichText(text: &'static str) -> impl IntoView {
    let spans = parse_inline_spans(text);
    view! {
        {spans
            .into_iter()
            .map(|span| match span {
                InlineSpan::Plain(s) => view! { <span>{s}</span> }.into_any(),
                InlineSpan::Code(c) => view! { <code class="inline-code">{c}</code> }.into_any(),
                InlineSpan::Strong(s) => view! { <strong>{s}</strong> }.into_any(),
            })
            .collect_view()}
    }
}

#[component]
pub fn CodeEditorCard(snippet: CodeSnippet) -> impl IntoView {
    let copied = RwSignal::new(false);
    let code_text = snippet.code;
    let lines = highlight_lines(snippet.lang, snippet.code);
    let line_count = lines.len();
    let is_long = line_count > COLLAPSE_THRESHOLD;
    let expanded = RwSignal::new(!is_long);

    let on_copy = move |_| {
        if let Some(window) = web_sys::window()
            && window.is_secure_context()
        {
            let clipboard = window.navigator().clipboard();
            let _ = clipboard.write_text(code_text);
            copied.set(true);
        }
    };

    let on_toggle = move |_| {
        expanded.update(|v| *v = !*v);
    };

    let lines_stored = StoredValue::new(lines);

    view! {
        <figure class="editor-card">
            <figcaption class="editor-header">
                <div class="editor-meta">
                    <span class="editor-meta-icon"><IconCode /></span>
                    <span class="editor-label">{snippet.label}</span>
                    <span class="editor-lang">{snippet.lang.label()}</span>
                    <span class="editor-line-count">{format!("{line_count}L")}</span>
                </div>
                <div class="editor-actions">
                    {is_long.then(|| {
                        view! {
                            <button
                                type="button"
                                class="editor-icon-btn"
                                aria-label=move || if expanded.get() { "Collapse code" } else { "Expand code" }
                                aria-expanded=move || if expanded.get() { "true" } else { "false" }
                                on:click=on_toggle
                            >
                                <span class=move || if expanded.get() { "chevron-wrap chevron-open" } else { "chevron-wrap" }>
                                    <IconChevronDown />
                                </span>
                            </button>
                        }
                    })}
                    <button
                        type="button"
                        class=move || if copied.get() { "copy-btn copy-btn-done" } else { "copy-btn" }
                        aria-label="Copy code"
                        on:click=on_copy
                    >
                        {move || {
                            if copied.get() {
                                view! {
                                    <IconCheck />
                                    <span>"Copied"</span>
                                }.into_any()
                            } else {
                                view! {
                                    <IconCopy />
                                    <span>"Copy"</span>
                                }.into_any()
                            }
                        }}
                    </button>
                </div>
            </figcaption>

            <div
                class=move || {
                    if is_long && !expanded.get() {
                        "editor-scroll editor-scroll-collapsed"
                    } else {
                        "editor-scroll"
                    }
                }
                role="region"
                aria-label=snippet.label
            >
                <pre class="editor-pre">
                    <code>
                        {move || {
                            let show_all = expanded.get();
                            lines_stored.with_value(|all_lines| {
                                let take_n = if show_all { all_lines.len() } else { PREVIEW_LINES };
                                all_lines
                                    .iter()
                                    .take(take_n)
                                    .enumerate()
                                    .map(|(idx, tokens)| {
                                        let line_no = idx + 1;
                                        let is_focus = snippet.focus_lines.contains(&line_no);
                                        let line_class = if is_focus {
                                            "editor-line editor-line-focus"
                                        } else {
                                            "editor-line"
                                        };
                                        view! {
                                            <span class=line_class>
                                                <span class="editor-ln" aria-hidden="true">{line_no}</span>
                                                <span class="editor-code">
                                                    {if tokens.is_empty() {
                                                        view! { <span>" "</span> }.into_any()
                                                    } else {
                                                        tokens
                                                            .iter()
                                                            .map(|tok| {
                                                                view! {
                                                                    <span class=tok.kind.css_class()>{tok.text}</span>
                                                                }
                                                            })
                                                            .collect_view()
                                                            .into_any()
                                                    }}
                                                </span>
                                            </span>
                                        }
                                    })
                                    .collect_view()
                            })
                        }}
                    </code>
                </pre>
            </div>

            {is_long.then(|| {
                view! {
                    <button
                        type="button"
                        class="editor-expand-bar"
                        on:click=on_toggle
                    >
                        <span class=move || if expanded.get() { "chevron-wrap chevron-open" } else { "chevron-wrap" }>
                            <IconChevronDown />
                        </span>
                        <span>
                            {move || {
                                if expanded.get() {
                                    "Collapse code".to_string()
                                } else {
                                    format!("Show all {line_count} lines")
                                }
                            }}
                        </span>
                    </button>
                }
            })}

            {(!snippet.annotations.is_empty()).then(|| {
                view! {
                    <dl class="line-notes">
                        {snippet
                            .annotations
                            .iter()
                            .map(|note| {
                                view! {
                                    <div class="line-note-row">
                                        <dt class="line-note-ref">{note.lines}</dt>
                                        <dd class="line-note-text"><RichText text=note.note /></dd>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </dl>
                }
            })}
        </figure>
    }
}
