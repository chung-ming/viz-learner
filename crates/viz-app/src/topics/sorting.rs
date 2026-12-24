use crate::components::icons::{
    IconCheck, IconFlag, IconShuffle, IconVolumeOff, IconVolumeOn, IconX,
};
use crate::components::playback_dock::PlaybackDock;
use crate::engine::audio::play_sort_tone;
use crate::engine::player::PlayerController;
use crate::topics::shared::CodeCard;
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use viz_core::code_examples::sorting_code;
use viz_core::engine::easing::{arc_lift, ease_in_out_cubic, lerp};
use viz_core::engine::timeline::Timeline;
use viz_core::topics::sorting::{
    DatasetPreset, SortAlgorithm, SortState, build_sort_timeline, parse_custom_values,
};
use wasm_bindgen::JsValue;

const SVG_WIDTH: f64 = 600.0;
const SVG_HEIGHT: f64 = 290.0;
const STAGE_PAD_X: f64 = 24.0;
const STAGE_TOP: f64 = 38.0;
const STAGE_BOTTOM: f64 = 248.0;

struct InitialSortQuery {
    algorithm: SortAlgorithm,
    race_algorithm: SortAlgorithm,
    race_mode: bool,
    preset: DatasetPreset,
    array_len: usize,
    seed: u64,
    step: usize,
    custom_values: Option<Vec<u16>>,
    custom_text: String,
}

fn tone_for_step(timeline: &Timeline<SortState>, step_idx: usize) -> Option<(u16, u16, bool)> {
    let frame = timeline.frame(step_idx)?;
    let state = &frame.state;
    let (is_swap, active_idx) = if let Some(&i) = state.swapping.first() {
        (true, i)
    } else if let Some(&i) = state.comparing.first() {
        (false, i)
    } else {
        return None;
    };
    let val = state.items.get(active_idx)?.value;
    let max_val = state.items.iter().map(|b| b.value).max().unwrap_or(1);
    Some((val, max_val, is_swap))
}

fn default_opponent(primary: SortAlgorithm) -> SortAlgorithm {
    if primary == SortAlgorithm::Merge {
        SortAlgorithm::Quick
    } else {
        SortAlgorithm::Merge
    }
}

fn read_initial_query() -> InitialSortQuery {
    let mut cfg = InitialSortQuery {
        algorithm: SortAlgorithm::Bubble,
        race_algorithm: SortAlgorithm::Merge,
        race_mode: false,
        preset: DatasetPreset::Random,
        array_len: 10,
        seed: 42,
        step: 0,
        custom_values: None,
        custom_text: String::new(),
    };
    let params = use_query_map().get_untracked();
    if let Some(raw) = params.get("algo")
        && let Some(algo) = SortAlgorithm::from_slug(&raw)
    {
        cfg.algorithm = algo;
        cfg.race_algorithm = default_opponent(algo);
    }
    if let Some(raw) = params.get("algo2")
        && let Some(algo2) = SortAlgorithm::from_slug(&raw)
    {
        cfg.race_algorithm = algo2;
    }
    if let Some(raw) = params.get("race") {
        cfg.race_mode = raw == "1" || raw == "true";
    }
    if let Some(raw) = params.get("preset")
        && let Some(preset) = DatasetPreset::from_slug(&raw)
    {
        cfg.preset = preset;
    }
    if let Some(raw) = params.get("n")
        && let Ok(n) = raw.parse::<usize>()
    {
        cfg.array_len = n.clamp(6, 18);
    }
    if let Some(raw) = params.get("seed")
        && let Ok(seed) = raw.parse::<u64>()
    {
        cfg.seed = seed;
    }
    if let Some(raw) = params.get("step")
        && let Ok(step) = raw.parse::<usize>()
    {
        cfg.step = step;
    }
    if let Some(raw) = params.get("custom")
        && let Ok(values) = parse_custom_values(&raw)
    {
        cfg.custom_text = values
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        cfg.custom_values = Some(values);
    }
    cfg
}

struct SortQueryState<'a> {
    algorithm: SortAlgorithm,
    race_algorithm: SortAlgorithm,
    race_mode: bool,
    preset: DatasetPreset,
    array_len: usize,
    seed: u64,
    step: usize,
    custom_values: Option<&'a [u16]>,
}

fn replace_query_url(state: &SortQueryState<'_>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(pathname) = window.location().pathname() else {
        return;
    };
    let Ok(history) = window.history() else {
        return;
    };
    let mut parts = vec![
        format!("algo={}", state.algorithm.slug()),
        format!("preset={}", state.preset.slug()),
        format!("n={}", state.array_len),
        format!("seed={}", state.seed),
        format!("step={}", state.step),
    ];
    if state.race_mode {
        parts.push("race=1".to_string());
        parts.push(format!("algo2={}", state.race_algorithm.slug()));
    }
    if let Some(vals) = state.custom_values {
        let csv = vals
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(",");
        parts.push(format!("custom={csv}"));
    }
    let next_url = format!("{pathname}?{}", parts.join("&"));
    let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&next_url));
}

#[component]
fn SortingStage(
    timeline: Memo<Timeline<SortState>>,
    player: PlayerController,
    array_len: Memo<usize>,
    #[prop(optional)] title: Option<Signal<String>>,
    #[prop(optional)] show_finished: bool,
    #[prop(optional)] aria_label: &'static str,
) -> impl IntoView {
    let label = if aria_label.is_empty() {
        "Sorting stage"
    } else {
        aria_label
    };

    view! {
        <section class="stage-card" aria-label=label>
            {title.map(|t| {
                view! {
                    <div class="race-stage-head">
                        <h2 class="race-stage-title">{move || t.get()}</h2>
                        {move || {
                            let step_idx = player.step_index.get();
                            let done = show_finished
                                && timeline.with(|tl| step_idx >= tl.len().saturating_sub(1));
                            done.then(|| view! { <span class="finished-badge">"Finished"</span> })
                        }}
                    </div>
                }
            })}
            <div class="stage-meta-bar">
                <span class="phase-pill">
                    {move || {
                        let step_idx = player.step_index.get();
                        timeline.with(|tl| {
                            tl.frame_clamped(step_idx)
                                .map_or("Initial", |frame| frame.phase)
                        })
                    }}
                </span>
                <div class="metrics-group">
                    <span>
                        {move || {
                            let step_idx = player.step_index.get();
                            let c = timeline.with(|tl| {
                                tl.frame_clamped(step_idx)
                                    .map_or(0, |f| f.state.comparisons)
                            });
                            format!("Comparisons: {c}")
                        }}
                    </span>
                    <span>
                        {move || {
                            let step_idx = player.step_index.get();
                            let w = timeline.with(|tl| {
                                tl.frame_clamped(step_idx)
                                    .map_or(0, |f| f.state.writes)
                            });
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
                        let step_idx = player.step_index.get();
                        let range_rect = timeline.with(|tl| {
                            let frame = tl.frame_clamped(step_idx)?;
                            let (lo, hi) = frame.state.active_range?;
                            let n = frame.state.items.len();
                            if n == 0 {
                                return None;
                            }
                            let usable_w = SVG_WIDTH - (STAGE_PAD_X * 2.0);
                            let slot_w = usable_w / (n as f64);
                            let rx = STAGE_PAD_X + (lo as f64) * slot_w;
                            let rw = ((hi.saturating_sub(lo) + 1) as f64) * slot_w;
                            Some((rx, rw))
                        });
                        range_rect.map(|(rx, rw)| {
                            view! {
                                <rect
                                    class="range-highlight"
                                    x=format!("{rx:.2}")
                                    y=format!("{:.2}", STAGE_TOP - 16.0)
                                    width=format!("{rw:.2}")
                                    height=format!("{:.2}", (STAGE_BOTTOM - STAGE_TOP) + 44.0)
                                    rx="10"
                                />
                            }
                        })
                    }}
                    <line
                        class="stage-baseline"
                        x1=format!("{STAGE_PAD_X:.2}")
                        y1=format!("{STAGE_BOTTOM:.2}")
                        x2=format!("{:.2}", SVG_WIDTH - STAGE_PAD_X)
                        y2=format!("{STAGE_BOTTOM:.2}")
                    />
                    {move || {
                        let n = array_len.get();
                        let usable_w = SVG_WIDTH - (STAGE_PAD_X * 2.0);
                        let slot_w = usable_w / (n.max(1) as f64);
                        let bar_gap = (slot_w * 0.22).clamp(4.0, 12.0);
                        let bar_w = (slot_w - bar_gap).max(10.0);
                        let max_bar_h = STAGE_BOTTOM - STAGE_TOP;
                        let slot_x = move |index: usize| {
                            STAGE_PAD_X + (index as f64) * slot_w + bar_gap / 2.0
                        };

                        (0..n)
                            .map(|idx| {
                                let geometry = Memo::new(move |_| {
                                    let step_idx = player.step_index.get();
                                    let sub = player.sub_progress.get();
                                    let eased = ease_in_out_cubic(sub);
                                    timeline.with(|tl| {
                                        let Some(frame) = tl.frame_clamped(step_idx) else {
                                            return (
                                                slot_x(idx),
                                                STAGE_BOTTOM - 14.0,
                                                14.0,
                                                0u16,
                                                "bar-rect bar-default",
                                            );
                                        };
                                        let state = &frame.state;
                                        let val = state.items.get(idx).map_or(0, |b| b.value);
                                        let max_val = state
                                            .items
                                            .iter()
                                            .map(|b| b.value)
                                            .max()
                                            .unwrap_or(1)
                                            .max(1)
                                            as f64;
                                        let bar_h =
                                            ((val as f64) / max_val) * (max_bar_h - 14.0) + 14.0;
                                        let base_x = slot_x(idx);
                                        let base_y = STAGE_BOTTOM - bar_h;

                                        let is_last_frame = step_idx >= tl.len().saturating_sub(1);
                                        let (x, y) = match state.swap_motion {
                                            Some(motion) if !is_last_frame && idx == motion.from => {
                                                let from_x = slot_x(motion.to);
                                                (
                                                    lerp(from_x, base_x, eased),
                                                    base_y - arc_lift(sub, 18.0),
                                                )
                                            }
                                            Some(motion) if !is_last_frame && idx == motion.to => {
                                                let from_x = slot_x(motion.from);
                                                (
                                                    lerp(from_x, base_x, eased),
                                                    base_y + arc_lift(sub, 8.0),
                                                )
                                            }
                                            _ => (base_x, base_y),
                                        };

                                        let cls = if state.swapping.contains(&idx) {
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

                                        (x, y, bar_h, val, cls)
                                    })
                                });

                                let index_x = format!("{:.2}", slot_x(idx) + bar_w / 2.0);
                                let index_y = format!("{:.2}", STAGE_BOTTOM + 22.0);
                                let bar_w_str = format!("{bar_w:.2}");
                                let index_label = idx.to_string();

                                view! {
                                    <g>
                                        <rect
                                            class=move || geometry.get().4
                                            x=move || format!("{:.2}", geometry.get().0)
                                            y=move || format!("{:.2}", geometry.get().1)
                                            width=bar_w_str
                                            height=move || format!("{:.2}", geometry.get().2)
                                            rx="6"
                                        />
                                        <text
                                            class="bar-value-label"
                                            x=move || format!("{:.2}", geometry.get().0 + bar_w / 2.0)
                                            y=move || format!("{:.2}", (geometry.get().1 - 7.0).max(14.0))
                                            text-anchor="middle"
                                        >
                                            {move || geometry.get().3.to_string()}
                                        </text>
                                        <text
                                            class="bar-index-label"
                                            x=index_x
                                            y=index_y
                                            text-anchor="middle"
                                        >
                                            {index_label}
                                        </text>
                                    </g>
                                }
                            })
                            .collect_view()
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
    }
}

#[component]
pub fn SortingStudioPage() -> impl IntoView {
    let initial = read_initial_query();
    let algorithm = RwSignal::new(initial.algorithm);
    let race_algorithm = RwSignal::new(initial.race_algorithm);
    let race_mode = RwSignal::new(initial.race_mode);
    let preset = RwSignal::new(initial.preset);
    let array_len = RwSignal::new(initial.array_len);
    let seed = RwSignal::new(initial.seed);
    let custom_values = RwSignal::new(initial.custom_values);
    let custom_input = RwSignal::new(initial.custom_text);
    let custom_error = RwSignal::new(Option::<&'static str>::None);
    let sound_enabled = RwSignal::new(false);

    let input_data = Memo::new(move |_| {
        custom_values
            .get()
            .unwrap_or_else(|| preset.get().generate(array_len.get(), seed.get()))
    });

    let effective_len = Memo::new(move |_| input_data.with(Vec::len));

    let timeline_a =
        Memo::new(move |_| input_data.with(|data| build_sort_timeline(algorithm.get(), data)));
    let timeline_b =
        Memo::new(move |_| input_data.with(|data| build_sort_timeline(race_algorithm.get(), data)));

    let total_steps = Signal::derive(move || {
        let len_a = timeline_a.with(Timeline::len);
        if race_mode.get() {
            len_a.max(timeline_b.with(Timeline::len))
        } else {
            len_a
        }
    });
    let player = PlayerController::new(total_steps);

    let max_initial = total_steps.get_untracked().saturating_sub(1);
    if initial.step > 0 {
        player.step_index.set(initial.step.min(max_initial));
    }

    Effect::new(move |_| {
        let algo = algorithm.get();
        let algo2 = race_algorithm.get();
        let race = race_mode.get();
        let p = preset.get();
        let n = array_len.get();
        let s = seed.get();
        let step = player.step_index.get();
        let playing = player.is_playing.get();
        if !playing {
            custom_values.with(|custom| {
                replace_query_url(&SortQueryState {
                    algorithm: algo,
                    race_algorithm: algo2,
                    race_mode: race,
                    preset: p,
                    array_len: n,
                    seed: s,
                    step,
                    custom_values: custom.as_deref(),
                });
            });
        }
    });

    Effect::new(move |_| {
        let step_idx = player.step_index.get();
        if !sound_enabled.get() {
            return;
        }
        let tone_a = timeline_a.with(|tl| tone_for_step(tl, step_idx));
        let tone_b = timeline_b.with(|tl| tone_for_step(tl, step_idx));
        let tone = if race_mode.get() {
            tone_a.or(tone_b)
        } else {
            tone_a
        };
        if let Some((val, max_val, is_swap)) = tone {
            play_sort_tone(val, max_val, is_swap);
        }
    });

    let reset_playback = move || {
        player.reset();
    };

    let current_frame_a = Memo::new(move |_| {
        let idx = player.step_index.get();
        timeline_a.with(|tl| tl.frame_clamped(idx).cloned())
    });

    let on_size_change = move |ev: leptos::ev::Event| {
        if let Ok(parsed) = event_target_value(&ev).parse::<usize>() {
            array_len.set(parsed.clamp(6, 18));
            custom_values.set(None);
            custom_error.set(None);
            reset_playback();
        }
    };

    let on_shuffle = move |_| {
        seed.update(|s| *s = s.wrapping_add(17));
        custom_values.set(None);
        custom_error.set(None);
        reset_playback();
    };

    let on_custom_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let raw = custom_input.get();
        match parse_custom_values(&raw) {
            Ok(values) => {
                custom_values.set(Some(values));
                custom_error.set(None);
                reset_playback();
            }
            Err(msg) => {
                custom_error.set(Some(msg));
            }
        }
    };

    let title_a = Signal::derive(move || algorithm.get().name().to_string());
    let title_b = Signal::derive(move || race_algorithm.get().name().to_string());

    view! {
        <div class="studio-page">
            <div class="container studio-container">
                <h1 class="studio-title">
                    {move || {
                        if race_mode.get() {
                            format!(
                                "{} vs. {}",
                                algorithm.get().short_name(),
                                race_algorithm.get().short_name()
                            )
                        } else {
                            algorithm.get().name().to_string()
                        }
                    }}
                </h1>
                <p class="studio-insight">
                    {move || {
                        if race_mode.get() {
                            format!(
                                "{} ({}) vs. {} ({}) on the exact same input array.",
                                algorithm.get().name(),
                                algorithm.get().time_average(),
                                race_algorithm.get().name(),
                                race_algorithm.get().time_average()
                            )
                        } else {
                            algorithm.get().insight().to_string()
                        }
                    }}
                </p>

                <div class="pill-strip" role="group" aria-label="Algorithm">
                    {SortAlgorithm::ALL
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
                                        reset_playback();
                                    }
                                >
                                    {algo.short_name()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                {move || {
                    race_mode.get().then(|| view! {
                        <div class="race-strip" role="group" aria-label="Second algorithm">
                            <span class="race-vs-label">"vs."</span>
                            {SortAlgorithm::ALL
                                .iter()
                                .copied()
                                .map(|algo| {
                                    let active = move || race_algorithm.get() == algo;
                                    view! {
                                        <button
                                            type="button"
                                            aria-pressed=move || if active() { "true" } else { "false" }
                                            class=move || if active() { "pill pill-active" } else { "pill" }
                                            on:click=move |_| {
                                                race_algorithm.set(algo);
                                                reset_playback();
                                            }
                                        >
                                            {algo.short_name()}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    })
                }}

                <div class="controls-card">
                    <div class="preset-group">
                        {DatasetPreset::ALL
                            .iter()
                            .copied()
                            .map(|p| {
                                let active = move || custom_values.get().is_none() && preset.get() == p;
                                view! {
                                    <button
                                        type="button"
                                        class=move || if active() { "chip chip-active" } else { "chip" }
                                        aria-pressed=move || if active() { "true" } else { "false" }
                                        on:click=move |_| {
                                            preset.set(p);
                                            custom_values.set(None);
                                            custom_error.set(None);
                                            reset_playback();
                                        }
                                    >
                                        {p.label()}
                                    </button>
                                }
                            })
                            .collect_view()}

                        <button
                            type="button"
                            class=move || if race_mode.get() { "chip chip-active" } else { "chip" }
                            aria-pressed=move || if race_mode.get() { "true" } else { "false" }
                            on:click=move |_| {
                                race_mode.update(|r| *r = !*r);
                                reset_playback();
                            }
                        >
                            <IconFlag /> "Race"
                        </button>

                        <button
                            type="button"
                            class=move || if sound_enabled.get() { "chip chip-active sound-chip" } else { "chip sound-chip" }
                            aria-pressed=move || if sound_enabled.get() { "true" } else { "false" }
                            on:click=move |_| sound_enabled.update(|s| *s = !*s)
                        >
                            {move || {
                                if sound_enabled.get() {
                                    view! { <IconVolumeOn /> }.into_any()
                                } else {
                                    view! { <IconVolumeOff /> }.into_any()
                                }
                            }}
                            <span>"Sound"</span>
                        </button>
                    </div>

                    <div class="size-shuffle-row">
                        <label class="size-control">
                            <span class="size-label">
                                {move || format!("n = {}", effective_len.get())}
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
                            <IconShuffle /> "Shuffle"
                        </button>
                    </div>
                </div>

                <form class="custom-array-form" on:submit=on_custom_submit>
                    <input
                        type="text"
                        class="custom-array-input"
                        placeholder="Custom numbers (e.g. 9, 1, 5, 5, 2)"
                        aria-label="Custom array values"
                        prop:value=move || custom_input.get()
                        on:input=move |ev| {
                            custom_input.set(event_target_value(&ev));
                            custom_error.set(None);
                        }
                    />
                    <button type="submit" class="btn"><IconCheck /> "Apply"</button>
                    {move || {
                        custom_values.get().is_some().then(|| view! {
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
                        })
                    }}
                    {move || {
                        custom_error.get().map(|err| view! {
                            <span class="custom-array-error" role="alert">{err}</span>
                        })
                    }}
                </form>

                {move || {
                    if race_mode.get() {
                        view! {
                            <div class="race-grid">
                                <SortingStage
                                    timeline=timeline_a
                                    player=player
                                    array_len=effective_len
                                    title=title_a
                                    show_finished=true
                                    aria_label="First sorting stage"
                                />
                                <SortingStage
                                    timeline=timeline_b
                                    player=player
                                    array_len=effective_len
                                    title=title_b
                                    show_finished=true
                                    aria_label="Second sorting stage"
                                />
                            </div>
                        }
                        .into_any()
                    } else {
                        view! {
                            <div class="studio-grid">
                                <div class="studio-primary">
                                    <SortingStage
                                        timeline=timeline_a
                                        player=player
                                        array_len=effective_len
                                        aria_label="Sorting stage"
                                    />

                                    <section class="narration-card" aria-live="polite">
                                        <p class="narration-text">
                                            {move || {
                                                current_frame_a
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
                                                let active_line = current_frame_a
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

                                    <CodeCard
                                        bundle=Signal::derive(move || sorting_code(algorithm.get()))
                                        active_line=Signal::derive(move || current_frame_a.get().and_then(|f| f.pseudocode_line))
                                    />
                                </aside>
                            </div>
                        }
                        .into_any()
                    }
                }}
            </div>

            <PlaybackDock player=player />
        </div>
    }
}
