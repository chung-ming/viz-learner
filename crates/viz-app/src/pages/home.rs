use crate::routes::AppLink;
use leptos::prelude::*;
use viz_core::topics::{TOPICS, TopicCategory, TopicStatus};

#[component]
pub fn HomePage() -> impl IntoView {
    let selected_category = RwSignal::new(TopicCategory::All);

    let filtered_topics = Memo::new(move |_| {
        let cat = selected_category.get();
        TOPICS
            .iter()
            .copied()
            .filter(|topic| cat == TopicCategory::All || topic.category == cat)
            .collect::<Vec<_>>()
    });

    view! {
        <div class="home-page container">
            <section class="catalog-section" aria-label="Topics">
                <div class="pill-strip" role="tablist" aria-label="Category">
                    {TopicCategory::FILTERS
                        .iter()
                        .copied()
                        .map(|cat| {
                            let is_active = move || selected_category.get() == cat;
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    aria-selected=move || if is_active() { "true" } else { "false" }
                                    class=move || if is_active() { "pill pill-active" } else { "pill" }
                                    on:click=move |_| selected_category.set(cat)
                                >
                                    {cat.label()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <div class="topic-grid">
                    {move || {
                        filtered_topics
                            .get()
                            .into_iter()
                            .map(|topic| {
                                if topic.status == TopicStatus::Live {
                                    view! {
                                        <AppLink href=topic.route class="topic-card topic-card-live">
                                            <div class="topic-card-top">
                                                <span class="badge badge-live">{topic.category.label()}</span>
                                            </div>
                                            <h2 class="topic-card-title">{topic.title}</h2>
                                            <p class="topic-card-summary">{topic.summary}</p>
                                        </AppLink>
                                    }.into_any()
                                } else {
                                    view! {
                                        <article class="topic-card topic-card-planned" aria-disabled="true">
                                            <div class="topic-card-top">
                                                <span class="badge badge-planned">"Planned"</span>
                                            </div>
                                            <h2 class="topic-card-title">{topic.title}</h2>
                                            <p class="topic-card-summary">{topic.summary}</p>
                                        </article>
                                    }.into_any()
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </section>
        </div>
    }
}
