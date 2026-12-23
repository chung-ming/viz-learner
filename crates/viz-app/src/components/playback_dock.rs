use crate::engine::player::PlayerController;
use leptos::prelude::*;

#[component]
pub fn PlaybackDock(player: PlayerController) -> impl IntoView {
    let on_scrub = move |ev: leptos::ev::Event| {
        let value = event_target_value(&ev);
        if let Ok(parsed) = value.parse::<usize>() {
            player.seek(parsed);
        }
    };

    view! {
        <div class="playback-dock" role="region" aria-label="Animation playback controls">
            <div class="playback-dock-inner container">
                <div class="scrubber-row">
                    <span class="step-counter">
                        {move || {
                            let total = player.total_steps.get().max(1);
                            let step = (player.step_index.get() + 1).min(total);
                            format!("Step {step} / {total}")
                        }}
                    </span>
                    <input
                        type="range"
                        class="scrubber"
                        aria-label="Timeline step"
                        min="0"
                        max=move || player.max_index().to_string()
                        prop:value=move || player.step_index.get().to_string()
                        on:input=on_scrub
                    />
                </div>

                <div class="transport-row">
                    <button
                        type="button"
                        class="dock-btn"
                        aria-label="Reset to start"
                        aria-keyshortcuts="r"
                        on:click=move |_| player.reset()
                    >
                        <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
                            <path d="M3 3v5h5" />
                        </svg>
                    </button>

                    <button
                        type="button"
                        class="dock-btn"
                        aria-label="Previous step"
                        aria-keyshortcuts="ArrowLeft"
                        disabled=move || player.step_index.get() == 0
                        on:click=move |_| player.step_back()
                    >
                        <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <polygon points="19 20 9 12 19 4 19 20" />
                            <line x1="5" x2="5" y1="19" y2="5" />
                        </svg>
                    </button>

                    <button
                        type="button"
                        class="dock-btn dock-btn-primary"
                        aria-label=move || if player.is_playing.get() { "Pause" } else { "Play" }
                        aria-keyshortcuts="Space"
                        on:click=move |_| player.toggle_play()
                    >
                        {move || {
                            if player.is_playing.get() {
                                view! {
                                    <svg viewBox="0 0 24 24" width="22" height="22" fill="currentColor" aria-hidden="true">
                                        <rect x="6" y="4" width="4" height="16" rx="1" />
                                        <rect x="14" y="4" width="4" height="16" rx="1" />
                                    </svg>
                                }.into_any()
                            } else {
                                view! {
                                    <svg viewBox="0 0 24 24" width="22" height="22" fill="currentColor" aria-hidden="true">
                                        <polygon points="6 4 20 12 6 20 6 4" />
                                    </svg>
                                }.into_any()
                            }
                        }}
                    </button>

                    <button
                        type="button"
                        class="dock-btn"
                        aria-label="Next step"
                        aria-keyshortcuts="ArrowRight"
                        disabled={move || player.step_index.get() >= player.max_index()}
                        on:click=move |_| player.step_forward()
                    >
                        <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <polygon points="5 4 15 12 5 20 5 4" />
                            <line x1="19" x2="19" y1="5" y2="19" />
                        </svg>
                    </button>

                    <button
                        type="button"
                        class="dock-btn dock-speed-btn"
                        aria-label="Cycle playback speed"
                        on:click=move |_| player.cycle_speed()
                    >
                        {move || player.speed_label()}
                    </button>
                </div>
            </div>
        </div>
    }
}
