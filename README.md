# Viz Learner

**Live Site:** [https://chung-ming.github.io/viz-learner/](https://chung-ming.github.io/viz-learner/)

Interactive computer science visualizations built in Rust and WebAssembly with Ayu Light and Ayu Dark themes.

## Architecture

- **`crates/viz-core`** — Pure Rust simulations, `Timeline<S>`, easing, `proptest` invariants, topic catalog, and documentation chapters.
- **`crates/viz-app`** — Leptos CSR WebAssembly frontend with reactive SVG stages, shared `PlayerController`, and `/docs`.
- **`scripts/arch_check.sh` & `.githooks/`** — Automated architectural, copy, theme, and invariant enforcement.

## Commands

```bash
make setup-hooks  # Enable local pre-commit and pre-push gates
make dev          # Local dev server (http://127.0.0.1:8080)
make dev-lan      # LAN dev server for testing from another device on Wi-Fi
make check        # fmt + test + clippy (native & wasm32) + arch_check
make build-pages  # Production GitHub Pages build (/viz-learner/)
```
