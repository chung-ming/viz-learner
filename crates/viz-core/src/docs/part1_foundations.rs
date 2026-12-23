use super::highlight::CodeLang;
use super::{
    CalloutKind, CodeSnippet, DocCallout, DocChapter, DocSection, LineNote, RustConcept, StudyPart,
};

pub const CHAPTERS: &[DocChapter] = &[
    DocChapter {
        part: StudyPart::Foundations,
        slug: "big-picture",
        number: "01",
        short_title: "Architecture",
        title: "System Architecture & Execution Lifecycle",
        subtitle: "High-level map of how Viz Learner boots, why it is split into two Rust crates, and what Cargo enforces before a single line runs.",
        files: &[
            "Cargo.toml",
            "crates/viz-core/Cargo.toml",
            "crates/viz-app/Cargo.toml",
            "Trunk.toml",
        ],
        cs_tags: &["WebAssembly", "Workspaces", "Static Analysis", "LTO"],
        rust_concepts: &[
            RustConcept {
                term: "crate",
                meaning: "A single compilation unit in Rust—either a reusable library (src/lib.rs) or a runnable binary (src/main.rs).",
            },
            RustConcept {
                term: "workspace",
                meaning: "A group of crates that share one root Cargo.toml, one Cargo.lock, and one target/ build cache.",
            },
            RustConcept {
                term: "wasm32-unknown-unknown",
                meaning: "LLVM target triple compiling Rust into a portable WebAssembly binary with no OS assumptions.",
            },
            RustConcept {
                term: "LTO",
                meaning: "Link-Time Optimization: merges and optimizes across all crates together to shrink binary size.",
            },
        ],
        sections: &[
            DocSection {
                id: "lifecycle",
                heading: "1. End-to-End Execution Lifecycle",
                paragraphs: &[
                    "When a user opens Viz Learner, there is no backend server executing Rust per request. The host serves four static files produced by Trunk: index.html, a hashed CSS stylesheet, a small JS loader shim, and the compiled WebAssembly (.wasm) binary.",
                    "Step 1: index.html runs a tiny inline script that sets data-theme=\"light\" or \"dark\" before the first paint so there is no flash of the wrong color theme. Step 2: the browser downloads and instantiates the .wasm module. Step 3: Rust's main() runs console_error_panic_hook::set_once() and mounts the Leptos <App/> component into <body>. Step 4: <App/> initializes ThemeController, ProgressTracker, Router, and ErrorBoundary. Step 5: every interactive visualization delegates simulation math to pure Rust in viz-core and updates only the specific SVG attributes subscribed to reactive signals.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Ahead-of-Time Compilation to a Portable ISA",
                    body: "WebAssembly is a typed, stack-based binary instruction set architecture (ISA) running inside the browser sandbox. Unlike interpreted code, Rust compiles through LLVM before deployment, shipping pre-optimized instructions with deterministic linear memory.",
                }),
                snippets: &[],
            },
            DocSection {
                id: "workspace-toml",
                heading: "2. The Two-Crate Workspace & Strict Lints",
                paragraphs: &[
                    "The root Cargo.toml does not contain application code itself. Instead, it declares a workspace containing two member crates and sets strict compiler lint rules inherited by both via `[lints] workspace = true`.",
                    "Why forbid `unsafe` and deny `unwrap_used`, `expect_used`, and `panic`? In WebAssembly, an unhandled panic aborts the entire module—freezing the page until reload. By forbidding panicking shortcuts at compile time, the compiler forces every module to handle missing values explicitly using Option, Result, `.get()`, or safe fallbacks.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Why Two Crates Instead of One",
                    body: "viz-core has zero browser, DOM, or Leptos dependencies. That makes it physically impossible for algorithm code to accidentally call browser timers or mutate DOM nodes—and lets `cargo test` run every simulation and property test natively in under 0.1 seconds.",
                }),
                snippets: &[CodeSnippet {
                    label: "Cargo.toml",
                    lang: CodeLang::Toml,
                    code: "[workspace]\nresolver = \"2\"\nmembers = [\n    \"crates/viz-core\", # Pure Rust: engines, math, topics, docs\n    \"crates/viz-app\",  # Leptos CSR WASM UI\n]\n\n[workspace.lints.rust]\nunsafe_code = \"forbid\"             # Guarantees memory safety\nmissing_debug_implementations = \"warn\"\n\n[workspace.lints.clippy]\nunwrap_used = \"deny\"               # Must handle Option/Result explicitly\nexpect_used = \"deny\"\npanic = \"deny\"\ntodo = \"deny\"\ndbg_macro = \"deny\"\n\n[profile.release]\nopt-level = \"z\"                    # Optimize for smallest WASM size\nlto = true                         # Whole-program link-time optimization\ncodegen-units = 1                  # Better dead-code elimination\npanic = \"abort\"                    # Skip unwinding tables to save KB",
                    focus_lines: &[4, 5, 9, 13, 20, 21],
                    annotations: &[
                        LineNote {
                            lines: "L2",
                            note: "resolver = \"2\" ensures dev/build dependency features do not accidentally leak into the WASM target.",
                        },
                        LineNote {
                            lines: "L9",
                            note: "unsafe_code = \"forbid\" cannot even be overridden locally with #[allow(unsafe_code)].",
                        },
                        LineNote {
                            lines: "L13–L17",
                            note: "Every Clippy rule marked \"deny\" turns a warning into a hard build error in CI and Git hooks.",
                        },
                        LineNote {
                            lines: "L20–L23",
                            note: "These four release flags shrink the compiled .wasm binary substantially. Notice `strip = true` is intentionally omitted so wasm-opt can still read WASM target_features metadata.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "trunk-config",
                heading: "3. Bundling with Trunk",
                paragraphs: &[
                    "Cargo compiles Rust to a raw .wasm file, but browsers need HTML, CSS, content hashes, and JavaScript glue code to load it. Trunk reads Trunk.toml and index.html to orchestrate cargo build, wasm-bindgen, wasm-opt (-Oz), asset copying, and live-reload serving.",
                    "In production, we pass `--public-url /viz-learner/` and `VIZ_BASE_PATH=/viz-learner` so both Trunk's generated asset URLs and Leptos Router's client paths agree on the repository subpath.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "Trunk.toml",
                    lang: CodeLang::Toml,
                    code: "[build]\ntarget = \"index.html\" # Entry HTML inspected for data-trunk links\ndist = \"dist\"         # Final static output directory\npublic_url = \"/\"      # Overridden to /viz-learner/ in CI\n\n[watch]\nwatch = [\"crates\", \"styles\", \"index.html\"]\nignore = [\"dist\", \"target\"]",
                    focus_lines: &[2, 4],
                    annotations: &[
                        LineNote {
                            lines: "L2",
                            note: "Any `<link data-trunk ...>` tag inside index.html tells Trunk what to compile, hash, or copy into dist/.",
                        },
                        LineNote {
                            lines: "L7",
                            note: "Ignoring dist/ and target/ prevents infinite rebuild loops during `trunk serve`.",
                        },
                    ],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Foundations,
        slug: "rust-basics",
        number: "02",
        short_title: "Data Modeling",
        title: "Rust Syntax & Data Modeling",
        subtitle: "Reading structs, enums, derives, string slices, const functions, and Option<T> directly from the topic registry and docs schema.",
        files: &[
            "crates/viz-core/src/topics/mod.rs",
            "crates/viz-core/src/docs/mod.rs",
        ],
        cs_tags: &["Algebraic Data Types", "Immutability", "Memory Layout"],
        rust_concepts: &[
            RustConcept {
                term: "enum",
                meaning: "A closed set of named variants (sum type). The compiler guarantees every `match` handles all variants.",
            },
            RustConcept {
                term: "struct",
                meaning: "A product type grouping named fields together under one custom type.",
            },
            RustConcept {
                term: "&'static str",
                meaning: "A borrowed string slice baked directly into the binary—zero heap allocation, valid for the entire program lifetime.",
            },
            RustConcept {
                term: "const fn",
                meaning: "A function Rust can evaluate at compile time inside constants, as well as normally at runtime.",
            },
            RustConcept {
                term: "Option<T>",
                meaning: "Rust's safe replacement for null: either Some(value) or None.",
            },
        ],
        sections: &[
            DocSection {
                id: "enums-derives",
                heading: "1. Enums, Derives, and Exhaustive Match",
                paragraphs: &[
                    "In Rust, data is immutable by default, and invalid states are ruled out using types rather than runtime strings. Look at `TopicCategory` in `crates/viz-core/src/topics/mod.rs`: instead of passing arbitrary strings like `\"dsa\"` or `\"DSA\"`, every category is a compile-time checked enum variant.",
                    "The `#[derive(...)]` attribute asks the compiler to auto-generate standard traits so you never write boilerplate comparison or printing code by hand. Because `TopicCategory` holds no heap data, it can derive `Copy`—meaning passing it into closures duplicates a single byte instead of moving ownership.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Algebraic Data Types (Sum vs Product Types)",
                    body: "A struct multiplies its field possibilities (Product Type: field A AND field B). An enum adds its variant possibilities (Sum Type: variant A OR variant B). Combining them lets you model domain rules precisely.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/mod.rs",
                    lang: CodeLang::Rust,
                    code: "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum TopicCategory {\n    All,\n    Dsa,\n    LeetCode,\n    Systems,\n    Security,\n    Web3,\n    Architecture,\n}\n\nimpl TopicCategory {\n    // `&'static [Self]` is an immutable slice of all enum variants\n    pub const FILTERS: &'static [Self] = &[\n        Self::All, Self::Dsa, Self::LeetCode, Self::Systems,\n        Self::Security, Self::Web3, Self::Architecture,\n    ];\n\n    #[must_use] // Warns if a caller forgets to use the returned label\n    pub const fn label(self) -> &'static str {\n        match self {\n            Self::All => \"All\",\n            Self::Dsa => \"DSA\",\n            Self::LeetCode => \"LeetCode\",\n            Self::Systems => \"Systems\",\n            Self::Security => \"Security\",\n            Self::Web3 => \"Web3\",\n            Self::Architecture => \"Architecture\",\n        }\n    }\n}",
                    focus_lines: &[1, 14, 20, 21],
                    annotations: &[
                        LineNote {
                            lines: "L1",
                            note: "Clone: explicit copy; Copy: implicit cheap bitwise copy; Debug: {:?} printing; PartialEq/Eq: == comparison.",
                        },
                        LineNote {
                            lines: "L14",
                            note: "`Self` refers to TopicCategory inside its `impl` block. Prefixing `&'static [...]` stores this lookup table in read-only binary memory.",
                        },
                        LineNote {
                            lines: "L20",
                            note: "`pub const fn` can run at compile time. Taking `self` (not `&self`) works cleanly because TopicCategory implements `Copy`.",
                        },
                        LineNote {
                            lines: "L21",
                            note: "`match` must be exhaustive: adding a new variant to TopicCategory without updating `label` is a compile error.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "static-metadata",
                heading: "2. Static Tables with `struct` and `&'static str`",
                paragraphs: &[
                    "Every topic card on the Home page and every chapter in this Study Guide is stored as a static constant table rather than fetched from an API. `TopicMeta` uses `&'static str` because its strings are string literals known at compile time.",
                    "Compare `&'static str` with `String`: a `String` owns a growable UTF-8 buffer on the heap (used when building dynamic text at runtime, such as `format!(\"Step {i}\")`). A `&'static str` is just a tiny `(pointer, length)` pair pointing straight into the binary's read-only data section—zero allocation and zero cleanup.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/mod.rs",
                    lang: CodeLang::Rust,
                    code: "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum TopicStatus {\n    Live,\n    Planned,\n}\n\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct TopicMeta {\n    pub slug: &'static str,\n    pub title: &'static str,\n    pub category: TopicCategory,\n    pub summary: &'static str,\n    pub status: TopicStatus,\n    pub route: &'static str,\n}\n\n// Single source of truth consumed by HomePage AND scripts/arch_check.sh\npub const TOPICS: &[TopicMeta] = &[\n    TopicMeta {\n        slug: \"sorting\",\n        title: \"Sorting\",\n        category: TopicCategory::Dsa,\n        summary: \"Bubble, Insertion, Selection, Merge, and Quick Sort.\",\n        status: TopicStatus::Live,\n        route: \"/topics/sorting\",\n    },\n];",
                    focus_lines: &[18, 24],
                    annotations: &[
                        LineNote {
                            lines: "L8",
                            note: "`pub` makes the struct and its fields readable from `viz-app` across the crate boundary.",
                        },
                        LineNote {
                            lines: "L18",
                            note: "`TOPICS` is a slice `&[TopicMeta]` of any length—you can append new topics without updating a hardcoded array length.",
                        },
                        LineNote {
                            lines: "L24",
                            note: "A unit test verifies `route == format!(\"/topics/{}\", slug)`, and `arch_check.sh` checks every `Live` route exists in `app.rs`.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "option-and-tests",
                heading: "3. Safe Lookups with `Option<T>` and `#[cfg(test)]`",
                paragraphs: &[
                    "When searching a slice for a chapter slug, the slug might not exist (for example, if a user types a typo in the URL). Instead of returning `null` or crashing, `find_chapter` returns `Option<&'static DocChapter>`.",
                    "At the bottom of `docs/mod.rs` and `topics/mod.rs`, `#[cfg(test)] mod tests` compiles ONLY when running `cargo test`. Those tests are completely stripped out of the production WebAssembly bundle—so thorough invariants cost zero bytes to end users.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Zero-Cost Verification",
                    body: "Rust's conditional compilation (`#[cfg(test)]`) means you can put exhaustive validation tests right beside the data structures they protect without bloating the shipped `.wasm` file.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/docs/mod.rs",
                    lang: CodeLang::Rust,
                    code: "// Searches every part group lazily and returns the first match\n#[must_use]\npub fn find_chapter(slug: &str) -> Option<&'static DocChapter> {\n    PARTS\n        .iter()                              // Iterate over &PartGroup\n        .flat_map(|group| group.chapters.iter()) // Flatten parts into chapters\n        .find(|ch| ch.slug == slug)          // Short-circuit on first match\n}\n\n#[cfg(test)] // Excluded completely from release WASM builds\nmod tests {\n    use super::*;\n    use std::collections::HashSet;\n\n    #[test]\n    fn unique_slugs_example() {\n        let mut seen = HashSet::new();       // `mut` allows inserting items\n        for ch in all_chapters() {\n            assert!(seen.insert(ch.slug));   // Returns false on duplicate\n        }\n    }\n}",
                    focus_lines: &[3, 6, 10, 19],
                    annotations: &[
                        LineNote {
                            lines: "L3",
                            note: "`slug: &str` borrows any string slice (either `&'static str` or `&String` via deref coercion).",
                        },
                        LineNote {
                            lines: "L5–L7",
                            note: "Rust iterators are lazy: `.find(...)` stops immediately upon finding the matching chapter.",
                        },
                        LineNote {
                            lines: "L17",
                            note: "`HashSet::insert` returns `true` if the value was newly inserted and `false` if it was already present.",
                        },
                    ],
                }],
            },
        ],
    },
];
