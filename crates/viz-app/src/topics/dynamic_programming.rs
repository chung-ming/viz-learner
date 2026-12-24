use crate::components::playback_dock::PlaybackDock;
use crate::engine::player::PlayerController;
use crate::topics::shared::{CodeCard, InfoCard, PseudocodeCard, query_param, replace_topic_query};
use leptos::prelude::*;
use viz_core::code_examples::dp_code;
use viz_core::engine::timeline::Timeline;
use viz_core::topics::dynamic_programming::{
    DpAlgorithm, DpState, build_dynamic_programming_timeline,
};

#[component]
fn DpTable(state: Signal<DpState>) -> impl IntoView {
    view! {
        <div class="dp-table-wrap" tabindex="0" role="region" aria-label="Dynamic programming table">
            {move || {
                let current = state.get();
                let cols = current.col_labels.len().max(1);
                view! {
                    <div class="dp-table" style=format!("--dp-cols: {cols};")>
                        <div class="dp-grid-row dp-head-row">
                            <div class="dp-corner"></div>
                            {current
                                .col_labels
                                .iter()
                                .map(|label| {
                                    view! { <div class="dp-header">{label.clone()}</div> }
                                })
                                .collect_view()}
                        </div>
                        {current
                            .row_labels
                            .iter()
                            .enumerate()
                            .map(|(row_idx, row_label)| {
                                let row_label = row_label.clone();
                                let cells = current
                                    .cells
                                    .iter()
                                    .filter(|cell| cell.row == row_idx)
                                    .map(|cell| {
                                        let class = format!("dp-cell {}", cell.tone.css_class());
                                        let title = format!(
                                            "row {}, column {} = {}",
                                            cell.row, cell.col, cell.value
                                        );
                                        view! {
                                            <div class=class title=title>
                                                {cell.value.clone()}
                                            </div>
                                        }
                                    })
                                    .collect_view();
                                view! {
                                    <div class="dp-grid-row">
                                        <div class="dp-header dp-row-header">{row_label}</div>
                                        {cells}
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                }
            }}
        </div>
    }
}

#[component]
pub fn DynamicProgrammingPage() -> impl IntoView {
    let initial_algorithm = query_param("algo")
        .and_then(|raw| DpAlgorithm::from_slug(&raw))
        .unwrap_or(DpAlgorithm::CoinChangeBottomUp);
    let initial_step = query_param("step")
        .and_then(|raw| raw.parse::<usize>().ok())
        .unwrap_or(0);
    let algorithm = RwSignal::new(initial_algorithm);

    let timeline = Memo::new(move |_| build_dynamic_programming_timeline(algorithm.get()));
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
    let dp_state = Signal::derive(move || {
        current_frame.get().map_or_else(
            || DpState {
                row_labels: Vec::new(),
                col_labels: Vec::new(),
                cells: Vec::new(),
                active: None,
                dependencies: Vec::new(),
                path: Vec::new(),
                metrics: Vec::new(),
                reads: 0,
                writes: 0,
                computed: 0,
                answer: String::new(),
            },
            |frame| frame.state,
        )
    });
    let pseudocode_lines = Signal::derive(move || algorithm.get().pseudocode().to_vec());
    let active_line =
        Signal::derive(move || current_frame.get().and_then(|frame| frame.pseudocode_line));
    let state_entries = Signal::derive(move || {
        let Some(frame) = current_frame.get() else {
            return Vec::<(&'static str, String)>::new();
        };
        let mut entries: Vec<(&'static str, String)> = frame
            .state
            .metrics
            .iter()
            .map(|entry| (entry.label, entry.value.clone()))
            .collect();
        entries.push(("Computed", frame.state.computed.to_string()));
        entries.push(("Reads", frame.state.reads.to_string()));
        entries.push(("Writes", frame.state.writes.to_string()));
        entries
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

                <div class="pill-strip" role="tablist" aria-label="Dynamic programming algorithm">
                    {DpAlgorithm::ALL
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
                        <section class="stage-card" aria-label="Dynamic programming table">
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
                                            let reads = current_frame
                                                .get()
                                                .map_or(0, |frame| frame.state.reads);
                                            format!("Reads: {reads}")
                                        }}
                                    </span>
                                    <span>
                                        {move || {
                                            let writes = current_frame
                                                .get()
                                                .map_or(0, |frame| frame.state.writes);
                                            format!("Writes: {writes}")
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
                            <DpTable state=dp_state />
                            <div class="legend-row" aria-label="Legend">
                                <span class="legend-item"><i class="swatch swatch-pivot" />"Current cell"</span>
                                <span class="legend-item"><i class="swatch swatch-compare" />"Dependencies"</span>
                                <span class="legend-item"><i class="swatch swatch-sorted" />"Optimal path"</span>
                                <span class="legend-item"><i class="swatch swatch-swap" />"Filled"</span>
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
                        <InfoCard title="Table State" entries=state_entries />
                        <InfoCard title="Complexity" entries=complexity_entries />
                        <PseudocodeCard lines=pseudocode_lines active_line=active_line />
                        <CodeCard
                            bundle=Signal::derive(move || dp_code(algorithm.get()))
                            active_line=active_line
                        />
                    </aside>
                </div>
            </div>
            <PlaybackDock player=player />
        </div>
    }
}
