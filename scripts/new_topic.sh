#!/usr/bin/env bash
set -euo pipefail

if [ $# -lt 1 ]; then
  echo "Usage: scripts/new_topic.sh <slug>" >&2
  echo "Example: scripts/new_topic.sh binary-search" >&2
  exit 1
fi

SLUG="$1"
if ! [[ "$SLUG" =~ ^[a-z][a-z0-9-]*$ ]]; then
  echo "Invalid slug '$SLUG'. Use lowercase kebab-case (e.g., binary-search)." >&2
  exit 1
fi

MOD="${SLUG//-/_}"
CORE_FILE="crates/viz-core/src/topics/${MOD}.rs"
APP_FILE="crates/viz-app/src/topics/${MOD}.rs"

if [ -e "$CORE_FILE" ] || [ -e "$APP_FILE" ]; then
  echo "Target file already exists: $CORE_FILE or $APP_FILE" >&2
  exit 1
fi

cat > "$CORE_FILE" <<EOF
use crate::engine::timeline::Timeline;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TopicState {
    pub step: usize,
}

#[must_use]
pub fn build_timeline(steps: usize) -> Timeline<TopicState> {
    let mut timeline = Timeline::new();
    for step in 0..=steps {
        timeline.push(
            TopicState { step },
            if step == 0 { "Initial" } else { "Step" },
            format!("State step {step}."),
            Some(0),
        );
    }
    timeline
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn proptest_timeline_invariants(steps in 0usize..32) {
            let tl = build_timeline(steps);
            prop_assert_eq!(tl.len(), steps + 1);
            for frame in tl.frames() {
                prop_assert!(!frame.narration.trim().is_empty());
            }
        }
    }
}
EOF

cat > "$APP_FILE" <<EOF
use crate::components::playback_dock::PlaybackDock;
use crate::engine::player::PlayerController;
use leptos::prelude::*;
use viz_core::topics::${MOD}::build_timeline;

#[component]
pub fn TopicPage() -> impl IntoView {
    let timeline = Memo::new(move |_| build_timeline(4));
    let total_steps = Signal::derive(move || timeline.with(|tl| tl.len()));
    let player = PlayerController::new(total_steps);

    let current_frame = Memo::new(move |_| {
        let idx = player.step_index.get();
        timeline.with(|tl| tl.frame(idx).cloned())
    });

    view! {
        <div class="studio-page">
            <div class="container studio-container">
                <h1 class="studio-title">"${SLUG}"</h1>
                <section class="narration-card" aria-live="polite">
                    <p class="narration-text">
                        {move || current_frame.get().map_or_else(String::new, |f| f.narration)}
                    </p>
                </section>
            </div>
            <PlaybackDock player=player />
        </div>
    }
}
EOF

echo "Scaffolded:"
echo "  - $CORE_FILE"
echo "  - $APP_FILE"
echo ""
echo "Next steps:"
echo "  1. Export 'pub mod ${MOD};' in crates/viz-core/src/topics/mod.rs and register TopicMeta in TOPICS."
echo "  2. Export 'pub mod ${MOD};' in crates/viz-app/src/topics/mod.rs."
echo "  3. Add '<Route path=path!(\"/topics/${SLUG}\") view=... />' in crates/viz-app/src/app.rs."
echo "  4. Add a chapter in crates/viz-core/src/docs/part2_core.rs (and live links in crates/viz-core/src/docs/mod.rs)."
echo "  5. Run 'make check && make build-pages && make e2e'."
