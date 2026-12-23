use crate::components::playback_dock::PlaybackDock;
use crate::engine::player::PlayerController;
use leptos::prelude::*;
use viz_core::engine::easing::{arc_lift, ease_in_out_cubic, lerp};
use viz_core::topics::sorting::{DatasetPreset, SortAlgorithm, SortState, build_sort_timeline};

const SVG_WIDTH: f64 = 600.0;
const SVG_HEIGHT: f64 = 290.0;
const STAGE_PAD_X: f64 = 24.0;
const STAGE_TOP: f64 = 38.0;
const STAGE_BOTTOM: f64 = 248.0;

#[component]
pub fn SortingStudioPage() -> impl IntoView {
    let algorithm = RwSignal::new(SortAlgorithm::Bubble);
    let preset = RwSignal::new(DatasetPreset::Random);
    let array_len = RwSignal::new(10usize);
    let seed = RwSignal::new(42u64);

    let timeline = Memo::new(move |_| {
        let data = preset.get().generate(array_len.get(), seed.get());
        build_sort_timeline(algorithm.get(), &data)
    });

    let total_steps = Signal::derive(move || timeline.with(|tl| tl.len()));
    let player = PlayerController::new(total_steps);

    let reset_playback = move || {
        player.reset();
    };

    let current_frame = Memo::new(move |_| {
        let idx = player.step_index.get();
        timeline.with(|tl| {
            tl.frame(idx)
                .cloned()
                .or_else(|| tl.frames().first().cloned())
        })
    });

    let on_size_change = move |ev: leptos::ev::Event| {
        if let Ok(parsed) = event_target_value(&ev).parse::<usize>() {
            array_len.set(parsed.clamp(6, 18));
            reset_playback();
        }
    };

    let on_shuffle = move |_| {
        seed.update(|s| *s = s.wrapping_add(17));
        reset_playback();
    };

    view! {
        <div class="studio-page">
            <div class="container studio-container">
                <h1 class="studio-title">{move || algorithm.get().name()}</h1>
                <p class="studio-insight">{move || algorithm.get().insight()}</p>

                <div class="pill-strip" role="tablist" aria-label="Algorithm">
                    {SortAlgorithm::ALL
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

                <div class="controls-card">
                    <div class="preset-group">
                        {DatasetPreset::ALL
                            .iter()
                            .copied()
                            .map(|p| {
                                let active = move || preset.get() == p;
                                view! {
                                    <button
                                        type="button"
                                        class=move || if active() { "chip chip-active" } else { "chip" }
                                        on:click=move |_| {
                                            preset.set(p);
                                            reset_playback();
                                        }
                                    >
                                        {p.label()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="size-shuffle-row">
                        <label class="size-control">
                            <span class="size-label">
                                {move || format!("n = {}", array_len.get())}
                            </span>
                            <input
                                type="range"
                                class="mini-slider"
                                min="6"
                                max="18"
                                prop:value=move || array_len.get().to_string()
                                on:input=on_size_change
                            />
                        </label>

                        <button type="button" class="btn" on:click=on_shuffle>
                            "Shuffle"
                        </button>
                    </div>
                </div>

                <div class="studio-grid">
                    <div class="studio-primary">
                        <section class="stage-card" aria-label="Sorting stage">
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
                                            let c = current_frame
                                                .get()
                                                .map_or(0, |f| f.state.comparisons);
                                            format!("Comparisons: {c}")
                                        }}
                                    </span>
                                    <span>
                                        {move || {
                                            let w = current_frame
                                                .get()
                                                .map_or(0, |f| f.state.writes);
                                            format!("Writes: {w}")
                                        }}
                                    </span>
                                </div>
                            </div>

                            <div class="svg-stage-wrap">
                                <svg
                                    class="sorting-svg"
                                    viewBox=format!("0 0 {SVG_WIDTH} {SVG_HEIGHT}")
                                    role="img"
                                    aria-label="Sorting bars"
                                >
                                    {move || {
                                        let Some(frame) = current_frame.get() else {
                                            return view! { <g /> }.into_any();
                                        };
                                        let progress = player.sub_progress.get();
                                        render_bars(&frame.state, progress).into_any()
                                    }}
                                </svg>
                            </div>

                            <div class="legend-row" aria-label="Legend">
                                <span class="legend-item"><i class="swatch swatch-compare" />"Compare"</span>
                                <span class="legend-item"><i class="swatch swatch-swap" />"Swap / Write"</span>
                                <span class="legend-item"><i class="swatch swatch-pivot" />"Pivot / Key"</span>
                                <span class="legend-item"><i class="swatch swatch-sorted" />"Sorted"</span>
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
                            <span class="eyebrow">"Complexity"</span>
                            <dl class="complexity-grid">
                                <div>
                                    <dt>"Average"</dt>
                                    <dd>{move || algorithm.get().time_average()}</dd>
                                </div>
                                <div>
                                    <dt>"Worst"</dt>
                                    <dd>{move || algorithm.get().time_worst()}</dd>
                                </div>
                                <div>
                                    <dt>"Space"</dt>
                                    <dd>{move || algorithm.get().space()}</dd>
                                </div>
                                <div>
                                    <dt>"Stable"</dt>
                                    <dd>{move || if algorithm.get().stable() { "Yes" } else { "No" }}</dd>
                                </div>
                            </dl>
                        </section>

                        <details class="pseudocode-card" open=true>
                            <summary class="pseudocode-summary">"Pseudocode"</summary>
                            <ol class="pseudocode-list">
                                {move || {
                                    let active_line = current_frame
                                        .get()
                                        .and_then(|f| f.pseudocode_line);
                                    algorithm
                                        .get()
                                        .pseudocode()
                                        .iter()
                                        .enumerate()
                                        .map(|(line_idx, text)| {
                                            let is_active = active_line == Some(line_idx);
                                            view! {
                                                <li class=if is_active {
                                                    "pseudo-line pseudo-line-active"
                                                } else {
                                                    "pseudo-line"
                                                }>
                                                    <code>{*text}</code>
                                                </li>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </ol>
                        </details>
                    </aside>
                </div>
            </div>

            <PlaybackDock player=player />
        </div>
    }
}

fn render_bars(state: &SortState, sub_progress: f64) -> impl IntoView {
    let n = state.items.len();
    if n == 0 {
        return view! { <g /> }.into_any();
    }

    let usable_w = SVG_WIDTH - (STAGE_PAD_X * 2.0);
    let slot_w = usable_w / (n as f64);
    let bar_gap = (slot_w * 0.22).clamp(4.0, 12.0);
    let bar_w = (slot_w - bar_gap).max(10.0);
    let max_val = state
        .items
        .iter()
        .map(|b| b.value)
        .max()
        .unwrap_or(1)
        .max(1) as f64;
    let max_bar_h = STAGE_BOTTOM - STAGE_TOP;
    let eased = ease_in_out_cubic(sub_progress);

    let slot_x = |index: usize| STAGE_PAD_X + (index as f64) * slot_w + bar_gap / 2.0;

    let range_highlight = state.active_range.map(|(lo, hi)| {
        let rx = STAGE_PAD_X + (lo as f64) * slot_w;
        let rw = ((hi - lo + 1) as f64) * slot_w;
        view! {
            <rect
                class="range-highlight"
                x=format!("{rx:.2}")
                y=format!("{:.2}", STAGE_TOP - 16.0)
                width=format!("{rw:.2}")
                height=format!("{:.2}", max_bar_h + 44.0)
                rx="10"
            />
        }
    });

    let bars = state
        .items
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let bar_h = ((item.value as f64) / max_val) * (max_bar_h - 14.0) + 14.0;
            let base_x = slot_x(idx);
            let base_y = STAGE_BOTTOM - bar_h;

            let (x, y) = match state.swap_motion {
                Some(motion) if idx == motion.from => {
                    let from_x = slot_x(motion.to);
                    let cur_x = lerp(from_x, base_x, eased);
                    let cur_y = base_y - arc_lift(sub_progress, 18.0);
                    (cur_x, cur_y)
                }
                Some(motion) if idx == motion.to => {
                    let from_x = slot_x(motion.from);
                    let cur_x = lerp(from_x, base_x, eased);
                    let cur_y = base_y + arc_lift(sub_progress, 8.0);
                    (cur_x, cur_y)
                }
                _ => (base_x, base_y),
            };

            let fill_class = if state.swapping.contains(&idx) {
                "bar-rect bar-swap"
            } else if state.comparing.contains(&idx) {
                "bar-rect bar-compare"
            } else if state.pivot == Some(idx) {
                "bar-rect bar-pivot"
            } else if state.sorted.contains(&idx) {
                "bar-rect bar-sorted"
            } else {
                "bar-rect bar-default"
            };

            let value_label = item.value.to_string();
            let index_label = idx.to_string();
            let label_x = x + bar_w / 2.0;
            let label_y = (y - 7.0).max(14.0);
            let index_x = base_x + bar_w / 2.0;

            view! {
                <g>
                    <rect
                        class=fill_class
                        x=format!("{x:.2}")
                        y=format!("{y:.2}")
                        width=format!("{bar_w:.2}")
                        height=format!("{bar_h:.2}")
                        rx="6"
                    />
                    <text
                        class="bar-value-label"
                        x=format!("{label_x:.2}")
                        y=format!("{label_y:.2}")
                        text-anchor="middle"
                    >
                        {value_label}
                    </text>
                    <text
                        class="bar-index-label"
                        x=format!("{index_x:.2}")
                        y=format!("{:.2}", STAGE_BOTTOM + 22.0)
                        text-anchor="middle"
                    >
                        {index_label}
                    </text>
                </g>
            }
        })
        .collect_view();

    view! {
        <g>
            {range_highlight}
            <line
                class="stage-baseline"
                x1=format!("{STAGE_PAD_X:.2}")
                y1=format!("{STAGE_BOTTOM:.2}")
                x2=format!("{:.2}", SVG_WIDTH - STAGE_PAD_X)
                y2=format!("{STAGE_BOTTOM:.2}")
            />
            {bars}
        </g>
    }
    .into_any()
}
