# Viz Learner — Agent Workflow

Standards are enforced mechanically via `[workspace.lints]` in `Cargo.toml`, `proptest` in `viz-core`, `scripts/arch_check.sh`, `scripts/check_bundle_size.sh`, `.githooks/` (`pre-commit`, `pre-push`), and GitHub Actions (`ci.yml`, `deploy.yml`).

## Adding a New Visualizer
Run `make new-topic slug=<kebab-slug>` and follow the golden template (`sorting`):
- Pure simulation + `Timeline<S>` (or `SimulationSession<M>`) + `proptest!` invariants in `crates/viz-core/src/topics/<slug>.rs`
- Reuse `GraphStage`, `CellStrip`, `PlayerController`, and `PlaybackDock`
- Use `crate::routes::AppLink` for internal navigation (never direct `leptos_router::components::A`)
- Register metadata in `crates/viz-core/src/topics/mod.rs`, route in `crates/viz-app/src/app.rs`, and document in `crates/viz-core/src/docs/part2_core.rs` (plus live links in `crates/viz-core/src/docs/mod.rs`)

## UI & Copy Rules
- Use Ayu Light and Ayu Dark CSS tokens from `styles/main.css`.
- Mobile-first (`390x844`, `>=44px` tap targets, safe-area insets) without mentioning specific devices or browsers.
- Minimal UI and zero marketing jargon: every word must educate, and omit redundant buttons.

## Verification & Deploy Gate
1. Run `make check`, `make build-pages`, and `make e2e`.
2. Verify visually in a browser at mobile (`390x844`) and desktop (`1280x800`) in Ayu Light & Ayu Dark, and share screenshots.
3. **Never push to `main` without explicit user review and approval.**
