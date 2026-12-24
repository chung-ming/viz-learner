use crate::components::copy_button::CopyButton;
use crate::components::icons::{IconChevronDown, IconCode};
use leptos::prelude::*;
use std::collections::HashSet;
use viz_core::docs::CodeSnippet;
use viz_core::docs::glossary::{DocTerm, TERMS, find_term_by_label};
use viz_core::docs::highlight::highlight_lines;
use viz_core::docs::inline::{InlineSpan, parse_inline_spans};

const COLLAPSE_THRESHOLD: usize = 12;
const PREVIEW_LINES: usize = 8;

/// Shared state for the term sheet: active term and focus-return target.
#[derive(Clone, Copy)]
pub struct TermSheetState {
    pub active: RwSignal<Option<&'static DocTerm>>,
    pub opener: RwSignal<Option<web_sys::HtmlElement>>,
}

impl TermSheetState {
    #[must_use]
    pub fn new() -> Self {
        Self {
            active: RwSignal::new(None),
            opener: RwSignal::new(None),
        }
    }

    pub fn open(&self, term: &'static DocTerm, ev: leptos::ev::MouseEvent) {
        use wasm_bindgen::JsCast;
        let opener_el = ev
            .current_target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok());
        self.opener.set(opener_el);
        self.active.set(Some(term));
    }

    pub fn close(&self) {
        self.active.set(None);
        if let Some(el) = self.opener.get_untracked() {
            let _ = el.focus();
            self.opener.set(None);
        }
    }
}

impl Default for TermSheetState {
    fn default() -> Self {
        Self::new()
    }
}

pub type TermSelection = TermSheetState;

enum RichSegment<'a> {
    Plain(&'a str),
    Code(&'a str),
    Strong(&'a str),
    Term(&'static DocTerm, &'a str, bool),
}

fn push_plain_terms<'a>(
    text: &'a str,
    seen: &mut HashSet<&'static str>,
    segments: &mut Vec<RichSegment<'a>>,
) {
    let mut rest = text;
    while !rest.is_empty() {
        let lower = rest.to_lowercase();
        let mut best: Option<(usize, usize, &'static DocTerm)> = None;
        for term in TERMS
            .iter()
            .filter(|term| term.plain_match && !seen.contains(term.id))
        {
            let needle = term.term.to_lowercase();
            if needle.is_empty() {
                continue;
            }
            let mut search_from = 0usize;
            while search_from < lower.len() {
                let Some(rel) = lower.get(search_from..).and_then(|s| s.find(&needle)) else {
                    break;
                };
                let start = search_from + rel;
                let end = start + needle.len();
                let before_ok = rest
                    .get(..start)
                    .and_then(|before| before.chars().last())
                    .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
                let after_ok = rest
                    .get(end..)
                    .and_then(|after| after.chars().next())
                    .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
                if before_ok && after_ok && rest.get(start..end).is_some() {
                    let is_better = match best {
                        None => true,
                        Some((best_start, best_len, _)) => {
                            start < best_start || (start == best_start && needle.len() > best_len)
                        }
                    };
                    if is_better {
                        best = Some((start, needle.len(), term));
                    }
                    break;
                }
                search_from = start + 1;
            }
        }
        let Some((start, len, term)) = best else {
            segments.push(RichSegment::Plain(rest));
            break;
        };
        if start > 0
            && let Some(before) = rest.get(..start)
        {
            segments.push(RichSegment::Plain(before));
        }
        if let Some(label) = rest.get(start..start + len) {
            segments.push(RichSegment::Term(term, label, false));
        }
        seen.insert(term.id);
        rest = rest.get(start + len..).unwrap_or("");
    }
}

/// Renders inline `` `code` `` and `**bold**` spans as styled HTML elements
/// instead of raw markdown characters. With `with_terms`, the first matching
/// glossary term in each text becomes a tappable concept button.
#[component]
pub fn RichText(text: &'static str, #[prop(optional)] with_terms: bool) -> impl IntoView {
    let term_selection = use_context::<TermSelection>();
    let spans = parse_inline_spans(text);
    let mut seen: HashSet<&'static str> = HashSet::new();
    let mut segments: Vec<RichSegment<'_>> = Vec::new();
    for span in spans {
        match span {
            InlineSpan::Plain(s) => {
                if with_terms {
                    push_plain_terms(s, &mut seen, &mut segments);
                } else {
                    segments.push(RichSegment::Plain(s));
                }
            }
            InlineSpan::Code(c) => {
                let term = if with_terms {
                    find_term_by_label(c).filter(|term| seen.insert(term.id))
                } else {
                    None
                };
                match term {
                    Some(term) => segments.push(RichSegment::Term(term, c, true)),
                    None => segments.push(RichSegment::Code(c)),
                }
            }
            InlineSpan::Strong(s) => segments.push(RichSegment::Strong(s)),
        }
    }

    view! {
        {segments
            .into_iter()
            .map(|segment| match segment {
                RichSegment::Plain(s) => view! { <span>{s}</span> }.into_any(),
                RichSegment::Code(c) => view! { <code class="inline-code">{c}</code> }.into_any(),
                RichSegment::Strong(s) => view! { <strong>{s}</strong> }.into_any(),
                RichSegment::Term(term, label, code_style) => {
                    if let Some(selection) = term_selection {
                        let class = if code_style {
                            "inline-code term-link term-link-code"
                        } else {
                            "term-link"
                        };
                        let is_open = move || {
                            selection.active.get().is_some_and(|active| active.id == term.id)
                        };
                        view! {
                            <button
                                type="button"
                                class=class
                                aria-haspopup="dialog"
                                aria-controls="term-sheet-dialog"
                                aria-expanded=move || if is_open() { "true" } else { "false" }
                                on:click=move |ev| selection.open(term, ev)
                            >
                                {label}
                            </button>
                        }
                        .into_any()
                    } else if code_style {
                        view! { <code class="inline-code">{label}</code> }.into_any()
                    } else {
                        view! { <span class="term-static">{label}</span> }.into_any()
                    }
                }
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

    let get_copy_text = Callback::new(move |()| code_text.to_string());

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
                    <CopyButton get_text=get_copy_text copied=copied />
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
