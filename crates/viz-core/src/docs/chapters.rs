use super::{CalloutKind, CodeSnippet, DocCallout, DocChapter, DocSection};

pub const CHAPTERS: &[DocChapter] = &[
    DocChapter {
        slug: "architecture",
        number: "01",
        short_title: "Architecture",
        title: "Architecture Overview",
        subtitle: "Compiling Rust to WebAssembly and enforcing module boundaries at compile time.",
        cs_tags: &["WebAssembly", "Compilers", "Modularity"],
        sections: &[
            DocSection {
                heading: "Compilation to WebAssembly",
                paragraphs: &[
                    "Browsers run a JavaScript engine alongside a WebAssembly (WASM) virtual machine. Rust compiles ahead of time via LLVM to the wasm32-unknown-unknown target, producing a compact binary module and a wasm-bindgen bridge to the DOM.",
                    "Because execution is client-side from static files (HTML, CSS, .wasm), the application requires no backend server.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Portable Stack-Based ISA",
                    body: "WebAssembly is a typed binary instruction set architecture with linear memory. Ahead-of-time compilation avoids runtime parsing and JIT warm-up overhead.",
                }),
                snippet: None,
            },
            DocSection {
                heading: "Two-Crate Workspace Boundary",
                paragraphs: &[
                    "The workspace is split into viz-core (pure Rust with zero DOM or WASM dependencies) and viz-app (the Leptos UI). Algorithms, timelines, easing math, and docs live in viz-core.",
                    "Because viz-core does not depend on browser crates, leaking DOM or timer calls into simulation logic fails at compile time.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Compile-Time Boundaries",
                    body: "Structural compiler constraints prevent architectural drift more reliably than written guidelines.",
                }),
                snippet: Some(CodeSnippet {
                    label: "Cargo.toml",
                    code: "[workspace]\nmembers = [\n  \"crates/viz-core\", # Pure Rust simulations & proptest\n  \"crates/viz-app\",  # Leptos CSR WASM UI\n]",
                }),
            },
        ],
    },
    DocChapter {
        slug: "reactivity",
        number: "02",
        short_title: "Reactivity",
        title: "Fine-Grained Reactive UI",
        subtitle: "Updating individual DOM and SVG attributes via reactive dependency graphs.",
        cs_tags: &["DAGs", "Reactive Signals", "DOM"],
        sections: &[DocSection {
            heading: "Signals vs. Virtual DOM Diffing",
            paragraphs: &[
                "Virtual DOM frameworks re-run component trees on state changes and diff trees in memory. During 60fps animation, repeated tree diffing adds unnecessary CPU work.",
                "Leptos models state as a Directed Acyclic Graph (DAG) of Signals (sources), Memos (cached derivations), and Effects (DOM sinks). When an interpolation signal ticks, only subscribed SVG attributes update.",
            ],
            callout: Some(DocCallout {
                kind: CalloutKind::CsConcept,
                title: "CS Concept: Directed Acyclic Graphs (DAGs)",
                body: "Reading a signal inside a closure creates a directed edge from producer to consumer. Acyclic graphs propagate updates in topological order without cycles or redundant work.",
            }),
            snippet: Some(CodeSnippet {
                label: "Reactive SVG binding",
                code: "view! {\n  <g transform=move || format!(\"translate({:.2}, {:.2})\", x(), y())>\n    <rect width=bar_w height=bar_h rx=\"6\" />\n  </g>\n}",
            }),
        }],
    },
    DocChapter {
        slug: "animation-engine",
        number: "03",
        short_title: "Engine",
        title: "Deterministic Animation Engine",
        subtitle: "Separating discrete state snapshots from continuous time interpolation.",
        cs_tags: &["State Machines", "Interpolation", "Property Testing"],
        sections: &[
            DocSection {
                heading: "Snapshots and Interpolation",
                paragraphs: &[
                    "Coupling algorithm steps to async timers breaks backward stepping, scrubbing, and unit testing.",
                    "Instead, simulations compute a Timeline<S> upfront: a Vec<StepFrame<S>> holding immutable state snapshots, short step notes, and active pseudocode lines. A single PlayerController drives requestAnimationFrame to advance step_index and interpolate sub_progress from 0.0 to 1.0.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Cubic Easing & Arc Lift",
                    body: "Passing sub_progress through ease_in_out_cubic(t) and sin(pi * t) * peak moves swapping elements smoothly along opposite arcs so trajectories stay distinguishable.",
                }),
                snippet: Some(CodeSnippet {
                    label: "crates/viz-core/src/engine/timeline.rs",
                    code: "pub struct StepFrame<S> {\n  pub state: S,\n  pub phase: &'static str,\n  pub narration: String,\n  pub pseudocode_line: Option<usize>,\n}",
                }),
            },
            DocSection {
                heading: "Property-Based Invariant Verification",
                paragraphs: &[
                    "Because Timeline<S> has no browser dependencies, proptest tests every algorithm across generated edge cases (empty, duplicates, reversed, random). Every frame is checked for array length preservation, in-bounds indices, valid pseudocode lines, monotonic counters, and a sorted output permutation.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Invariants Over Examples",
                    body: "Property tests explore edge cases automatically and shrink failures to the minimal counterexample.",
                }),
                snippet: None,
            },
        ],
    },
    DocChapter {
        slug: "sorting",
        number: "04",
        short_title: "Sorting",
        title: "Sorting Algorithms & Complexity",
        subtitle: "Comparing five sorting algorithms by loop invariants, stability, and asymptotic bounds.",
        cs_tags: &["Algorithms", "Big-O", "Divide & Conquer", "Stability"],
        sections: &[DocSection {
            heading: "Quadratic vs. Linearithmic Bounds",
            paragraphs: &[
                "Bubble, Insertion, and Selection Sort run in O(n^2) average time and O(1) extra space. On nearly sorted input, Insertion Sort approaches O(n) comparisons while Selection Sort still scans the full remaining suffix each pass.",
                "Merge Sort recursively splits the array and merges sorted halves in guaranteed O(n log n) time using O(n) auxiliary space. Quick Sort partitions around a pivot in place for O(n log n) average time and O(log n) stack space, degrading to O(n^2) on adversarial pivots.",
            ],
            callout: Some(DocCallout {
                kind: CalloutKind::CsConcept,
                title: "CS Concept: Stability & Loop Invariants",
                body: "A sort is stable if equal keys retain their relative input order. Loop invariants prove correctness: Insertion Sort maintains a sorted prefix a[0..=i]; Selection Sort fixes the next minimum at index i.",
            }),
            snippet: None,
        }],
    },
    DocChapter {
        slug: "layout-svg",
        number: "05",
        short_title: "SVG & Layout",
        title: "Vector Geometry & Responsive Layout",
        subtitle: "Resolution-independent SVG stages, semantic color tokens, and accessible controls.",
        cs_tags: &["SVG", "CSS Grid", "Accessibility"],
        sections: &[DocSection {
            heading: "Coordinate Systems and Tokens",
            paragraphs: &[
                "Stages render in a fixed logical SVG viewBox (600x290) that scales without pixelation across small screens and high-DPI monitors.",
                "All colors resolve through semantic CSS custom properties (Ayu Light and Ayu Dark). Controls enforce minimum 44x44px hit areas, safe-area inset padding, and prefers-reduced-motion handling.",
            ],
            callout: Some(DocCallout {
                kind: CalloutKind::DesignChoice,
                title: "Single-Source Theme Tokens",
                body: "Forbidding hardcoded hex values inside component code ensures every visualization adapts to light and dark themes automatically.",
            }),
            snippet: None,
        }],
    },
    DocChapter {
        slug: "ci-cd",
        number: "06",
        short_title: "CI/CD",
        title: "CI/CD Pipelines & Guardrails",
        subtitle: "Static analysis gates, static SPA routing, and automated deployment.",
        cs_tags: &["CI/CD", "Static Analysis", "SPA Routing"],
        sections: &[DocSection {
            heading: "Static Subpath Routing",
            paragraphs: &[
                "Static hosts serve project sites under a subpath (/viz-learner/). Trunk receives --public-url /viz-learner/ while Rust reads compile-time option_env!(\"VIZ_BASE_PATH\") to configure the router.",
                "Because static hosts return HTTP 404 on unknown client routes, the build copies dist/index.html to dist/404.html so deep links bootstrap the WASM router on refresh.",
            ],
            callout: Some(DocCallout {
                kind: CalloutKind::CsConcept,
                title: "CS Concept: Deterministic Quality Gates",
                body: "Local Git hooks and CI enforce rustfmt, panic-free clippy lints, proptest invariants, architectural checks, and release WASM compilation before code can ship.",
            }),
            snippet: Some(CodeSnippet {
                label: "Verification gate",
                code: "make check\n# 1. cargo fmt --all -- --check\n# 2. cargo test --workspace\n# 3. cargo clippy (native + wasm32) -D warnings\n# 4. ./scripts/arch_check.sh",
            }),
        }],
    },
];
