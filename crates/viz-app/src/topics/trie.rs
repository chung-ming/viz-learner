use crate::components::graph_stage::GraphStage;
use crate::components::icons::IconCheck;
use crate::components::playback_dock::PlaybackDock;
use crate::engine::player::PlayerController;
use crate::topics::shared::{CodeCard, InfoCard, PseudocodeCard, query_param, replace_topic_query};
use leptos::prelude::*;
use viz_core::code_examples::trie_code;
use viz_core::engine::graph::GraphScene;
use viz_core::engine::timeline::Timeline;
use viz_core::topics::trie::{
    TrieAlgorithm, build_trie_timeline, default_dictionary, default_trie_query,
};

#[component]
pub fn TriePage() -> impl IntoView {
    let initial_algorithm = query_param("algo")
        .and_then(|raw| TrieAlgorithm::from_slug(&raw))
        .unwrap_or(TrieAlgorithm::Search);
    let initial_step = query_param("step")
        .and_then(|raw| raw.parse::<usize>().ok())
        .unwrap_or(0);
    let algorithm = RwSignal::new(initial_algorithm);
    let query_text = RwSignal::new(default_trie_query(initial_algorithm).to_string());
    let draft_query = RwSignal::new(default_trie_query(initial_algorithm).to_string());

    let timeline = Memo::new(move |_| build_trie_timeline(algorithm.get(), &query_text.get()));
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
                width: 640.0,
                height: 168.0,
                nodes: Vec::new(),
                edges: Vec::new(),
                packets: Vec::new(),
            },
            |frame| frame.state.graph,
        )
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
            ("Words", default_dictionary().join(", ")),
        ]
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        query_text.set(draft_query.get());
        reset_playback();
    };

    view! {
        <div class="studio-page">
            <div class="container studio-container">
                <h1 class="studio-title">{move || algorithm.get().name()}</h1>
                <p class="studio-insight">{move || algorithm.get().insight()}</p>

                <div class="pill-strip" role="group" aria-label="Trie operation">
                    {TrieAlgorithm::ALL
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
                                        let def = default_trie_query(algo).to_string();
                                        algorithm.set(algo);
                                        draft_query.set(def.clone());
                                        query_text.set(def);
                                        reset_playback();
                                    }
                                >
                                    {algo.short_name()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <form class="custom-array-form" on:submit=on_submit>
                    <input
                        type="text"
                        class="custom-array-input"
                        placeholder="Word or prefix (e.g. car, cart, rust)"
                        aria-label="Trie query word"
                        prop:value=move || draft_query.get()
                        on:input=move |ev| draft_query.set(event_target_value(&ev))
                    />
                    <button type="submit" class="btn"><IconCheck /> "Apply"</button>
                </form>

                <div class="studio-grid">
                    <div class="studio-primary">
                        <section class="stage-card" aria-label="Trie stage">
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

                            <GraphStage scene=graph_scene aria_label="Trie path visualization" />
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
                            bundle=Signal::derive(move || trie_code(algorithm.get()))
                            active_line=active_line
                        />
                    </aside>
                </div>
            </div>

            <PlaybackDock player=player />
        </div>
    }
}
