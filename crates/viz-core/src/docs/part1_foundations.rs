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
                meaning: "A compiler target name: 32-bit WebAssembly with no assumed operating system, so the same binary can run in any standards-compliant browser sandbox.",
            },
            RustConcept {
                term: "LTO",
                meaning: "Link-Time Optimization: merges and optimizes across all crates together to shrink binary size.",
            },
        ],
        sections: &[
            DocSection {
                id: "beginner-start-here",
                heading: "Start here: the smallest picture of the whole system",
                paragraphs: &[
                    "A program begins as source code: human-readable text files in a folder. Humans do not execute that text directly. A compiler translates it into a binary, which is a file of machine instructions. In this project the important binary is WebAssembly, usually shortened to WASM: a portable instruction format that a browser can run inside a security sandbox. The browser can display HTML, run JavaScript, and instantiate WASM, but WASM does not get unrestricted access to the computer.",
                    "A crate is one Rust package that is compiled together. A library crate exposes reusable code through functions and types; a binary crate has a `main` function where execution starts. A workspace is a folder containing several crates that share settings and a lockfile. The lockfile records the exact version of every dependency, meaning every outside package the code imports, so another machine rebuilds the same choices instead of silently picking newer versions.",
                    "A target is the kind of computer or runtime a compiler is aiming at. `wasm32-unknown-unknown` means a 32-bit WebAssembly target with no assumption about a desktop operating system. A lint is an automated style or safety rule checked by the compiler. A panic is Rust's emergency stop for a bug such as invalid indexing; this project bans casual panic shortcuts because one panic can freeze the whole page.",
                    "Worked boot trace: the host sends static files, meaning files that do not need a fresh server calculation for each request. The HTML shell arrives first, its inline script chooses the saved or system theme, CSS loads, and then a small JavaScript loader starts the WASM program. Finally Rust mounts a component tree into the browser's Document Object Model, or DOM. The DOM is the browser's live tree of elements such as headings, buttons, and SVG shapes. A component is a reusable function that describes part of that tree.",
                    "Common beginner trap: static does not mean motionless. Once the WASM program has started, it can listen for clicks, redraw SVG shapes, remember the theme, and change the URL without asking a server. Another trap is confusing compile time with runtime. Compile time is when the compiler checks and translates code; runtime is when the finished program executes.",
                    "Pause and predict: if a sorting page is opened offline after a service worker has cached the files, which parts can still work? The already-downloaded WASM, CSS, and HTML can run locally, so the simulation can work; only a feature that truly needs the network would fail. That distinction—local program versus remote service—explains the whole two-crate split in the next section.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "Compiler, interpreter, and sandbox",
                    body: "An interpreter reads instructions as it goes. Ahead-of-time compilation translates them before delivery. WebAssembly sits between those ideas for web delivery: it is a compact, typed instruction format that browsers validate and then execute efficiently inside a sandbox.",
                }),
                snippets: &[],
            },
            DocSection {
                id: "lifecycle",
                heading: "1. End-to-End Execution Lifecycle",
                paragraphs: &[
                    "When a user opens Viz Learner, there is no backend server executing Rust per request. The host serves static files: the HTML shell and its core load path—CSS, a small JavaScript loader, and the compiled WebAssembly (.wasm) binary—plus install assets such as the icon, manifest, and service worker.",
                    "Step 1: an inline script in `index.html` chooses the saved theme or the system `prefers-color-scheme` value, then sets `data-theme` and the browser-chrome color before `<App/>` mounts. Step 2: the browser fetches the CSS and JavaScript loader; the loader downloads and instantiates the `.wasm` module and calls Rust `main()`. Step 3: in debug builds `main()` first installs `console_error_panic_hook::set_once()` for readable console panics, then mounts the Leptos `<App/>` component into `<body>`. Step 4: `<App/>` provides theme and code-language context, renders the navbar, and places `<Routes>` inside `<ErrorBoundary>` under `<Router base=BASE_PATH>`. Step 5: the selected route mounts one topic or docs page; pure simulations in `viz-core` produce timelines, and subscribed DOM, HTML, or SVG nodes update from reactive signals.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Ahead-of-Time Compilation to a Portable ISA",
                    body: "WebAssembly is a typed, stack-based binary instruction set architecture (ISA) running inside the browser sandbox. Rust is compiled to WASM ahead of time, and the browser may further compile that WASM to native code when the page loads. The sandbox gives the program an isolated linear memory and only the browser APIs it is explicitly handed.",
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
            DocSection {
                id: "beginner-build-tradeoffs",
                heading: "Beginner checkpoint: build settings are deliberate trade-offs",
                paragraphs: &[
                    "Optimization is the compiler rewriting code to use less time, less memory, or fewer bytes. There is no single best setting: a server may prefer speed, while a web page benefits from a smaller download. The `z` optimization level chooses smaller output, accepting work that may be slightly slower. Link-time optimization, or LTO, lets the compiler inspect all crates together at link time, when separately compiled pieces are joined into one binary.",
                    "A codegen unit is one chunk of code generation. More units can let the compiler work in parallel; fewer units can expose more opportunities to remove dead code, meaning code that can never be reached. Panic handling has a similar cost. Unwinding means running cleanup while an error travels back to a handler; aborting means stopping immediately. The project uses abort because a frozen browser module is already a visible failure, and skipping unwind tables saves bytes.",
                    "Resolver version 2 is a dependency-selection rule. Dependencies can enable optional features in other packages; the resolver decides which versions and features are unified. A subpath is a path below a domain root, such as `/viz-learner/` below the web root. Local development can use `/`, but GitHub Pages serves this repository below `/viz-learner/`, so asset URLs and router links must agree on that prefix.",
                    "Worked example: locally, a link to `/topics/sorting` is correct because the app lives at the root. In production the same text would point outside the repository folder and return a 404 error, meaning the requested file was not found there. The fix is not to sprinkle the prefix everywhere; one base-path setting is used by both the bundler and the router.",
                    "Self-check: why not keep every build setting simple and rely on runtime checks? Because some mistakes—such as a broken production subpath or an accidental heavy dependency—are cheapest to catch before users download anything. Build settings turn those mistakes into failed commands instead of silent page defects.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Make the expensive failure happen early",
                    body: "A compiler or script failing during development costs seconds. The same defect discovered by a visitor costs trust. Static checks move failures left, toward the person who can fix them immediately.",
                }),
                snippets: &[],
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
                meaning: "A function the compiler may run while building the program when its inputs are compile-time constants; the same function can also run normally at runtime.",
            },
            RustConcept {
                term: "Option<T>",
                meaning: "Rust's safe replacement for null: either Some(value) or None.",
            },
        ],
        sections: &[
            DocSection {
                id: "beginner-values-types-ownership",
                heading: "Start here: every value has a type, owner, and lifetime",
                paragraphs: &[
                    "A variable is a name bound to a value. A type is the rule describing what values are allowed and what operations make sense: `true` is a boolean, `7` is an integer, and `\"sorting\"` is text. Rust checks types before the program runs. If a function expects a `TopicCategory`, passing the word `\"category\"` is rejected because a string is not one of the enum variants.",
                    "Ownership answers who is responsible for a value's memory. When a variable goes out of scope—at the end of its block—it is dropped, meaning its resources are released. Moving transfers ownership to a new variable; after a move the old name cannot be used. Borrowing lets another function inspect or temporarily change a value without taking ownership. `&T` is an immutable borrow, meaning shared reading; `&mut T` is a mutable borrow, meaning one temporary writer.",
                    "Small fixed-size values such as integers and simple enums can be `Copy`, which performs a cheap bit-for-bit copy. `Clone` is explicit allocation or copying requested with `.clone()`. Text stored in a `String` owns a growable heap buffer; a `&str` is only a view (a pointer plus length) into existing text. The stack is the fast memory for call frames and short-lived values; the heap is memory requested dynamically for data whose size is not known when the function starts.",
                    "A function belongs to everyone as a free function, or to a type inside an `impl` block as a method. `self` means the receiver value. A trait is a shared contract, similar to a job description: any type implementing it promises certain methods. `#[derive(...)]` asks the compiler to generate implementations of common traits, such as equality or debugging output, instead of writing repetitive code by hand.",
                    "Worked reading: in `TopicMeta`, `slug` is a text label for URLs, `title` is display text, `category` is a closed choice, `summary` is explanatory text, `status` is either Live or Planned, and `route` is the URL path. A struct groups these fields into one record. An enum lists alternatives. Together they form an algebraic data type: a struct means all fields together, while an enum means one variant or another.",
                    "Beginner trap: `Copy` does not mean the compiler copied a whole page, and `Clone` does not mean ownership moved. `Copy` is only available for small plain-old-data types. A `String` is not `Copy`; assigning it moves its heap buffer. Also, `&'static str` means the text promise lasts for the whole program, not merely that the Rust keyword `static` appears in a table.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "Type checking is a proof assistant",
                    body: "When the compiler accepts a `match`, it has checked that every enum variant is handled. When it rejects a use-after-move, it has proved ownership was transferred. These are compile-time guarantees, not runtime hopes.",
                }),
                snippets: &[],
            },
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
                    code: "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum TopicCategory {\n    All,\n    Dsa,\n    Systems,\n    Security,\n    Web3,\n    Architecture,\n}\n\nimpl TopicCategory {\n    // `&'static [Self]` is an immutable slice of all enum variants\n    pub const FILTERS: &'static [Self] = &[\n        Self::All, Self::Dsa, Self::Systems,\n        Self::Security, Self::Web3, Self::Architecture,\n    ];\n\n    #[must_use] // Warns if a caller forgets to use the returned label\n    pub const fn label(self) -> &'static str {\n        match self {\n            Self::All => \"All\",\n            Self::Dsa => \"DSA\",\n            Self::Systems => \"Systems\",\n            Self::Security => \"Security\",\n            Self::Web3 => \"Web3\",\n            Self::Architecture => \"Architecture\",\n        }\n    }\n}",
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
            DocSection {
                id: "beginner-lookup-and-testing",
                heading: "Beginner checkpoint: missing data is a normal outcome",
                paragraphs: &[
                    "`Option<T>` has exactly two possibilities: `Some(value)` when a result exists and `None` when it does not. `Result<T, E>` is similar but carries an error value `E` when an operation fails. These types force the caller to decide what missing or invalid means instead of discovering a hidden null later.",
                    "An iterator is a lazy sequence machine: it produces values one at a time only when asked. `.iter()` borrows each element, `.find(...)` stops at the first match, and `.flat_map(...)` first maps each part to a sub-sequence and then walks through the flattened result. Laziness matters because a search can stop early instead of building a temporary list of every chapter.",
                    "Worked lookup: searching for slug `sorting-ui` checks Foundations, then Core, then App. When the match is found, `.find` stops and returns a borrowed reference to that chapter. Searching for `sortng` reaches the end and returns `None`; the page can then show a not-found view rather than crashing.",
                    "A unit test is a small program that checks one behavior and fails loudly when reality differs. Conditional compilation with `#[cfg(test)]` includes test code only for `cargo test`, not for the shipped WASM. That does not make tests free in development time, but it makes them free in download size.",
                    "Self-check: if a function returns `Option<&DocChapter>`, who owns the chapter? Nobody new does; the reference still points into the static table. The caller may read it while that table lives, which for `'static` data is the entire program. This is why the signature can safely return a borrowed chapter without copying the whole record.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Absence should be visible in the type",
                    body: "Programmers forget to check nulls. They cannot forget `Option` as easily because using it requires a `match`, `?`, `map`, or another explicit decision. The type turns an easy mistake into a compile-time question.",
                }),
                snippets: &[],
            },
        ],
    },
];
