use crate::components::graph_stage::GraphStage;
use crate::components::playback_dock::PlaybackDock;
use crate::engine::player::PlayerController;
use crate::topics::shared::{CodeCard, InfoCard, PseudocodeCard, query_param, replace_topic_query};
use leptos::prelude::*;
use viz_core::code_examples::backtracking_code;
use viz_core::engine::graph::GraphScene;
use viz_core::engine::timeline::Timeline;
use viz_core::topics::backtracking::{BacktrackingAlgorithm, build_backtracking_timeline};

#[component]
pub fn BacktrackingPage() -> impl IntoView {
    let initial_algorithm = query_param("algo")
        .and_then(|raw| BacktrackingAlgorithm::from_slug(&raw))
        .unwrap_or(BacktrackingAlgorithm::Subsets);
    let initial_step = query_param("step")
        .and_then(|raw| raw.parse::<usize>().ok())
        .unwrap_or(0);
    let algorithm = RwSignal::new(initial_algorithm);

    let timeline = Memo::new(move |_| build_backtracking_timeline(algorithm.get()));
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
                width: 600.0,
                height: 160.0,
                nodes: Vec::new(),
                edges: Vec::new(),
                packets: Vec::new(),
            },
            |frame| frame.state.tree,
        )
    });
    let active_path = Signal::derive(move || {
        current_frame
            .get()
            .map_or_else(Vec::new, |frame| frame.state.path)
    });
    let pseudocode_lines = Signal::derive(move || algorithm.get().pseudocode().to_vec());
    let active_line =
        Signal::derive(move || current_frame.get().and_then(|frame| frame.pseudocode_line));
    let state_entries = Signal::derive(move || {
        current_frame
            .get()
            .map_or_else(Vec::new, |frame| frame.state.metrics)
    });
    let complexity_entries = Signal::derive(move || {
        let algo = algorithm.get();
        vec![
            ("Time", algo.time_complexity().to_string()),
            ("Space", algo.space_complexity().to_string()),
        ]
    });

    view! {
        <div class="studio-page">
            <div class="container studio-container">
                <h1 class="studio-title">{move || algorithm.get().name()}</h1>
                <p class="studio-insight">{move || algorithm.get().insight()}</p>

                <div class="pill-strip" role="tablist" aria-label="Backtracking algorithm">
                    {BacktrackingAlgorithm::ALL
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
                        <section class="stage-card" aria-label="Backtracking stage">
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
                                            let ops = current_frame
                                                .get()
                                                .map_or(0, |f| f.state.operations);
                                            format!("Ops: {ops}")
                                        }}
                                    </span>
                                    <span>
                                        {move || {
                                            let r = current_frame
                                                .get()
                                                .map_or_else(|| "0".to_string(), |f| f.state.result);
                                            format!("Found: {r}")
                                        }}
                                    </span>
                                </div>
                            </div>

                            <GraphStage scene=graph_scene aria_label="Active recursion path" />

                            <div class="stack-tray" aria-label="Active path">
                                <span class="eyebrow">"Current Path"</span>
                                <div class="stack-pills">
                                    {move || {
                                        let items = active_path.get();
                                        if items.is_empty() {
                                            return view! { <span class="stack-empty">"[]"</span> }.into_any();
                                        }
                                        items
                                            .into_iter()
                                            .map(|v| {
                                                view! { <span class="stack-pill">{v.to_string()}</span> }
                                            })
                                            .collect_view()
                                            .into_any()
                                    }}
                                </div>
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
                        <InfoCard title="Complexity" entries=complexity_entries />
                        <InfoCard title="State" entries=state_entries />
                        <PseudocodeCard lines=pseudocode_lines active_line=active_line />
                        <CodeCard
                            bundle=Signal::derive(move || backtracking_code(algorithm.get()))
                            active_line=active_line
                        />
                    </aside>
                </div>
            </div>

            <PlaybackDock player=player />
        </div>
    }
}
