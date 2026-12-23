use super::highlight::CodeLang;
use super::{
    CalloutKind, CodeSnippet, DocCallout, DocChapter, DocSection, LineNote, RustConcept, StudyPart,
};

pub const CHAPTERS: &[DocChapter] = &[
    DocChapter {
        part: StudyPart::Engineering,
        slug: "styling-pwa",
        number: "12",
        short_title: "Tokens & PWA",
        title: "Ayu Design Tokens, Responsive CSS & Offline PWA",
        subtitle: "Zero-framework CSS architecture, Grid overflow rules, content-addressed caching, and subpath-safe Service Worker registration.",
        files: &[
            "styles/main.css",
            "index.html",
            "static/sw.js",
            "static/manifest.webmanifest",
            "static/icon.svg",
        ],
        cs_tags: &["Design Tokens", "CSS Grid", "Service Worker", "Caching"],
        rust_concepts: &[
            RustConcept {
                term: "CSS Custom Properties",
                meaning: "Variables (`--accent`, `--syn-kw`) switched instantaneously via `[data-theme=\"dark\"]` without regenerating styles.",
            },
            RustConcept {
                term: "minmax(0, 1fr)",
                meaning: "CSS Grid track rule allowing children containing `<pre>` code blocks to shrink below intrinsic text width and scroll internally.",
            },
            RustConcept {
                term: "Content-Addressed Hash",
                meaning: "Filename digest like `viz-app-7dfc6ff1.wasm` allowing immutable cache-first storage.",
            },
        ],
        sections: &[
            DocSection {
                id: "ayu-tokens-grid",
                heading: "1. Ayu Light/Dark Tokens & Zero-Overflow Grid",
                paragraphs: &[
                    "Every surface, border, bar state, and syntax-highlighting token lives in `:root` (Ayu Light) and `[data-theme=\"dark\"]` (Ayu Dark) inside `styles/main.css`. `arch_check.sh` forbids hardcoded `#rrggbb` values inside `viz-app`, guaranteeing both themes stay perfectly consistent across every visualizer and code block.",
                    "On narrow viewports (390px), CSS Grid's default `1fr` track has an implicit `min-width: auto`, which lets wide `<pre>` code blocks push the entire page past 390px. Using `grid-template-columns: minmax(0, 1fr)` plus `min-width: 0` on `.docs-article` constrains code blocks strictly inside their scrollable `.editor-scroll` container.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "styles/main.css",
                    lang: CodeLang::Css,
                    code: ":root {\n  color-scheme: light dark;\n  --bg-page: #f8f9fa;\n  --accent: #fa8d3e;           /* Ayu Light orange */\n  --syn-kw: #fa8d3e;           /* Keywords */\n  --syn-ty: #399ee6;           /* Types & Traits */\n  --syn-str: #86b300;          /* Strings */\n}\n\n[data-theme=\"dark\"] {\n  --bg-page: #0b0e14;\n  --accent: #ffb454;           /* Ayu Dark amber */\n  --syn-kw: #ff8f40;\n  --syn-ty: #59c2ff;\n  --syn-str: #aad94c;\n}\n\n.docs-layout {\n  display: grid;\n  grid-template-columns: minmax(0, 1fr); /* Prevents <pre> overflow */\n}",
                    focus_lines: &[4, 12, 20],
                    annotations: &[
                        LineNote {
                            lines: "L2",
                            note: "`color-scheme: light dark` keeps native scrollbars and form controls matched to the active theme.",
                        },
                        LineNote {
                            lines: "L20",
                            note: "`minmax(0, 1fr)` lets wide code editors scroll horizontally inside their card instead of stretching the viewport.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "offline-pwa",
                heading: "2. Subpath-Safe Service Worker & Offline Caching",
                paragraphs: &[
                    "Playwright caught a subtle bug during development: calling `navigator.serviceWorker.register(\"./sw.js\")` on a deep route like `/viz-learner/docs/primitives` tried to fetch `/viz-learner/docs/sw.js` (404). Instead, `index.html` derives the true deployment root (`/` locally or `/viz-learner/` on GitHub Pages) from Trunk's hashed `<link rel=\"stylesheet\">` URL and registers `icon.svg`, `manifest.webmanifest`, and `sw.js` against that exact root.",
                    "`sw.js` uses **network-first** for HTML navigations (falling back to cached `./index.html` when offline) and **cache-first** for hashed immutable assets (CSS, JS, WASM).",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Stale-Cache Eviction",
                    body: "During the Service Worker `activate` event, any cache whose key does not match `CACHE_NAME` is deleted via `Promise.all(...)`, preventing unbounded browser storage growth across releases.",
                }),
                snippets: &[CodeSnippet {
                    label: "static/sw.js",
                    lang: CodeLang::Js,
                    code: "const CACHE_NAME = \"viz-learner-v1\";\n\nself.addEventListener(\"fetch\", (event) => {\n  const req = event.request;\n  if (req.method !== \"GET\") return;\n  if (req.mode === \"navigate\") {\n    // Network-first for HTML so new deploys appear immediately\n    event.respondWith(\n      fetch(req).catch(() => caches.match(\"./index.html\")),\n    );\n    return;\n  }\n  // Cache-first for hashed immutable JS/CSS/WASM bundles\n  event.respondWith(\n    caches.match(req).then((cached) => cached || fetch(req)),\n  );\n});",
                    focus_lines: &[6, 9, 14],
                    annotations: &[
                        LineNote {
                            lines: "L6–L9",
                            note: "When offline, any navigation request resolves gracefully to the cached app shell.",
                        },
                        LineNote {
                            lines: "L14",
                            note: "Hashed assets change filename on every edit, making cache-first lookup both instant and safe.",
                        },
                    ],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Engineering,
        slug: "guardrails-e2e",
        number: "13",
        short_title: "Guardrails & E2E",
        title: "Mechanical Guardrails, Playwright E2E & Scaffolding",
        subtitle: "Encoding architectural rules, copy standards, bundle budgets, and real browser smoke tests as executable gates.",
        files: &[
            "scripts/arch_check.sh",
            "scripts/check_bundle_size.sh",
            "scripts/new_topic.sh",
            ".githooks/pre-commit",
            ".githooks/pre-push",
            "e2e/serve-pages.mjs",
            "e2e/smoke.spec.mjs",
        ],
        cs_tags: &["Inverted Trust Pyramid", "E2E Testing", "Automation"],
        rust_concepts: &[
            RustConcept {
                term: "set -euo pipefail",
                meaning: "Strict Bash mode: exit immediately on error (`-e`), undefined variable (`-u`), or failed pipe stage (`-o pipefail`).",
            },
            RustConcept {
                term: "404.html SPA server",
                meaning: "A 60-line Node server mimicking GitHub Pages subpath hosting and returning `404.html` on unknown client routes.",
            },
        ],
        sections: &[
            DocSection {
                id: "arch-check-rules",
                heading: "1. The Eight Rules in `scripts/arch_check.sh`",
                paragraphs: &[
                    "Written guidelines are easy to forget; failing scripts cannot be ignored. `scripts/arch_check.sh` runs in `make check`, `.githooks/pre-commit`, `.githooks/pre-push`, and GitHub Actions to enforce: (1) pure-Rust `viz-core`, (2) `PlayerController`-only animation loops inside `topics/`, (3) no escape-hatch workaround comments, (4) no hardcoded hex colors in `viz-app`, (5) no device/browser brand mentions or marketing phrases, (6) mandatory `proptest!` in every topic simulation file, (7) every `Live` topic registered in `app.rs`, (8) `AppLink`-only internal navigation, and (9) no `inner_html` in UI code to prevent DOM XSS.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "The Inverted Trust Pyramid",
                    body: "Place invariants at the lowest possible layer: compiler types first, static lints and property tests second, E2E browser checks third, and short prose guidelines (`AGENTS.md`) last.",
                }),
                snippets: &[CodeSnippet {
                    label: "scripts/check_bundle_size.sh",
                    lang: CodeLang::Bash,
                    code: "#!/usr/bin/env bash\nset -euo pipefail\nMAX_BYTES=\"${WASM_BUDGET_BYTES:-900000}\"\nwasm_file=\"$(find dist -maxdepth 1 -name '*_bg.wasm' | head -n 1)\"\nsize_bytes=\"$(wc -c < \"$wasm_file\" | tr -d ' ')\"\nif [ \"$size_bytes\" -gt \"$MAX_BYTES\" ]; then\n  echo \"BUNDLE CHECK FAILED: $wasm_file exceeds budget\" >&2\n  exit 1\nfi",
                    focus_lines: &[3, 6],
                    annotations: &[LineNote {
                        lines: "L3",
                        note: "Default budget is 900 KB uncompressed; fails CI if a heavy dependency slips into the WASM bundle.",
                    }],
                }],
            },
            DocSection {
                id: "playwright-scaffolder",
                heading: "2. Playwright E2E Simulation & Topic Scaffolder",
                paragraphs: &[
                    "`e2e/serve-pages.mjs` mounts `dist/` under `/viz-learner/` and responds with `dist/404.html` (HTTP 404) for deep client routes—reproducing production static hosting accurately. `smoke.spec.mjs` clicks through Home → Sorting → Quick Sort → URL reload → Theme toggle → Docs TOC → Primitives → Copy button at 390×844 and tests keyboard shortcuts at 1280×800.",
                    "`make new-topic slug=binary-search` runs `scripts/new_topic.sh` to generate a clean `viz-core` simulation with a `proptest!` template and a matching `viz-app` view using `PlayerController` and `PlaybackDock`.",
                ],
                callout: None,
                snippets: &[],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Engineering,
        slug: "ci-cd",
        number: "14",
        short_title: "CI/CD & Deploy",
        title: "GitHub Actions, Supply Chain & Deployment",
        subtitle: "How every commit moves from local Git hooks through automated security, invariant, and E2E gates to GitHub Pages.",
        files: &[
            ".github/workflows/ci.yml",
            ".github/workflows/deploy.yml",
            ".github/dependabot.yml",
            "Makefile",
        ],
        cs_tags: &["CI/CD", "Supply Chain", "Branch Protection"],
        rust_concepts: &[
            RustConcept {
                term: "rustsec/audit-check",
                meaning: "Scans `Cargo.lock` against the RustSec advisory database for known dependency vulnerabilities.",
            },
            RustConcept {
                term: "non_fast_forward",
                meaning: "GitHub repository ruleset preventing force-pushes from rewriting `main` history.",
            },
        ],
        sections: &[
            DocSection {
                id: "pipeline-stages",
                heading: "1. CI & Deploy Pipeline Stages",
                paragraphs: &[
                    "Pull requests and feature branches trigger `ci.yml`, which runs: Node 24-compatible `actions/checkout@v6`, cached Rust toolchain (`Swatinem/rust-cache@v2`), SHA-256 verified Trunk binary download, `cargo fmt --check`, `cargo test --workspace`, native + `wasm32` Clippy (`-D warnings`), `./scripts/arch_check.sh`, `rustsec/audit-check@v2`, release `/viz-learner/` build + raw/gzipped `check_bundle_size.sh`, and Playwright E2E smoke tests (`npm --prefix e2e ci`).",
                    "Pushes to `main` trigger `deploy.yml`, which repeats all verification gates (including `rustsec/audit-check@v2`) before uploading `dist/` via `actions/upload-pages-artifact@v5` and deploying atomically with `actions/deploy-pages@v5`. `index.html` also enforces a strict Content Security Policy (CSP) and `no-referrer` policy.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Immutable Build Artifacts",
                    body: "The exact `dist/` directory verified by Playwright E2E is packaged as an immutable artifact and handed directly to the `deploy` job—guaranteeing the tested bytes are identical to the live bytes.",
                }),
                snippets: &[CodeSnippet {
                    label: ".github/workflows/ci.yml (excerpt)",
                    lang: CodeLang::Yaml,
                    code: "- name: Build production WASM bundle and check budget\n  run: |\n    VIZ_BASE_PATH=/viz-learner trunk build --release --public-url /viz-learner/\n    cp dist/index.html dist/404.html\n    touch dist/.nojekyll\n    ./scripts/check_bundle_size.sh\n\n- name: Run Playwright E2E smoke tests\n  run: |\n    npm --prefix e2e ci --no-audit --no-fund\n    npx --prefix e2e playwright install --with-deps chromium\n    npm --prefix e2e test",
                    focus_lines: &[3, 4, 6, 10],
                    annotations: &[
                        LineNote {
                            lines: "L3",
                            note: "Sets both Trunk's asset prefix and Rust's compile-time `VIZ_BASE_PATH` to `/viz-learner/`.",
                        },
                        LineNote {
                            lines: "L4–L5",
                            note: "`404.html` enables deep-link reloads; `.nojekyll` stops GitHub Pages from ignoring underscore-prefixed files.",
                        },
                        LineNote {
                            lines: "L10",
                            note: "`npm ci` installs exact locked versions from `e2e/package-lock.json` for reproducible CI.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "maintenance-protection",
                heading: "2. Dependabot & Branch Rulesets",
                paragraphs: &[
                    "`.github/dependabot.yml` schedules weekly update PRs across all three ecosystems (`cargo` at `/`, `github-actions` at `/`, and `npm` at `/e2e`). Every PR runs through `ci.yml` before merging.",
                    "A repository ruleset (`protect-main`) enforces `deletion` and `non_fast_forward` rules on `main`, protecting commit history from accidental force-pushes or branch deletion.",
                ],
                callout: None,
                snippets: &[],
            },
        ],
    },
];
