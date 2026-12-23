use crate::routes::AppLink;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use viz_core::docs::chapters::CHAPTERS;
use viz_core::docs::{CalloutKind, chapter_index, find_chapter};

#[component]
pub fn DocsPage() -> impl IntoView {
    let params = use_params_map();

    let current_chapter = Memo::new(move |_| {
        let slug = params.read().get("slug").unwrap_or_default();
        if slug.is_empty() {
            CHAPTERS.first()
        } else {
            find_chapter(&slug).or_else(|| CHAPTERS.first())
        }
    });

    view! {
        <div class="docs-layout container">
            <aside class="docs-sidebar" aria-label="Chapters">
                <nav class="docs-chapter-list">
                    {CHAPTERS
                        .iter()
                        .map(|ch| {
                            let href = format!("/docs/{}", ch.slug);
                            let slug = ch.slug;
                            let is_active = move || {
                                current_chapter.get().is_some_and(|curr| curr.slug == slug)
                            };
                            view! {
                                <AppLink
                                    href=href
                                    class=move || {
                                        if is_active() {
                                            "docs-chapter-link docs-chapter-link-active"
                                        } else {
                                            "docs-chapter-link"
                                        }
                                    }
                                >
                                    <span class="docs-chapter-num">{ch.number}</span>
                                    <span>{ch.short_title}</span>
                                </AppLink>
                            }
                        })
                        .collect_view()}
                </nav>
            </aside>

            <article class="docs-article">
                {move || {
                    let Some(chapter) = current_chapter.get() else {
                        return view! { <p>"No chapters available."</p> }.into_any();
                    };
                    let idx = chapter_index(chapter.slug).unwrap_or(0);
                    let prev_ch = idx.checked_sub(1).and_then(|i| CHAPTERS.get(i));
                    let next_ch = CHAPTERS.get(idx + 1);

                    view! {
                        <header class="docs-header">
                            <span class="eyebrow">{format!("Chapter {}", chapter.number)}</span>
                            <h1 class="docs-title">{chapter.title}</h1>
                            <p class="docs-subtitle">{chapter.subtitle}</p>
                            <div class="tag-row">
                                {chapter
                                    .cs_tags
                                    .iter()
                                    .map(|tag| view! { <span class="cs-tag">{*tag}</span> })
                                    .collect_view()}
                            </div>
                        </header>

                        <div class="docs-body">
                            {chapter
                                .sections
                                .iter()
                                .map(|sec| {
                                    view! {
                                        <section class="docs-section">
                                            <h2>{sec.heading}</h2>
                                            {sec.paragraphs
                                                .iter()
                                                .map(|p| view! { <p>{*p}</p> })
                                                .collect_view()}

                                            {sec.callout.map(|callout| {
                                                let callout_class = match callout.kind {
                                                    CalloutKind::CsConcept => "callout callout-concept",
                                                    CalloutKind::DesignChoice => "callout callout-design",
                                                };
                                                view! {
                                                    <div class=callout_class>
                                                        <strong class="callout-title">{callout.title}</strong>
                                                        <p class="callout-body">{callout.body}</p>
                                                    </div>
                                                }
                                            })}

                                            {sec.snippet.map(|snippet| {
                                                view! {
                                                    <figure class="code-card">
                                                        <figcaption class="code-card-label">{snippet.label}</figcaption>
                                                        <pre class="code-block"><code>{snippet.code}</code></pre>
                                                    </figure>
                                                }
                                            })}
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
                                        <span class="pager-label">"← Previous"</span>
                                        <span class="pager-title">{format!("{} · {}", prev.number, prev.short_title)}</span>
                                    </AppLink>
                                }
                            })}
                            {next_ch.map(|next| {
                                let href = format!("/docs/{}", next.slug);
                                view! {
                                    <AppLink href=href class="pager-link pager-link-next">
                                        <span class="pager-label">"Next →"</span>
                                        <span class="pager-title">{format!("{} · {}", next.number, next.short_title)}</span>
                                    </AppLink>
                                }
                            })}
                        </nav>
                    }.into_any()
                }}
            </article>
        </div>
    }
}
