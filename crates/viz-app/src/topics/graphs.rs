use crate::components::graph_stage::GraphStage;
use crate::components::playback_dock::PlaybackDock;
use crate::engine::player::PlayerController;
use crate::topics::shared::{CodeCard, InfoCard, PseudocodeCard, query_param, replace_topic_query};
use leptos::prelude::*;
use viz_core::code_examples::graphs_code;
use viz_core::engine::graph::GraphScene;
use viz_core::engine::timeline::Timeline;
use viz_core::topics::graphs::{GraphAlgorithm, build_graphs_timeline};

#[component]
pub fn GraphsPage() -> impl IntoView {
    let initial_algorithm = query_param("algo")
        .and_then(|raw| GraphAlgorithm::from_slug(&raw))
        .unwrap_or(GraphAlgorithm::NumberOfIslands);
    let initial_step = query_param("step")
        .and_then(|raw| raw.parse::<usize>().ok())
        .unwrap_or(0);
    let algorithm = RwSignal::new(initial_algorithm);

    let timeline = Memo::new(move |_| build_graphs_timeline(algorithm.get()));
    let total_steps = Signal::derive(move || timeline.with(Timeline::len));
    let player = PlayerController::new(total_steps);
    if initial_step > 0 {
        player
            .step_index
            .set(initial_step.min(total_steps.get_untracked().saturating_sub(1)));
    }

    Effect::new(move |_| {
        let algo = algorithm.get();
        let step = player.step_index.get();
        let playing = player.is_playing.get();
        if !playing {
            replace_topic_query(algo.slug(), step);
        }
    });

    let reset_playback = move || player.reset();
    let current_frame = Memo::new(move |_| {
        let idx = player.step_index.get();
        timeline.with(|tl| tl.frame_clamped(idx).cloned())
    });
    let graph_scene = Signal::derive(move || {
        current_frame.get().map_or_else(
            || GraphScene {
                width: 700.0,
                height: 420.0,
                nodes: Vec::new(),
                edges: Vec::new(),
                packets: Vec::new(),
            },
            |frame| frame.state.scene,
        )
    });
    let pseudocode_lines = Signal::derive(move || algorithm.get().pseudocode().to_vec());
    let active_line =
        Signal::derive(move || current_frame.get().and_then(|frame| frame.pseudocode_line));
    let state_entries = Signal::derive(move || {
        let Some(frame) = current_frame.get() else {
            return Vec::<(&'static str, String)>::new();
        };
        frame
            .state
            .info
            .iter()
            .map(|entry| (entry.label, entry.value.clone()))
            .collect::<Vec<_>>()
    });
    let complexity_entries = Signal::derive(move || {
        let algo = algorithm.get();
        vec![
            ("Pattern", algo.pattern().to_string()),
            ("Time", algo.time_complexity().to_string()),
            ("Space", algo.space_complexity().to_string()),
        ]
    });

    view! {
        <div class="studio-page">
            <div class="container studio-container">
                <h1 class="studio-title">{move || algorithm.get().name()}</h1>
                <p class="studio-insight">{move || algorithm.get().insight()}</p>

                <div class="pill-strip" role="tablist" aria-label="Graph algorithm">
                    {GraphAlgorithm::ALL
                        .iter()
                        .copied()
                        .map(|algo| {
                            let active = move || algorithm.get() == algo;
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    aria-selected=move || if active() { "true" } else { "false" }
                                    class=move || if active() { "pill pill-active" } else { "pill" }
                                    on:click=move |_| {
                                        algorithm.set(algo);
                                        reset_playback();
                                    }
                                >
                                    {algo.short_name()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <div class="studio-grid">
                    <div class="studio-primary">
                        <section class="stage-card" aria-label="Graph stage">
                            <div class="stage-meta-bar">
                                <span class="phase-pill">
                                    {move || {
                                        current_frame
                                            .get()
                                            .map_or("Initial", |frame| frame.phase)
                                    }}
                                </span>
                                <div class="metrics-group">
                                    <span>
                                        {move || {
                                            let visited = current_frame
                                                .get()
                                                .map_or(0, |frame| frame.state.visited);
                                            format!("Visited: {visited}")
                                        }}
                                    </span>
                                    <span>
                                        {move || {
                                            let scans = current_frame
                                                .get()
                                                .map_or(0, |frame| frame.state.scans);
                                            format!("Scans: {scans}")
                                        }}
                                    </span>
                                    <span>
                                        {move || {
                                            current_frame.get().map_or_else(
                                                || "—".to_string(),
                                                |frame| frame.state.answer.clone(),
                                            )
                                        }}
                                    </span>
                                </div>
                            </div>
                            <GraphStage scene=graph_scene aria_label="Graph traversal stage" />
                            <div class="legend-row" aria-label="Legend">
                                <span class="legend-item"><i class="swatch swatch-compare" />"Active / packet"</span>
                                <span class="legend-item"><i class="swatch swatch-pivot" />"Frontier"</span>
                                <span class="legend-item"><i class="swatch swatch-sorted" />"Settled / answer"</span>
                                <span class="legend-item"><i class="swatch swatch-swap" />"Important state"</span>
                            </div>
                        </section>

                        <section class="narration-card" aria-live="polite">
                            <p class="narration-text">
                                {move || {
                                    current_frame
                                        .get()
                                        .map_or_else(String::new, |frame| frame.narration)
                                }}
                            </p>
                        </section>
                    </div>

                    <aside class="studio-secondary">
                        <section class="complexity-card">
                            <span class="eyebrow">
                                {move || {
                                    current_frame.get().map_or_else(
                                        || algorithm.get().frontier_kind().label(),
                                        |frame| frame.state.frontier_kind.label(),
                                    )
                                }}
                            </span>
                            {move || {
                                let entries = current_frame
                                    .get()
                                    .map(|frame| frame.state.frontier)
                                    .unwrap_or_default();
                                if entries.is_empty() {
                                    view! {
                                        <p class="side-note">"Frontier is empty at this step."</p>
                                    }
                                    .into_any()
                                } else {
                                    view! {
                                        <div class="frontier-list">
                                            {entries
                                                .iter()
                                                .enumerate()
                                                .map(|(idx, entry)| {
                                                    let class = if entry.active {
                                                        "frontier-entry frontier-entry-active"
                                                    } else if idx == 0 {
                                                        "frontier-entry frontier-entry-next"
                                                    } else {
                                                        "frontier-entry"
                                                    };
                                                    view! {
                                                        <span class=class>
                                                            <strong>{entry.label.clone()}</strong>
                                                            {(!entry.value.is_empty()).then(|| view! {
                                                                <span>{entry.value.clone()}</span>
                                                            })}
                                                        </span>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    }
                                    .into_any()
                                }
                            }}
                        </section>
                        <InfoCard title="Graph State" entries=state_entries />
                        <InfoCard title="Complexity" entries=complexity_entries />
                        <PseudocodeCard lines=pseudocode_lines active_line=active_line />
                        <CodeCard
                            bundle=Signal::derive(move || graphs_code(algorithm.get()))
                            active_line=active_line
                        />
                    </aside>
                </div>
            </div>
            <PlaybackDock player=player />
        </div>
    }
}
