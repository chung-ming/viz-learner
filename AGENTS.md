# Viz Learner — Agent Workflow

Standards are enforced mechanically via `[workspace.lints]` in `Cargo.toml`, `proptest` in `viz-core`, `scripts/arch_check.sh`, `.githooks/` (`pre-commit`, `pre-push`), and GitHub Actions (`ci.yml`, `deploy.yml`).

## Adding a New Visualizer
Follow the golden template (`sorting`):
- Pure simulation + `Timeline<S>` + `proptest!` invariants in `crates/viz-core/src/topics/<slug>.rs`
- Register metadata in `crates/viz-core/src/topics/mod.rs`
- Leptos view using `PlayerController` + `PlaybackDock` in `crates/viz-app/src/topics/<slug>.rs`
- Wire route in `crates/viz-app/src/app.rs` and update `crates/viz-core/src/docs/chapters.rs`

## UI & Copy Rules
- Use Ayu Light and Ayu Dark CSS tokens from `styles/main.css`.
- Mobile-first (`390x844`, `>=44px` tap targets, safe-area insets) without mentioning specific devices or browsers.
- Minimal UI and zero marketing jargon: every word must educate, and omit redundant buttons.

## Verification & Deploy Gate
1. Run `make check` and `make build-pages`.
2. Verify visually in a browser at mobile (`390x844`) and desktop (`1280x800`) in Ayu Light & Ayu Dark, and share screenshots.
3. **Never push to `main` without explicit user review and approval.**
