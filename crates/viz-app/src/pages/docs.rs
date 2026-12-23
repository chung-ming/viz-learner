use crate::components::cell_strip::CellStrip;
use crate::components::code_block::{CodeEditorCard, RichText};
use crate::components::graph_stage::GraphStage;
use crate::components::icons::{
    IconArrowLeft, IconArrowRight, IconBook, IconChevronDown, IconCode, IconCompass, IconCpu,
    IconLayers, IconLightbulb, IconList, IconPlay, IconSearch, IconShield,
};
use crate::routes::AppLink;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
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

    let requested_slug = Memo::new(move |_| params.read().get("slug").unwrap_or_default());

    view! {
        {move || {
            let slug = requested_slug.get();
            if slug.is_empty() {
                view! { <DocsTocPage /> }.into_any()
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
fn DocsTocPage() -> impl IntoView {
    let query = RwSignal::new(String::new());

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
                                    on:click=move |_| query.set(String::new())
                                >
                                    "Clear"
                                </button>
                            })
                        }}
                    </div>
                    {move || {
                        (!query.get().trim().is_empty()).then(|| {
                            let count = match_count.get();
                            let label = if count == 1 {
                                "1 matching chapter".to_string()
                            } else {
                                format!("{count} matching chapters")
                            };
                            view! { <span class="docs-search-count">{label}</span> }
                        })
                    }}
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
                                    "Show all chapters"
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
                                        <AppLink href=href class=cls>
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
                <div class="docs-desktop-nav">
                    {sidebar_nav()}
                </div>
                <details class="docs-mobile-nav">
                    <summary class="docs-mobile-summary">
                        <span class="docs-mobile-summary-left">
                            <IconList />
                            <span>{format!("{} · {}", chapter.number, chapter.short_title)}</span>
                        </span>
                        <IconChevronDown />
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
                            .map(|tag| view! { <span class="cs-tag">{*tag}</span> })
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
                        <section class="concepts-card" aria-label="Rust concepts introduced">
                            <div class="card-kicker-row">
                                <IconCode />
                                <span class="eyebrow">"Rust Concepts in This Chapter"</span>
                            </div>
                            <dl class="concepts-grid">
                                {chapter
                                    .rust_concepts
                                    .iter()
                                    .map(|c| {
                                        view! {
                                            <div class="concept-item">
                                                <dt><code>{c.term}</code></dt>
                                                <dd><RichText text=c.meaning /></dd>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </dl>
                        </section>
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
                            view! {
                                <section class="docs-section" id=sec.id>
                                    <h2><RichText text=sec.heading /></h2>
                                    {sec.paragraphs
                                        .iter()
                                        .map(|p| view! { <p><RichText text=*p /></p> })
                                        .collect_view()}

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
                                                <p class="callout-body"><RichText text=callout.body /></p>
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
