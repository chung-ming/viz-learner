use crate::components::cell_strip::CellStrip;
use crate::components::icons::{IconCheck, IconX};
use crate::components::playback_dock::PlaybackDock;
use crate::engine::player::PlayerController;
use crate::topics::shared::{CodeCard, InfoCard, PseudocodeCard, query_param, replace_topic_query};
use leptos::prelude::*;
use viz_core::code_examples::monotonic_stack_code;
use viz_core::engine::strip::CellStripScene;
use viz_core::engine::timeline::Timeline;
use viz_core::topics::monotonic_stack::{
    MonotonicStackAlgorithm, build_daily_temperatures_timeline, build_histogram_timeline,
    build_monotonic_stack_timeline,
};
use viz_core::topics::parse_i32_list;

#[component]
pub fn MonotonicStackPage() -> impl IntoView {
    let initial_algorithm = query_param("algo")
        .and_then(|raw| MonotonicStackAlgorithm::from_slug(&raw))
        .unwrap_or(MonotonicStackAlgorithm::DailyTemperatures);
    let initial_step = query_param("step")
        .and_then(|raw| raw.parse::<usize>().ok())
        .unwrap_or(0);
    let algorithm = RwSignal::new(initial_algorithm);
    let custom_values = RwSignal::new(Option::<Vec<i32>>::None);
    let custom_input = RwSignal::new(String::new());
    let custom_error = RwSignal::new(Option::<&'static str>::None);

    let timeline = Memo::new(move |_| {
        let algo = algorithm.get();
        if let Some(vals) = custom_values.get() {
            return match algo {
                MonotonicStackAlgorithm::DailyTemperatures => {
                    build_daily_temperatures_timeline(&vals)
                }
                MonotonicStackAlgorithm::LargestHistogram => build_histogram_timeline(&vals),
            };
        }
        build_monotonic_stack_timeline(algo)
    });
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
    let strip_scene = Signal::derive(move || {
        current_frame.get().map_or_else(
            || CellStripScene {
                cells: Vec::new(),
                pointers: Vec::new(),
                active_window: None,
            },
            |frame| frame.state.strip,
        )
    });
    let stack_items = Signal::derive(move || {
        current_frame
            .get()
            .map_or_else(Vec::new, |frame| frame.state.stack)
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

                <div class="pill-strip" role="group" aria-label="Monotonic stack algorithm">
                    {MonotonicStackAlgorithm::ALL
                        .iter()
                        .copied()
                        .map(|algo| {
                            let active = move || algorithm.get() == algo;
                            view! {
                                <button
                                    type="button"
                                    aria-pressed=move || if active() { "true" } else { "false" }
                                    class=move || if active() { "pill pill-active" } else { "pill" }
                                    on:click=move |_| {
                                        algorithm.set(algo);
                                        custom_values.set(None);
                                        custom_error.set(None);
                                        reset_playback();
                                    }
                                >
                                    {algo.short_name()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <form
                    class="custom-array-form"
                    on:submit=move |ev: leptos::ev::SubmitEvent| {
                        ev.prevent_default();
                        match parse_i32_list(&custom_input.get(), 2, 12) {
                            Ok(vals) => {
                                custom_values.set(Some(vals));
                                custom_error.set(None);
                                reset_playback();
                            }
                            Err(err) => custom_error.set(Some(err)),
                        }
                    }
                >
                    <input
                        type="text"
                        class="custom-array-input"
                        placeholder="Custom values (e.g. 2, 1, 5, 6, 2, 3)"
                        aria-label="Custom stack values"
                        prop:value=move || custom_input.get()
                        on:input=move |ev| {
                            custom_input.set(event_target_value(&ev));
                            custom_error.set(None);
                        }
                    />
                    <button type="submit" class="btn"><IconCheck /> "Apply"</button>
                    {move || custom_values.get().is_some().then(|| view! {
                        <button
                            type="button"
                            class="btn"
                            on:click=move |_| {
                                custom_values.set(None);
                                custom_input.set(String::new());
                                custom_error.set(None);
                                reset_playback();
                            }
                        >
                            <IconX /> "Clear"
                        </button>
                    })}
                    {move || custom_error.get().map(|err| view! {
                        <span class="custom-array-error" role="alert">{err}</span>
                    })}
                </form>

                <div class="studio-grid">
                    <div class="studio-primary">
                        <section class="stage-card" aria-label="Monotonic stack stage">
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
                                                .map_or_else(|| "—".to_string(), |f| f.state.result);
                                            format!("Result: {r}")
                                        }}
                                    </span>
                                </div>
                            </div>

                            <CellStrip scene=strip_scene aria_label="Monotonic stack input strip" />

                            <div class="stack-tray" aria-label="Stack contents">
                                <span class="eyebrow">"Stack (bottom → top)"</span>
                                <div class="stack-pills">
                                    {move || {
                                        let items = stack_items.get();
                                        if items.is_empty() {
                                            return view! { <span class="stack-empty">"Empty"</span> }.into_any();
                                        }
                                        items
                                            .into_iter()
                                            .map(|(idx, val)| {
                                                view! {
                                                    <span class="stack-pill">
                                                        {format!("[{idx}]: {val}")}
                                                    </span>
                                                }
                                            })
                                            .collect_view()
                                            .into_any()
                                    }}
                                </div>
                            </div>

                            <div class="legend-row" aria-label="Legend">
                                <span class="legend-item"><i class="swatch swatch-pivot" />"Cursor i"</span>
                                <span class="legend-item"><i class="swatch swatch-compare" />"On Stack"</span>
                                <span class="legend-item"><i class="swatch swatch-sorted" />"Resolved"</span>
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
                            bundle=Signal::derive(move || monotonic_stack_code(algorithm.get()))
                            active_line=active_line
                        />
                    </aside>
                </div>
            </div>

            <PlaybackDock player=player />
        </div>
    }
}
