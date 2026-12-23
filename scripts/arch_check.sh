#!/usr/bin/env bash
set -euo pipefail

ERRORS=0

fail() {
  echo "ARCH VIOLATION: $1" >&2
  ERRORS=$((ERRORS + 1))
}

# 1. Pure-Rust boundary: viz-core must never depend on browser/WASM/UI crates
if grep -En '(leptos|web-sys|wasm-bindgen|js-sys|gloo)' crates/viz-core/Cargo.toml >/dev/null 2>&1; then
  fail "crates/viz-core/Cargo.toml depends on a browser/UI crate. Keep viz-core pure Rust."
fi

# 2. Restrict raw timers/rAF inside topic views: must use crate::engine::player::PlayerController
if [ -d crates/viz-app/src/topics ]; then
  if grep -REn '(request_animation_frame|set_timeout|set_interval)' crates/viz-app/src/topics >/dev/null 2>&1; then
    fail "Raw browser timers or request_animation_frame found in crates/viz-app/src/topics/. Use PlayerController instead."
  fi
fi

# 3. Ban escape-hatch comments ("permission slips" for shortcuts)
if grep -REn '\b(HACK|FIXME|XXX)\b' crates/ >/dev/null 2>&1; then
  fail "Escape-hatch comment (HACK/FIXME/XXX) found in crates/. Fix the root cause instead."
fi

# 4. Enforce theme CSS variables across viz-app (except theme.rs meta chrome constants)
if grep -REn --exclude='theme.rs' '#[0-9a-fA-F]{6}\b' crates/viz-app/src/ >/dev/null 2>&1; then
  fail "Hardcoded hex color found in crates/viz-app/src/. Use Ayu CSS custom properties (var(--...)) from styles/main.css."
fi

# 5. Forbid device/browser brand references and marketing jargon in user-facing source
if grep -REin '\b(iphone|safari)\b|100% rust' crates/ index.html >/dev/null 2>&1; then
  fail "Device/browser brand name (iPhone/Safari) or marketing phrase ('100% Rust') found in user-facing source. Keep copy generic and strictly educational."
fi

# 6. Every topic simulation module in viz-core must include proptest! invariant tests
for topic_file in crates/viz-core/src/topics/*.rs; do
  base="$(basename "$topic_file")"
  if [ "$base" = "mod.rs" ]; then
    continue
  fi
  if ! grep -Eq 'proptest!' "$topic_file"; then
    fail "$topic_file is missing a proptest! invariant test suite."
  fi
done

# 7. Every Live topic registered in viz-core/src/topics/mod.rs must have a route in viz-app/src/app.rs
live_routes="$(awk '/slug:/ { gsub(/[",]/, "", $2); slug=$2 } /TopicStatus::Live/ { print "/topics/" slug }' crates/viz-core/src/topics/mod.rs)"
for route in $live_routes; do
  if ! grep -Fq "path!(\"$route\")" crates/viz-app/src/app.rs; then
    fail "Live topic route $route is registered in viz-core but missing from crates/viz-app/src/app.rs."
  fi
done

# 8. Internal navigation must use crate::routes::AppLink so subpath BASE_PATH is preserved
if grep -REn --exclude='routes.rs' '(leptos_router::components::A|<A[[:space:]])' crates/viz-app/src/ >/dev/null 2>&1; then
  fail "Direct leptos_router <A> used outside crates/viz-app/src/routes.rs. Use crate::routes::AppLink so VIZ_BASE_PATH is prepended."
fi

# 9. Ban inner_html in UI code to prevent DOM XSS
if grep -REn 'inner_html' crates/viz-app/src/ >/dev/null 2>&1; then
  fail "inner_html found in crates/viz-app/src/. Render escaped view! nodes instead to prevent DOM XSS."
fi

if [ "$ERRORS" -gt 0 ]; then
  echo "arch_check failed with $ERRORS violation(s)." >&2
  exit 1
fi

echo "arch_check passed: workspace boundaries, player API, theme tokens, copy rules, proptest coverage, routes, AppLink, and inner_html ban are valid."
