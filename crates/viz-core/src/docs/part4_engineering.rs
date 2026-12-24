use super::highlight::CodeLang;
use super::{
    CalloutKind, CodeSnippet, DocCallout, DocChapter, DocSection, LineNote, RustConcept, StudyPart,
};

pub const CHAPTERS: &[DocChapter] = &[
    DocChapter {
        part: StudyPart::Engineering,
        slug: "styling-pwa",
        number: "23",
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
                id: "beginner-css-pwa-vocabulary",
                heading: "Start here: tokens name decisions; caches remember files",
                paragraphs: &[
                    "CSS is the language that styles HTML. A selector chooses elements, and the cascade resolves competing rules by specificity and order. A custom property is a named CSS variable such as `--accent`; `var(--accent)` reads it. A design token is a named decision such as 'accent color' or 'card radius,' so components use meaning rather than copying hex values everywhere.",
                    "The root element is `<html>`. Setting `data-theme=\"dark\"` on it switches custom property values for the whole subtree. Light and dark are therefore data-driven themes selected by one attribute, not two sets of component styles. `color-scheme` also tells the browser to match native scrollbars and controls to the chosen scheme.",
                    "CSS Grid lays items into rows and columns. `1fr` means one flexible share of leftover space. `minmax(0, 1fr)` says the track may shrink to 0 before taking its share. That matters because grid items have an automatic minimum size based on their content; wide code can otherwise force the page wider than a phone viewport. `min-width: 0` permits shrinking, and an inner scroller handles the excess.",
                    "A content hash is a short digest of file bytes embedded in the filename, such as `app-7dfc6ff1.wasm`. If content changes, the filename changes. That makes the file immutable in practice: it will never be edited under the same name, so it can be cached aggressively. A cache is storage for previously fetched responses. Cache-first means use the cache and only fetch on a miss; network-first means try the network and fall back to cache.",
                    "A service worker is a browser-managed script that can intercept fetch requests and work after the page closes. A manifest is a JSON description that lets browsers treat the site as an installable app. Registration means telling the browser where the service worker script lives; a relative path can resolve against the current deep URL, so registration must be anchored to the deployment root.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: naming by content makes caching safe",
                    body: "A mutable name such as `app.js` creates a stale-cache problem. A content-addressed name binds the URL to exact bytes, so a cached copy is either correct for that name or absent. This is the same identity idea as a checksum, made visible in a filename.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-pwa-checkpoint",
                heading: "Beginner checkpoint: follow one request online and offline",
                paragraphs: &[
                    "Online navigation uses network-first for HTML. The browser asks the server for the current shell, so a new deployment appears promptly. If that fetch fails, the service worker returns cached `index.html`; the already-downloaded WASM then boots locally. Asset requests use cache-first because hashed filenames make stale responses impossible for that exact URL.",
                    "The `activate` event is when a new service worker version takes control. Deleting caches whose names do not match the current `CACHE_NAME` prevents old releases from occupying storage forever. Storage eviction means removing stored entries; versioned names make the cleanup rule unambiguous.",
                    "Worked overflow trace: a docs article contains a very long `<pre>` code block. With a naive one-column grid, the article's minimum width includes the unbroken code width, so a 390-pixel viewport scrolls sideways at the page level. With `minmax(0, 1fr)`, `min-width: 0`, and `overflow-x: auto` on the editor itself, the page stays 390 pixels wide and only the code box scrolls.",
                    "Subpath registration follows the same principle as router links: derive the deployed root once from a known asset URL, then register `sw.js`, the manifest, and icons relative to that root. A deep route such as `/viz-learner/docs/primitives` must not turn `./sw.js` into `/viz-learner/docs/sw.js`.",
                    "Self-check: why is cache-first unsafe for unhashed HTML? The same URL can contain new bytes after deployment, while the browser may keep serving the old cached response. Hash assets solve that for CSS, JS, and WASM; network-first solves it for the HTML shell that points to them.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Put variability in names, stability in caches",
                    body: "A release changes bytes, so it changes hashed filenames and the service-worker cache version. Everything else can be reused confidently. Offline behavior is the result of that naming discipline, not a special offline mode in the app code.",
                }),
                snippets: &[],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Engineering,
        slug: "guardrails-e2e",
        number: "24",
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
                id: "beginner-guardrails-vocabulary",
                heading: "Start here: a guardrail is a rule the machine can enforce",
                paragraphs: &[
                    "A shell script is a text file of terminal commands. Its exit code is the number a process returns when it finishes: 0 conventionally means success and nonzero means failure. `set -euo pipefail` makes a script stop on errors, undefined variables, and failed commands inside pipelines. A pipeline is commands connected with `|` so one command's output feeds the next.",
                    "`grep` searches text for a pattern and exits nonzero when nothing matches. Architecture checks use that simple tool repeatedly: if a forbidden pattern appears, the script records a violation, prints it, and eventually exits nonzero. A Git hook is a script Git runs at events such as commit or push. CI means continuous integration: an automated system rebuilds and tests every proposed change.",
                    "Static checking inspects code without running the full app; examples are formatting, lints, and architecture greps. Dynamic checking runs behavior: unit tests call functions, integration tests combine modules, and end-to-end (E2E) tests drive a real browser. Playwright is a browser-automation library that can click, type, resize the viewport, and assert visible outcomes.",
                    "A viewport is the visible browser window size. A 390 by 844 viewport approximates a narrow phone layout. The tiny static server in E2E mimics production hosting under `/viz-learner/`, including the SPA fallback where unknown deep routes return `404.html`. That fidelity matters because subpath and deep-link bugs only appear under realistic serving rules.",
                    "A scaffolder generates starting files from a template. Here `new-topic` creates the core simulation and app view structure so a new topic begins with tests and player wiring instead of blank files. A bundle budget is a maximum allowed output size; failing it prevents dependencies from silently bloating the download.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: defense in depth",
                    body: "Compiler types catch category errors. Lints catch risky APIs. Property tests explore states. E2E catches browser, URL, and layout failures. No single layer is trusted with every kind of bug.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-guardrails-checkpoint",
                heading: "Beginner checkpoint: read a failed gate from the outside in",
                paragraphs: &[
                    "When CI fails, read the first concrete error rather than the final summary. A formatting error names a file; an architecture error names the violated rule; a test failure names the invariant; an E2E failure names the expected visible outcome. Fix the earliest cause, rerun the narrowest check, then rerun the full gate.",
                    "Worked examples: a hardcoded hex color in `viz-app` violates the token rule because it would not switch with the theme. A direct router anchor outside `routes.rs` violates the subpath rule. A topic file without `proptest!` violates the invariant-testing rule. A `Live` topic without a route violates registry consistency. Each rule protects a failure users would otherwise discover.",
                    "The inverted trust pyramid puts the least forgettable checks lowest. Rust types enforce enum exhaustiveness at compile time. Clippy and property tests run next. E2E verifies browser-specific behavior that types cannot see. Prose guidelines remain useful, but they are the last line rather than the only line.",
                    "Bundle size is measured in bytes. Raw size is the file length; gzip size is the length after lossless compression, which the browser decompresses before execution. A budget on both prevents a dependency that compresses deceptively well from hiding its runtime cost.",
                    "Self-check: why test at a mobile viewport if the layout also works on desktop? Overflow, tap targets, safe areas, and playback-dock height are geometry constraints. A desktop pass cannot prove a 390-pixel page has no horizontal scrollbar.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "A good failure teaches the fix",
                    body: "Guardrail messages should name the rule and the file. Contributors should not need to reverse-engineer intent from a red X. Executable documentation turns architecture from folklore into feedback.",
                }),
                snippets: &[],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Engineering,
        slug: "ci-cd",
        number: "25",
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
                id: "beginner-cicd-vocabulary",
                heading: "Start here: CI proves a change; CD ships the proven bytes",
                paragraphs: &[
                    "Git records snapshots of files called commits. A branch is a movable label pointing to a commit chain. `main` is the protected primary branch. A pull request is a proposal to merge one branch into another after review and automated checks. Continuous integration, or CI, builds and tests proposed changes on a fresh machine. Continuous delivery/deployment, or CD, publishes approved results; here pushes to `main` trigger GitHub Pages deployment.",
                    "A GitHub Action is a reusable automation step. Pinning a version such as `actions/checkout@v6` selects a known release; referencing a full commit SHA selects an exact immutable revision. A cache stores downloaded toolchains or dependencies between runs to save time. A toolchain is the compiler and standard library version used for the build.",
                    "An artifact is a file produced by a job and stored for later jobs. Immutable means it cannot be edited after production. The deployment job receives the exact `dist/` artifact that passed tests, so the tested bytes are the shipped bytes. An atomic deployment switches the served collection as one unit rather than exposing a half-updated site.",
                    "Content Security Policy, or CSP, is an HTTP-delivered policy restricting where scripts, styles, and other resources may load from. A referrer policy controls how much of the previous URL is sent to linked sites; `no-referrer` sends none. The `.nojekyll` marker stops GitHub Pages' Jekyll processing from ignoring underscore-prefixed files.",
                    "Dependency automation opens proposed update pull requests. Cargo dependencies are Rust packages recorded in `Cargo.toml` and locked in `Cargo.lock`; npm dependencies belong to the E2E Node project; GitHub Actions themselves are dependencies too. A security audit compares the lockfile with an advisory database of known vulnerabilities.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: reproducible builds are an input contract",
                    body: "Lockfiles, version pins, checksums, and caches define the machine-readable inputs to a build. Reproducibility means the same inputs produce the same tested artifact, not merely that the build usually works on one laptop.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-cicd-checkpoint",
                heading: "Beginner checkpoint: from pull request to live page",
                paragraphs: &[
                    "Worked trace: a contributor pushes a branch and opens a pull request. `ci.yml` checks out that exact commit, installs the pinned Rust toolchain, verifies the Trunk download checksum, formats, tests, lints native and WASM targets, runs architecture checks, audits dependencies, builds the production bundle, checks its size, and runs Playwright. Only a green pipeline is a merge candidate.",
                    "After merge, a push to `main` triggers `deploy.yml`. It repeats the verification gates rather than trusting the earlier run, builds `dist/`, uploads it as a Pages artifact, and deploys that artifact. Repetition is deliberate: the deployed commit gets its own evidence, and the artifact boundary prevents a later job from rebuilding different bytes.",
                    "A fast-forward update moves a branch pointer forward through commits already in its history. A non-fast-forward or force push rewrites history so other clones may diverge. The ruleset forbids that on `main`; deletion is also forbidden. Protected history makes rollback and blame—identifying which commit introduced a change—reliable.",
                    "Dependabot PRs are not auto-trusted merely because versions are newer. Each update receives the same CI gates, and lockfile changes make the proposed dependency set reviewable. A security audit is a floor, not a proof of safety: it finds known advisories, while tests and reviews address project-specific behavior.",
                    "Self-check: why verify a downloaded Trunk binary with SHA-256? A checksum is a fingerprint of exact bytes. If the download is corrupt or substituted, the fingerprint will not match the expected value, and the pipeline fails before executing untrusted tooling.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Ship the artifact you tested",
                    body: "Rebuilding after testing introduces a second, untested output. Packaging the verified directory avoids that gap. Automation should preserve evidence across the boundary from CI to deployment.",
                }),
                snippets: &[],
            },
        ],
    },
];
