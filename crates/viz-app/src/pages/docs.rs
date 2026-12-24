use crate::components::cell_strip::CellStrip;
use crate::components::code_block::{CodeEditorCard, RichText, TermSelection};
use crate::components::graph_stage::GraphStage;
use crate::components::icons::{
    IconArrowLeft, IconArrowRight, IconBook, IconChevronDown, IconCode, IconCompass, IconCpu,
    IconLayers, IconLightbulb, IconList, IconPlay, IconSearch, IconShield, IconX,
};
use crate::routes::AppLink;
use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};
use viz_core::docs::glossary::{DocTerm, TERMS, find_term};
use viz_core::docs::{
    CalloutKind, DocChapter, PARTS, StudyPart, all_chapters, chapter_live_links,
    chapter_matches_query, chapter_neighbors, find_chapter,
};
use viz_core::engine::graph::{GraphEdge, GraphNode, GraphPacket, GraphScene, NodeTone};
use viz_core::engine::strip::{CellStripScene, CellTone, StripCell, StripPointer};

fn part_icon(part: StudyPart) -> impl IntoView {
    match part {
        StudyPart::Foundations => view! { <IconLayers /> }.into_any(),
        StudyPart::Core => view! { <IconCpu /> }.into_any(),
        StudyPart::App => view! { <IconBook /> }.into_any(),
        StudyPart::Engineering => view! { <IconShield /> }.into_any(),
    }
}

fn is_code_like_term(term: &str) -> bool {
    term.starts_with('.')
        || term.contains("::")
        || term.contains('<')
        || term.contains('>')
        || term.contains('(')
        || term.contains(')')
        || term.contains('[')
        || term.contains('&')
        || term.contains('!')
        || term.contains('_')
        || term.contains('`')
}

fn encode_query_value(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for byte in raw.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else if byte == b' ' {
            out.push('+');
        } else {
            out.push('%');
            let hi = (byte >> 4) & 0x0f;
            let lo = byte & 0x0f;
            for nibble in [hi, lo] {
                let ch = if nibble < 10 {
                    (b'0' + nibble) as char
                } else {
                    (b'A' + (nibble - 10)) as char
                };
                out.push(ch);
            }
        }
    }
    out
}

fn display_term(term: &str) -> String {
    if is_code_like_term(term) {
        return term.to_string();
    }
    term.split(' ')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn sample_graph_scene() -> GraphScene {
    GraphScene {
        width: 600.0,
        height: 150.0,
        nodes: vec![
            GraphNode {
                id: "core",
                label: "viz-core".to_string(),
                sublabel: Some("Pure Rust".to_string()),
                x: 84.0,
                y: 78.0,
                tone: NodeTone::Neutral,
            },
            GraphNode {
                id: "timeline",
                label: "Timeline".to_string(),
                sublabel: Some("StepFrame<S>".to_string()),
                x: 296.0,
                y: 78.0,
                tone: NodeTone::Active,
            },
            GraphNode {
                id: "svg",
                label: "SVG Stage".to_string(),
                sublabel: Some("Reactive DOM".to_string()),
                x: 512.0,
                y: 78.0,
                tone: NodeTone::Accent,
            },
        ],
        edges: vec![
            GraphEdge {
                id: "e1",
                from: "core",
                to: "timeline",
                label: Some("simulate".to_string()),
                curve_offset: -18.0,
                active: true,
            },
            GraphEdge {
                id: "e2",
                from: "timeline",
                to: "svg",
                label: Some("interpolate".to_string()),
                curve_offset: 18.0,
                active: true,
            },
        ],
        packets: vec![
            GraphPacket {
                edge_id: "e1",
                label: "cmd".to_string(),
                progress: 0.48,
                tone: NodeTone::Active,
            },
            GraphPacket {
                edge_id: "e2",
                label: "t=0.5".to_string(),
                progress: 0.52,
                tone: NodeTone::Accent,
            },
        ],
    }
}

fn sample_strip_scene() -> CellStripScene {
    CellStripScene {
        cells: vec![
            StripCell {
                index: 0,
                value: "2".to_string(),
                tone: CellTone::Sorted,
            },
            StripCell {
                index: 1,
                value: "5".to_string(),
                tone: CellTone::Compare,
            },
            StripCell {
                index: 2,
                value: "8".to_string(),
                tone: CellTone::Default,
            },
            StripCell {
                index: 3,
                value: "12".to_string(),
                tone: CellTone::Pivot,
            },
            StripCell {
                index: 4,
                value: "16".to_string(),
                tone: CellTone::Compare,
            },
            StripCell {
                index: 5,
                value: "23".to_string(),
                tone: CellTone::Default,
            },
        ],
        pointers: vec![
            StripPointer {
                label: "L",
                index: 1,
                tone: CellTone::Compare,
            },
            StripPointer {
                label: "mid",
                index: 3,
                tone: CellTone::Pivot,
            },
            StripPointer {
                label: "R",
                index: 4,
                tone: CellTone::Compare,
            },
        ],
        active_window: Some((1, 4)),
    }
}

#[component]
pub fn DocsPage() -> impl IntoView {
    let params = use_params_map();
    let term_selection = TermSelection::new();
    provide_context(term_selection);

    let requested_slug = Memo::new(move |_| params.read().get("slug").unwrap_or_default());

    view! {
        {move || {
            let slug = requested_slug.get();
            if slug.is_empty() {
                view! { <DocsTocPage /> }.into_any()
            } else if slug == "annex" {
                view! { <AnnexPage /> }.into_any()
            } else {
                let chapter = find_chapter(&slug).or_else(|| PARTS.first().and_then(|g| g.chapters.first()));
                match chapter {
                    Some(ch) => view! { <ChapterReaderView chapter=ch /> }.into_any(),
                    None => view! { <DocsTocPage /> }.into_any(),
                }
            }
        }}
    }
}

#[component]
fn AnnexPage() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let filtered_terms = Memo::new(move |_| {
        let q = query.get().trim().to_lowercase();
        let mut terms: Vec<&'static DocTerm> = TERMS
            .iter()
            .filter(|term| {
                if q.is_empty() {
                    return true;
                }
                let search_body = q.chars().count() >= 3;
                term.term.to_lowercase().contains(&q)
                    || (search_body && term.definition.to_lowercase().contains(&q))
                    || (search_body && term.example.to_lowercase().contains(&q))
                    || term
                        .aliases
                        .iter()
                        .any(|alias| alias.to_lowercase().contains(&q))
                    || term.prerequisites.iter().any(|id| id.contains(&q))
                    || find_chapter(term.chapter_slug).is_some_and(|ch| {
                        ch.title.to_lowercase().contains(&q)
                            || ch.short_title.to_lowercase().contains(&q)
                    })
            })
            .collect();
        terms.sort_by_key(|term| term.term.to_lowercase());
        terms
    });

    view! {
        <div class="toc-page container annex-page">
            <header class="toc-header">
                <span class="eyebrow">"Study Guide Annex"</span>
                <h1 class="toc-title">"Concept Index"</h1>
                <p class="toc-subtitle">
                    "Short definitions for tappable terms across the guide. Each card links to the chapter section that teaches the idea in context."
                </p>
                <div class="annex-back-row">
                    <AppLink href="/docs" class="toc-back-link">
                        <IconArrowLeft />
                        <span>"All Chapters"</span>
                    </AppLink>
                </div>
                <div class="docs-search-wrap">
                    <div class="docs-search-bar">
                        <span class="docs-search-icon"><IconSearch /></span>
                        <input
                            type="search"
                            class="docs-search-input"
                            placeholder="Search concepts (e.g. ownership, BFS, cache)"
                            aria-label="Search concept index"
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                        />
                        {move || {
                            (!query.get().trim().is_empty()).then(|| view! {
                                <button
                                    type="button"
                                    class="docs-search-clear"
                                    aria-label="Clear search"
                                    on:click=move |_| query.set(String::new())
                                >
                                    <IconX />
                                </button>
                            })
                        }}
                    </div>
                    <span class="docs-search-count" aria-live="polite">
                        {move || {
                            let count = filtered_terms.get().len();
                            if count == 1 {
                                "1 concept".to_string()
                            } else {
                                format!("{count} concepts")
                            }
                        }}
                    </span>
                </div>
            </header>

            {move || {
                let terms = filtered_terms.get();
                if terms.is_empty() {
                    view! {
                        <div class="docs-search-empty">
                            <p>"No concepts match that search."</p>
                            <button
                                type="button"
                                class="btn"
                                on:click=move |_| query.set(String::new())
                            >
                                <IconList /> "Show all concepts"
                            </button>
                        </div>
                    }
                    .into_any()
                } else {
                    view! {
                        <div class="annex-grid">
                            {terms
                                .into_iter()
                                .map(|term| {
                                    let card_id = format!("term-{}", term.id);
                                    let section_href =
                                        format!("/docs/{}#{}", term.chapter_slug, term.section_id);
                                    let chapter_label = find_chapter(term.chapter_slug).map_or_else(
                                        || term.chapter_slug.to_string(),
                                        |ch| format!("Chapter {} · {}", ch.number, ch.short_title),
                                    );
                                    view! {
                                        <article class="annex-card" id=card_id>
                                            <h2 class="annex-term">{display_term(term.term)}</h2>
                                            {(!term.aliases.is_empty()).then(|| {
                                                view! {
                                                    <p class="annex-aliases">
                                                        <span>"Also: "</span>
                                                        {term
                                                            .aliases
                                                            .iter()
                                                            .enumerate()
                                                            .map(|(idx, alias)| {
                                                                let sep = if idx > 0 { ", " } else { "" };
                                                                if is_code_like_term(alias) {
                                                                    view! {
                                                                        <span>{sep}<code class="inline-code">{*alias}</code></span>
                                                                    }
                                                                    .into_any()
                                                                } else {
                                                                    view! {
                                                                        <span>{format!("{sep}{}", display_term(alias))}</span>
                                                                    }
                                                                    .into_any()
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </p>
                                                }
                                            })}
                                            <p class="annex-def">
                                                <RichText text=term.definition />
                                            </p>
                                            {(!term.example.is_empty()).then(|| {
                                                view! {
                                                    <p class="annex-example">
                                                        <span class="eyebrow">"Example"</span>
                                                        <RichText text=term.example />
                                                    </p>
                                                }
                                            })}
                                            {(!term.prerequisites.is_empty()).then(|| {
                                                view! {
                                                    <div class="annex-prereqs">
                                                        {term
                                                            .prerequisites
                                                            .iter()
                                                            .filter_map(|id| find_term(id))
                                                            .map(|prereq| {
                                                                let href =
                                                                    format!("/docs/annex#term-{}", prereq.id);
                                                                view! {
                                                                    <AppLink href=href class="term-sheet-chip">
                                                                        {display_term(prereq.term)}
                                                                    </AppLink>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </div>
                                                }
                                            })}
                                            <AppLink href=section_href class="annex-chapter-link">
                                                {chapter_label}
                                            </AppLink>
                                        </article>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                    .into_any()
                }
            }}

            <section class="annex-index" aria-label="Chapter concept index">
                <h2 class="annex-index-title">"Chapter concept index"</h2>
                <p class="annex-index-sub">
                    "Every Rust concept card from the chapters, grouped by chapter for quick lookup."
                </p>
                {all_chapters()
                    .iter()
                    .map(|chapter| {
                        let href = format!("/docs/{}", chapter.slug);
                        view! {
                            <details class="annex-index-details">
                                <summary>
                                    <span>{format!("Chapter {} · {}", chapter.number, chapter.short_title)}</span>
                                    <span class="disclosure-chevron"><IconChevronDown /></span>
                                </summary>
                                <div class="annex-index-body">
                                    {chapter
                                        .rust_concepts
                                        .iter()
                                        .map(|concept| {
                                            let label = display_term(concept.term);
                                            view! {
                                                <AppLink href=href.clone() class="annex-index-link">
                                                    {if is_code_like_term(concept.term) {
                                                        view! { <code>{label}</code> }.into_any()
                                                    } else {
                                                        view! { <span>{label}</span> }.into_any()
                                                    }}
                                                </AppLink>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            </details>
                        }
                    })
                    .collect_view()}
            </section>
        </div>
    }
}

#[component]
fn TermSheet() -> impl IntoView {
    let selection = use_context::<TermSelection>();
    let close_ref = NodeRef::<leptos::html::Button>::new();
    Effect::new(move |_| {
        if selection.and_then(|sel| sel.active.get()).is_some()
            && let Some(el) = close_ref.get()
        {
            let _ = el.focus();
        }
    });
    let esc_handle = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape"
            && let Some(sel) = selection
            && sel.active.get_untracked().is_some()
        {
            sel.close();
        }
    });
    on_cleanup(move || esc_handle.remove());
    view! {
        {move || {
            let Some(active) = selection.and_then(|sel| sel.active.get()) else {
                return view! { <span /> }.into_any();
            };
            let close = move |_| {
                if let Some(sel) = selection {
                    sel.close();
                }
            };
            let section_href = format!("/docs/{}#{}", active.chapter_slug, active.section_id);
            view! {
                <div class="term-sheet-backdrop" on:click=close>
                    <section
                        id="term-sheet-dialog"
                        class="term-sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-label=display_term(active.term)
                        on:click=|ev: leptos::ev::MouseEvent| ev.stop_propagation()
                    >
                        <div class="term-sheet-head">
                            <div>
                                <span class="eyebrow">"Concept"</span>
                                <h2 class="term-sheet-title">{display_term(active.term)}</h2>
                            </div>
                            <button
                                type="button"
                                class="term-sheet-close"
                                node_ref=close_ref
                                aria-label="Close concept"
                                on:click=close
                            >
                                <IconX />
                            </button>
                        </div>
                        <p class="term-sheet-def">
                            <RichText text=active.definition />
                        </p>
                        {(!active.example.is_empty()).then(|| {
                            view! {
                                <div class="term-sheet-example">
                                    <span class="eyebrow">"Example"</span>
                                    <p>
                                        <RichText text=active.example />
                                    </p>
                                </div>
                            }
                        })}
                        {(!active.prerequisites.is_empty()).then(|| {
                            view! {
                                <div class="term-sheet-prereqs" on:click=close>
                                    <span class="eyebrow">"Read first"</span>
                                    <div class="term-sheet-chips">
                                        {active
                                            .prerequisites
                                            .iter()
                                            .filter_map(|id| find_term(id))
                                            .map(|prereq| {
                                                let href = format!("/docs/annex#term-{}", prereq.id);
                                                view! {
                                                    <AppLink href=href class="term-sheet-chip">
                                                        {display_term(prereq.term)}
                                                    </AppLink>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                </div>
                            }
                        })}
                        <div class="term-sheet-actions" on:click=close>
                            <AppLink href=section_href class="btn btn-primary">
                                <IconArrowRight /> "Read the section"
                            </AppLink>
                        </div>
                    </section>
                </div>
            }
            .into_any()
        }}
    }
}

#[component]
fn LifecycleSteps() -> impl IntoView {
    let steps: [(&str, &str, &str); 5] = [
        (
            "1",
            "HTML shell + theme script",
            "The saved theme or system preference sets data-theme before the app appears.",
        ),
        (
            "2",
            "CSS + JavaScript loader",
            "Styles load, then the loader fetches the WASM module.",
        ),
        (
            "3",
            "Rust main()",
            "Debug builds install the panic hook, then Leptos mounts App into the body.",
        ),
        (
            "4",
            "App shell",
            "Theme and code-language context are provided; Router and ErrorBoundary wrap the routes.",
        ),
        (
            "5",
            "Route + timeline",
            "The selected topic runs pure viz-core simulation and updates subscribed DOM nodes.",
        ),
    ];
    view! {
        <ol class="lifecycle-steps" aria-label="App boot steps">
            {steps
                .iter()
                .map(|(num, title, detail)| {
                    view! {
                        <li class="lifecycle-step">
                            <span class="lifecycle-num">{*num}</span>
                            <div>
                                <strong>{*title}</strong>
                                <p>{*detail}</p>
                            </div>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}

#[component]
fn DocsTocPage() -> impl IntoView {
    let query_map = use_query_map();
    let initial_q = query_map.get_untracked().get("q").unwrap_or_default();
    let query = RwSignal::new(initial_q);
    Effect::new(move |_| {
        let next_q = query_map.get().get("q").unwrap_or_default();
        query.set(next_q);
    });

    let filtered_parts = Memo::new(move |_| {
        let q = query.get();
        PARTS
            .iter()
            .filter_map(|group| {
                let matched: Vec<&'static DocChapter> = group
                    .chapters
                    .iter()
                    .filter(|ch| chapter_matches_query(ch, &q))
                    .collect();
                if matched.is_empty() {
                    None
                } else {
                    Some((group.part, matched))
                }
            })
            .collect::<Vec<_>>()
    });

    let match_count = Memo::new(move |_| {
        filtered_parts.with(|parts| parts.iter().map(|(_, chs)| chs.len()).sum::<usize>())
    });

    view! {
        <div class="toc-page container">
            <header class="toc-header">
                <span class="eyebrow">"Study Guide · Table of Contents"</span>
                <h1 class="toc-title">"Inside Viz Learner"</h1>
                <p class="toc-subtitle">
                    {format!(
                        "A high-level to low-level walkthrough of the entire Rust, WebAssembly, SVG, and CI/CD codebase—organized into {} parts and {} chapters.",
                        PARTS.len(),
                        all_chapters().len()
                    )}
                </p>

                <div class="annex-back-row">
                    <AppLink href="/docs/annex" class="toc-back-link">
                        <IconBook />
                        <span>"Concept Annex"</span>
                    </AppLink>
                </div>

                <div class="docs-search-wrap">
                    <div class="docs-search-bar">
                        <span class="docs-search-icon"><IconSearch /></span>
                        <input
                            type="search"
                            class="docs-search-input"
                            placeholder="Search titles, files, or concepts (e.g. Rc, proptest, CSP, player.rs)"
                            aria-label="Search study guide"
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                        />
                        {move || {
                            (!query.get().trim().is_empty()).then(|| view! {
                                <button
                                    type="button"
                                    class="docs-search-clear"
                                    aria-label="Clear search"
                                    on:click=move |_| query.set(String::new())
                                >
                                    <IconX />
                                </button>
                            })
                        }}
                    </div>
                    <span class="docs-search-count" aria-live="polite">
                        {move || {
                            if query.get().trim().is_empty() {
                                String::new()
                            } else {
                                let count = match_count.get();
                                if count == 1 {
                                    "1 matching chapter".to_string()
                                } else {
                                    format!("{count} matching chapters")
                                }
                            }
                        }}
                    </span>
                </div>
            </header>

            <div class="toc-parts">
                {move || {
                    let parts = filtered_parts.get();
                    if parts.is_empty() {
                        return view! {
                            <div class="docs-search-empty">
                                <p>"No matching chapters."</p>
                                <button
                                    type="button"
                                    class="btn"
                                    on:click=move |_| query.set(String::new())
                                >
                                    <IconList /> "Show all chapters"
                                </button>
                            </div>
                        }
                        .into_any();
                    }

                    parts
                        .into_iter()
                        .map(|(part, chapters)| {
                            view! {
                                <section class="toc-part">
                                    <div class="toc-part-head">
                                        <div class="toc-part-title-row">
                                            <span class="toc-part-icon">{part_icon(part)}</span>
                                            <div>
                                                <span class="eyebrow">{part.roman()}</span>
                                                <h2 class="toc-part-title">{part.title()}</h2>
                                            </div>
                                        </div>
                                        <p class="toc-part-summary">{part.summary()}</p>
                                    </div>
                                    <div class="toc-grid">
                                        {chapters
                                            .into_iter()
                                            .map(|ch| {
                                                let href = format!("/docs/{}", ch.slug);
                                                view! {
                                                    <AppLink href=href class="toc-card">
                                                        <div class="toc-card-top">
                                                            <span class="toc-ch-num">{format!("Chapter {}", ch.number)}</span>
                                                        </div>
                                                        <h3 class="toc-card-title"><RichText text=ch.title /></h3>
                                                        <p class="toc-card-sub"><RichText text=ch.subtitle /></p>
                                                        <div class="toc-files">
                                                            {ch.files
                                                                .iter()
                                                                .take(3)
                                                                .map(|f| view! {
                                                                    <code class="file-chip">
                                                                        <IconCode />
                                                                        <span>{*f}</span>
                                                                    </code>
                                                                })
                                                                .collect_view()}
                                                            {(ch.files.len() > 3).then(|| {
                                                                let extra = ch.files.len() - 3;
                                                                let label = if extra == 1 {
                                                                    "+1 more file".to_string()
                                                                } else {
                                                                    format!("+{extra} more files")
                                                                };
                                                                view! {
                                                                    <span class="file-chip file-chip-more">
                                                                        {label}
                                                                    </span>
                                                                }
                                                            })}
                                                        </div>
                                                    </AppLink>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                </section>
                            }
                        })
                        .collect_view()
                        .into_any()
                }}
            </div>
        </div>
    }
}

#[component]
fn ChapterReaderView(chapter: &'static DocChapter) -> impl IntoView {
    let (prev_ch, next_ch) = chapter_neighbors(chapter.slug);
    let live_links = chapter_live_links(chapter.slug);
    let is_primitives = chapter.slug == "primitives";
    let concepts_open = web_sys::window()
        .and_then(|window| window.inner_width().ok())
        .and_then(|width| width.as_f64())
        .is_none_or(|width| width >= 680.0);
    let graph_scene = Signal::derive(sample_graph_scene);
    let strip_scene = Signal::derive(sample_strip_scene);

    let sidebar_nav = move || {
        PARTS
            .iter()
            .map(|group| {
                view! {
                    <div class="docs-sidebar-group">
                        <span class="docs-part-label">
                            {part_icon(group.part)}
                            <span>{format!("{} · {}", group.part.roman(), group.part.title())}</span>
                        </span>
                        <div class="docs-group-links">
                            {group
                                .chapters
                                .iter()
                                .map(|ch| {
                                    let href = format!("/docs/{}", ch.slug);
                                    let is_active = ch.slug == chapter.slug;
                                    let cls = if is_active {
                                        "docs-chapter-link docs-chapter-link-active"
                                    } else {
                                        "docs-chapter-link"
                                    };
                                    view! {
                                        <AppLink href=href class=cls current=is_active>
                                            <span class="docs-chapter-num">{ch.number}</span>
                                            <span>{ch.short_title}</span>
                                        </AppLink>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                }
            })
            .collect_view()
    };

    view! {
        <div class="docs-layout container">
            <aside class="docs-sidebar" aria-label="Study Guide Table of Contents">
                <AppLink href="/docs" class="toc-back-link">
                    <IconArrowLeft />
                    <span>"All Chapters"</span>
                </AppLink>
                <AppLink href="/docs/annex" class="toc-back-link">
                    <IconBook />
                    <span>"Concept Annex"</span>
                </AppLink>
                <div class="docs-desktop-nav">
                    {sidebar_nav()}
                </div>
                <details class="docs-mobile-nav">
                    <summary class="docs-mobile-summary">
                        <span class="docs-mobile-summary-left">
                            <IconList />
                            <span>{format!("{} · {}", chapter.number, chapter.short_title)}</span>
                        </span>
                        <span class="disclosure-chevron"><IconChevronDown /></span>
                    </summary>
                    <div class="docs-mobile-body">
                        {sidebar_nav()}
                    </div>
                </details>
            </aside>

            <article class="docs-article">
                <header class="docs-header">
                    <span class="eyebrow">
                        {format!("{} · Chapter {}", chapter.part.roman(), chapter.number)}
                    </span>
                    <h1 class="docs-title"><RichText text=chapter.title /></h1>
                    <p class="docs-subtitle"><RichText text=chapter.subtitle /></p>

                    <div class="files-row" aria-label="Source files covered">
                        {chapter
                            .files
                            .iter()
                            .map(|f| view! {
                                <code class="file-chip">
                                    <IconCode />
                                    <span>{*f}</span>
                                </code>
                            })
                            .collect_view()}
                    </div>

                    <div class="tag-row">
                        {chapter
                            .cs_tags
                            .iter()
                            .map(|tag| {
                                let href = format!("/docs?q={}", encode_query_value(tag));
                                view! {
                                    <AppLink href=href class="cs-tag cs-tag-link">
                                        {*tag}
                                    </AppLink>
                                }
                            })
                            .collect_view()}
                    </div>
                </header>

                {(!live_links.is_empty()).then(|| {
                    view! {
                        <nav class="live-links-bar" aria-label="Live examples">
                            <span class="eyebrow live-links-label">"Try live"</span>
                            <div class="live-links-row">
                                {live_links
                                    .iter()
                                    .map(|link| {
                                        view! {
                                            <AppLink href=link.href class="live-link-chip">
                                                <IconPlay />
                                                <span>{link.label}</span>
                                            </AppLink>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </nav>
                    }
                })}

                {(!chapter.rust_concepts.is_empty()).then(|| {
                    view! {
                        <details
                            class="concepts-card"
                            aria-label="Rust concepts introduced"
                            open=concepts_open
                        >
                            <summary class="card-kicker-row concepts-summary">
                                <span class="concepts-summary-left">
                                    <IconCode />
                                    <span class="eyebrow">"Rust Concepts in This Chapter"</span>
                                </span>
                                <span class="disclosure-chevron"><IconChevronDown /></span>
                            </summary>
                            <dl class="concepts-grid">
                                {chapter
                                    .rust_concepts
                                    .iter()
                                    .map(|c| {
                                        view! {
                                            <div class="concept-item">
                                                <dt><code>{c.term}</code></dt>
                                                <dd><RichText text=c.meaning with_terms=true /></dd>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </dl>
                        </details>
                    }
                })}

                {(chapter.sections.len() > 1).then(|| {
                    view! {
                        <nav class="section-toc" aria-label="On this page">
                            <div class="card-kicker-row section-toc-head">
                                <IconList />
                                <span class="section-toc-label">"On this page"</span>
                            </div>
                            <ul class="section-toc-list">
                                {chapter
                                    .sections
                                    .iter()
                                    .map(|sec| {
                                        let anchor = format!("#{}", sec.id);
                                        view! {
                                            <li>
                                                <a href=anchor class="section-toc-link">
                                                    <RichText text=sec.heading />
                                                </a>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        </nav>
                    }
                })}

                <div class="docs-body">
                    {chapter
                        .sections
                        .iter()
                        .enumerate()
                        .map(|(sec_idx, sec)| {
                            let show_graph = is_primitives && sec_idx == 0;
                            let show_strip = is_primitives && sec_idx == 1;
                            let show_lifecycle = chapter.slug == "big-picture" && sec.id == "lifecycle";
                            view! {
                                <section class="docs-section" id=sec.id>
                                    <h2><RichText text=sec.heading /></h2>
                                    {sec.paragraphs
                                        .iter()
                                        .map(|p| view! { <p><RichText text=*p with_terms=true /></p> })
                                        .collect_view()}

                                    {show_lifecycle.then(|| view! { <LifecycleSteps /> })}

                                    {show_graph.then(|| view! {
                                        <div class="docs-demo">
                                            <GraphStage
                                                scene=graph_scene
                                                aria_label="Architecture packet flow diagram"
                                            />
                                        </div>
                                    })}

                                    {show_strip.then(|| view! {
                                        <div class="docs-demo">
                                            <CellStrip
                                                scene=strip_scene
                                                aria_label="Indexed cell strip with pointers"
                                            />
                                        </div>
                                    })}

                                    {sec.callout.map(|callout| {
                                        let (callout_class, icon) = match callout.kind {
                                            CalloutKind::CsConcept => (
                                                "callout callout-concept",
                                                view! { <IconLightbulb /> }.into_any(),
                                            ),
                                            CalloutKind::DesignChoice => (
                                                "callout callout-design",
                                                view! { <IconCompass /> }.into_any(),
                                            ),
                                        };
                                        view! {
                                            <div class=callout_class>
                                                <div class="callout-head">
                                                    <span class="callout-icon">{icon}</span>
                                                    <strong class="callout-title"><RichText text=callout.title /></strong>
                                                </div>
                                                <p class="callout-body"><RichText text=callout.body with_terms=true /></p>
                                            </div>
                                        }
                                    })}

                                    {sec.snippets
                                        .iter()
                                        .map(|snippet| {
                                            view! { <CodeEditorCard snippet=*snippet /> }
                                        })
                                        .collect_view()}
                                </section>
                            }
                        })
                        .collect_view()}
                </div>

                <TermSheet />

                <nav class="docs-pager" aria-label="Chapter pagination">
                    {prev_ch.map(|prev| {
                        let href = format!("/docs/{}", prev.slug);
                        view! {
                            <AppLink href=href class="pager-link">
                                <span class="pager-label pager-label-row">
                                    <IconArrowLeft />
                                    <span>"Previous"</span>
                                </span>
                                <span class="pager-title">{format!("{} · {}", prev.number, prev.short_title)}</span>
                            </AppLink>
                        }
                    })}
                    {next_ch.map(|next| {
                        let href = format!("/docs/{}", next.slug);
                        view! {
                            <AppLink href=href class="pager-link pager-link-next">
                                <span class="pager-label pager-label-row pager-label-right">
                                    <span>"Next"</span>
                                    <IconArrowRight />
                                </span>
                                <span class="pager-title">{format!("{} · {}", next.number, next.short_title)}</span>
                            </AppLink>
                        }
                    })}
                </nav>
            </article>
        </div>
    }
}
