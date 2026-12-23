# Viz Learner

**Live Site:** [https://chung-ming.github.io/viz-learner/](https://chung-ming.github.io/viz-learner/)

Interactive computer science visualizations built in Rust and WebAssembly with Ayu Light and Ayu Dark themes.

## Architecture

- **`crates/viz-core`** — Pure Rust simulations, `Timeline<S>`, `SimulationSession<M>`, easing, `GraphScene` / `CellStripScene` primitives, `proptest` invariants, topic catalog, and documentation chapters.
- **`crates/viz-app`** — Leptos CSR WebAssembly frontend with subpath-safe `AppLink`, `<ErrorBoundary>`, shared `GraphStage` / `CellStrip` / `PlayerController` / `PlaybackDock`, URL-synced state, keyboard shortcuts, and `/docs`.
- **`static/`** — Web App Manifest, vector icon, and cache-first Service Worker for offline support.
- **`scripts/` & `.githooks/`** — Architectural guardrails, WASM bundle budget check, topic scaffolder, and Git hooks.
- **`e2e/`** — Playwright smoke suite running against the production `/viz-learner/` bundle and `404.html` SPA fallback.

## Commands

```bash
make setup-hooks            # Enable local pre-commit and pre-push gates
make dev                    # Local dev server (http://127.0.0.1:8080)
make dev-lan                # LAN dev server for testing from another device on Wi-Fi
make check                  # fmt + test + clippy (native & wasm32) + arch_check
make coverage               # cargo-llvm-cov line coverage gate on viz-core (>= 85%)
make mutants                # cargo-mutants mutation testing on viz-core
make build-pages            # Production GitHub Pages build (/viz-learner/) + bundle budget
make e2e                    # Playwright E2E smoke tests + axe a11y + CLS audit
make new-topic slug=my-viz  # Scaffold a new visualizer from the golden template
```
