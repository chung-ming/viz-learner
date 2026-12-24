use super::highlight::CodeLang;
use super::{
    CalloutKind, CodeSnippet, DocCallout, DocChapter, DocSection, LineNote, RustConcept, StudyPart,
};

pub const CHAPTERS: &[DocChapter] = &[
    DocChapter {
        part: StudyPart::App,
        slug: "routing-errors",
        number: "19",
        short_title: "Routing & Boot",
        title: "Entry Point, Subpath Routing & `<ErrorBoundary>`",
        subtitle: "How `viz-app` mounts into the browser, resolves repository subpaths safely, and isolates unexpected route errors.",
        files: &[
            "crates/viz-app/src/main.rs",
            "crates/viz-app/src/app.rs",
            "crates/viz-app/src/routes.rs",
        ],
        cs_tags: &["SPA Routing", "Fault Isolation", "Compile-Time Env"],
        rust_concepts: &[
            RustConcept {
                term: "option_env!",
                meaning: "Reads an environment variable at compile time, returning `Option<&'static str>` baked straight into the binary.",
            },
            RustConcept {
                term: "#[component]",
                meaning: "Leptos macro turning a Rust function into a reusable UI component usable in `view!` as `<App />`.",
            },
            RustConcept {
                term: "impl IntoView",
                meaning: "Opaque return type meaning \"returns some valid DOM view tree\" without spelling out nested generic types.",
            },
            RustConcept {
                term: "TextProp",
                meaning: "Leptos helper accepting `&'static str`, `String`, OR reactive `move || ...` closures seamlessly.",
            },
        ],
        sections: &[
            DocSection {
                id: "boot-error-boundary",
                heading: "1. Booting the App & Fault Isolation",
                paragraphs: &[
                    "`main.rs` is only 15 lines long. It installs `console_error_panic_hook::set_once()` so any unexpected panic logs a readable Rust stack trace to the browser console, then calls `mount_to_body(App)`.",
                    "Inside `app.rs`, `<App />` provides global theme context (`provide_theme()`), configures `<Router base=BASE_PATH>`, and wraps `<Routes>` inside Leptos `<ErrorBoundary>`. If any single route throws a rendering error, the user sees a clean recovery view with a link back to Topics instead of a blank screen.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "crates/viz-app/src/main.rs & app.rs",
                    lang: CodeLang::Rust,
                    code: "fn main() {\n    console_error_panic_hook::set_once(); // Readable panics in console\n    mount_to_body(App);                   // Mount root component to <body>\n}\n\n#[component]\npub fn App() -> impl IntoView {\n    provide_theme();                      // Global Light/Dark signal context\n\n    view! {\n        <Router base=BASE_PATH>\n            <Navbar />\n            <main class=\"app-main\">\n                <ErrorBoundary fallback=|errors| { /* recovery card */ }>\n                    <Routes fallback=NotFoundPage>\n                        <Route path=path!(\"/\") view=HomePage />\n                        <Route path=path!(\"/topics/sorting\") view=SortingStudioPage />\n                        <Route path=path!(\"/docs\") view=DocsPage />\n                        <Route path=path!(\"/docs/:slug\") view=DocsPage />\n                    </Routes>\n                </ErrorBoundary>\n            </main>\n        </Router>\n    }\n}",
                    focus_lines: &[2, 3, 12, 15, 20],
                    annotations: &[
                        LineNote {
                            lines: "L12",
                            note: "`BASE_PATH` is `\"\"` locally and `\"/viz-learner\"` when built with `VIZ_BASE_PATH=/viz-learner`.",
                        },
                        LineNote {
                            lines: "L15",
                            note: "`<ErrorBoundary>` catches errors inside any child route and renders the `fallback` closure.",
                        },
                        LineNote {
                            lines: "L20",
                            note: "`:slug` declares a dynamic URL segment read inside `DocsPage` via `use_params_map()`.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "applink-subpath",
                heading: "2. Why `<AppLink>` Exists (Fixing Subpath 404s)",
                paragraphs: &[
                    "In `leptos_router 0.8`, passing a root-relative path like `<A href=\"/topics/sorting\">` bypasses `<Router base=\"/viz-learner\">` and sends the browser to `/topics/sorting` on the domain root—returning HTTP 404 on static subpath hosts.",
                    "`routes.rs` solves this once at the architectural level with `resolve_app_href(base, path)` and `<AppLink>`, and `scripts/arch_check.sh` blocks any file outside `routes.rs` from importing `leptos_router::components::A` directly.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Single Navigation Primitive",
                    body: "Fixing a bug once in a wrapper component and adding a lint rule guarantees the exact same subpath 404 bug can never return in any future topic.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-app/src/routes.rs",
                    lang: CodeLang::Rust,
                    code: "pub const BASE_PATH: &str = match option_env!(\"VIZ_BASE_PATH\") {\n    Some(value) => value,\n    None => \"\",\n};\n\npub fn resolve_app_href(base: &str, path: &str) -> String {\n    let base_clean = base.trim_end_matches('/');\n    let path_clean = path.trim_start_matches('/');\n    if base_clean.is_empty() {\n        if path_clean.is_empty() { \"/\".to_string() } else { format!(\"/{path_clean}\") }\n    } else if path_clean.is_empty() {\n        format!(\"{base_clean}/\")\n    } else {\n        format!(\"{base_clean}/{path_clean}\")\n    }\n}\n\n#[component]\npub fn AppLink(\n    #[prop(into)] href: TextProp,          // Accepts &str, String, or closure\n    #[prop(optional)] exact: bool,\n    #[prop(optional, into)] class: TextProp,\n    children: Children,\n) -> impl IntoView {\n    let resolved_href = move || resolve_app_href(BASE_PATH, &href.get());\n    let resolved_class = move || class.get().to_string();\n    view! { <A href=resolved_href exact=exact attr:class=resolved_class>{children()}</A> }\n}",
                    focus_lines: &[1, 6, 20, 25],
                    annotations: &[
                        LineNote {
                            lines: "L1–L4",
                            note: "`option_env!` runs during compilation, so zero runtime config fetch is needed.",
                        },
                        LineNote {
                            lines: "L7–L8",
                            note: "Trimming slashes avoids double slashes like `\"/viz-learner//docs\"`.",
                        },
                        LineNote {
                            lines: "L25",
                            note: "Passing a closure `resolved_href` keeps the link reactive if `href` changes dynamically.",
                        },
                    ],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::App,
        slug: "reactivity",
        number: "20",
        short_title: "Reactivity",
        title: "Fine-Grained Reactive DAGs, Signals & Context",
        subtitle: "How Leptos updates exact DOM attributes without Virtual DOM diffing, using HomePage, Navbar, and DocsPage as examples.",
        files: &[
            "crates/viz-app/src/pages/home.rs",
            "crates/viz-app/src/components/navbar.rs",
            "crates/viz-app/src/pages/docs.rs",
        ],
        cs_tags: &["DAGs", "Reactive Signals", "Context"],
        rust_concepts: &[
            RustConcept {
                term: "RwSignal<T>",
                meaning: "A reactive read/write cell. Reading inside a closure subscribes that DOM node or Memo to future updates.",
            },
            RustConcept {
                term: "Memo<T>",
                meaning: "A cached derived signal that recomputes only when its upstream signals change.",
            },
            RustConcept {
                term: "move || ...",
                meaning: "A closure taking ownership of captured variables (`Copy` signals are duplicated cleanly so they stay usable).",
            },
            RustConcept {
                term: ".into_any()",
                meaning: "Type-erases two different `if`/`else` view branches into one shared `AnyView` type.",
            },
        ],
        sections: &[DocSection {
            id: "reactive-dag",
            heading: "1. Reactive Dependency Graphs (DAGs)",
            paragraphs: &[
                "Virtual DOM frameworks re-run entire component functions on every state update and diff two trees to discover changes. During a 60fps animation, that means re-running work for elements that did not move.",
                "Leptos runs a component function once to build the DOM and wires closures directly to reactive Signals. When `selected_category` changes in `HomePage`, `filtered_topics` (a `Memo`) recomputes and only the topic grid updates—the navbar, theme button, and filter pills stay completely untouched.",
            ],
            callout: Some(DocCallout {
                kind: CalloutKind::CsConcept,
                title: "CS Concept: Directed Acyclic Graphs (DAGs)",
                body: "Signal reads register directed edges from producer (RwSignal) to consumer (Memo, Effect, or DOM attribute). Because updates propagate in topological order with no cycles, derived state stays consistent without wasted recomputation.",
            }),
            snippets: &[CodeSnippet {
                label: "crates/viz-app/src/pages/home.rs",
                lang: CodeLang::Rust,
                code: "let selected_category = RwSignal::new(TopicCategory::All);\nlet theme = use_context::<ThemeController>(); // Read global context\n\n// Cached derivation: reruns ONLY when `selected_category` changes\nlet filtered_topics = Memo::new(move |_| {\n    let cat = selected_category.get();           // Registers dependency edge\n    TOPICS\n        .iter()\n        .copied()\n        .filter(|t| cat == TopicCategory::All || t.category == cat)\n        .collect::<Vec<_>>()\n});\n\n// Different branches return different concrete types -> `.into_any()`\nif topic.status == TopicStatus::Live {\n    view! { <AppLink href=topic.route class=\"topic-card\">...</AppLink> }.into_any()\n} else {\n    view! { <article class=\"topic-card\">...</article> }.into_any()\n}",
                focus_lines: &[1, 2, 5, 6, 16, 18],
                annotations: &[
                    LineNote {
                        lines: "L1",
                        note: "In Leptos 0.8, `RwSignal` is `Copy`, so multiple button click closures can capture `selected_category` without `.clone()`.",
                    },
                    LineNote {
                        lines: "L2",
                        note: "`use_context::<T>()` fetches a value provided higher in the tree by `provide_context(...)`—avoiding prop drilling.",
                    },
                    LineNote {
                        lines: "L16–L18",
                        note: "Because Rust `if`/`else` expressions must return a single type, `.into_any()` unifies `<AppLink>` and `<article>`.",
                    },
                ],
            }],
        }],
    },
    DocChapter {
        part: StudyPart::App,
        slug: "browser-ffi",
        number: "21",
        short_title: "Browser FFI",
        title: "Ownership, `Rc<RefCell>`, `Arc<AtomicI32>` & `web-sys`",
        subtitle: "The most interesting Rust concepts in the frontend: driving 60fps `requestAnimationFrame` loops, `Send + Sync` cleanup hooks, keyboard events, and `localStorage`.",
        files: &[
            "crates/viz-app/src/engine/player.rs",
            "crates/viz-app/src/components/theme.rs",
        ],
        cs_tags: &["Concurrency Bounds", "FFI", "Interior Mutability"],
        rust_concepts: &[
            RustConcept {
                term: "Rc<RefCell<T>>",
                meaning: "Single-threaded shared ownership (`Rc`) plus runtime-checked mutability (`RefCell`)—ideal for JS callbacks on the main thread.",
            },
            RustConcept {
                term: "Arc<AtomicI32>",
                meaning: "Thread-safe atomic counter implementing `Send + Sync`, required by Leptos `on_cleanup` closures.",
            },
            RustConcept {
                term: "Closure::wrap",
                meaning: "Boxes a Rust closure so JavaScript APIs like `requestAnimationFrame` can invoke it safely.",
            },
            RustConcept {
                term: "JsCast",
                meaning: "Safe runtime casts (`dyn_into`, `dyn_ref`) between generic JS values and typed DOM elements.",
            },
        ],
        sections: &[
            DocSection {
                id: "raf-send-sync",
                heading: "1. Why `player.rs` Uses Both `Rc<RefCell>` and `Arc<AtomicI32>`",
                paragraphs: &[
                    "A `requestAnimationFrame` callback must reschedule itself on every frame, so the closure needs a handle to itself. In Rust, self-referential closures use `Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>`—allowing the closure to store itself inside the `Option` and clear it when paused to avoid leaking memory.",
                    "However, Leptos's `on_cleanup(...)` signature requires `Send + Sync + 'static` (so the framework stays compatible with multi-threaded SSR targets). `Rc` is not `Send`/`Sync`, so the animation frame ID is stored in `Arc<AtomicI32>` instead. Calling `raf_id.swap(NO_RAF, Ordering::AcqRel)` inside `on_cleanup` safely cancels any pending frame when navigating away.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Frame-Rate-Independent Delta Time",
                    body: "Different displays refresh at 60Hz, 120Hz, or drop frames in background tabs. Computing `dt = (timestamp - prev).clamp(0.0, 100.0)` ensures animations advance smoothly at consistent wall-clock speed and never jump wildly after tab switching.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-app/src/engine/player.rs",
                    lang: CodeLang::Rust,
                    code: "const NO_RAF: i32 = -1;\ntype RafCallbackSlot = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;\n\nlet raf_id = Arc::new(AtomicI32::new(NO_RAF));\nlet raf_id_cleanup = Arc::clone(&raf_id);\n\n// `on_cleanup` requires Send + Sync -> Arc<AtomicI32> satisfies both\non_cleanup(move || {\n    cancel_raf(&raf_id_cleanup);\n});\n\nfn cancel_raf(raf_id: &Arc<AtomicI32>) {\n    // Atomically read old frame ID and replace with NO_RAF in one operation\n    let id = raf_id.swap(NO_RAF, Ordering::AcqRel);\n    if id != NO_RAF && let Some(window) = web_sys::window() {\n        let _ = window.cancel_animation_frame(id);\n    }\n}",
                    focus_lines: &[2, 4, 8, 14],
                    annotations: &[
                        LineNote {
                            lines: "L2",
                            note: "A `type` alias keeps the nested `Rc<RefCell<Option<Closure<...>>>>` signature readable and satisfies Clippy's `type_complexity` lint.",
                        },
                        LineNote {
                            lines: "L8–L10",
                            note: "Prevents zombie animation loops if the user switches routes while sorting is playing.",
                        },
                        LineNote {
                            lines: "L14",
                            note: "`swap` ensures each frame ID is canceled at most once.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "keyboard-theme",
                heading: "2. Keyboard Shortcuts & Theme DOM Updates",
                paragraphs: &[
                    "`PlayerController` attaches a global keydown listener using `window_event_listener(ev::keydown, ...)` and removes it in `on_cleanup`. `is_editable_target` checks whether the user is typing inside `<input>`, `<textarea>`, or `<select>` so Space and Arrow keys never hijack form controls.",
                    "`theme.rs` reads `localStorage` or `matchMedia(\"(prefers-color-scheme: dark)\")`, writes `data-theme` onto `<html>`, and updates `<meta id=\"theme-color-meta\">` via `dyn_into::<HtmlMetaElement>()`.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "crates/viz-app/src/engine/player.rs",
                    lang: CodeLang::Rust,
                    code: "let handle = window_event_listener(leptos::ev::keydown, move |ev: web_sys::KeyboardEvent| {\n    if ev.meta_key() || ev.ctrl_key() || ev.alt_key() {\n        return;                         // Preserve browser/OS shortcuts\n    }\n    if is_editable_target(ev.target()) {\n        return;                         // Ignore keys while typing in inputs\n    }\n    match ev.code().as_str() {\n        \"Space\" => { ev.prevent_default(); controller.toggle_play(); }\n        \"ArrowLeft\" => controller.step_back(),\n        \"ArrowRight\" => controller.step_forward(),\n        \"KeyR\" => controller.reset(),\n        _ => {}\n    }\n});\non_cleanup(move || handle.remove());",
                    focus_lines: &[1, 9, 16],
                    annotations: &[
                        LineNote {
                            lines: "L1",
                            note: "Leptos's `window_event_listener` wraps JS `addEventListener` and returns a `Send + Sync` handle for safe removal.",
                        },
                        LineNote {
                            lines: "L9",
                            note: "`ev.prevent_default()` stops Space from scrolling the page down when toggling playback.",
                        },
                        LineNote {
                            lines: "L16",
                            note: "Removing the listener when leaving a visualizer prevents duplicate handlers on return.",
                        },
                    ],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::App,
        slug: "sorting-ui",
        number: "22",
        short_title: "Sorting UI",
        title: "Interactive Sorting Studio, URL Sync & Playback Dock",
        subtitle: "Connecting pure-Rust sorting timelines to URL query parameters, Retina SVG bars, and accessible playback controls.",
        files: &[
            "crates/viz-app/src/topics/sorting.rs",
            "crates/viz-app/src/components/playback_dock.rs",
        ],
        cs_tags: &["URL State", "SVG Interpolation", "Accessibility"],
        rust_concepts: &[
            RustConcept {
                term: "str::parse::<T>()",
                meaning: "Converts a string into any numeric type implementing `FromStr`, returning `Result<T, Err>` instead of throwing.",
            },
            RustConcept {
                term: "replace_state_with_url",
                meaning: "Updates the browser address bar query string without adding a new Back-button history entry.",
            },
            RustConcept {
                term: "view! brace rule",
                meaning: "Expressions containing `>=` inside `view!` attributes must be wrapped in `{...}` so the JSX-like parser does not confuse `>` with closing the tag.",
            },
        ],
        sections: &[
            DocSection {
                id: "url-sync-state",
                heading: "1. Bookmarkable State via URL Query Parameters",
                paragraphs: &[
                    "When Sorting Studio mounts, `read_initial_query()` parses `?algo=quick&preset=reversed&n=10&seed=42&step=14` using `web_sys::UrlSearchParams`. Whenever playback pauses or the user changes algorithm/preset/size/step, an `Effect` calls `history.replace_state_with_url(...)` to keep the address bar synchronized.",
                    "Because every state field falls back safely to defaults on missing or invalid query values, malformed URLs never panic or break the page.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "crates/viz-app/src/topics/sorting.rs",
                    lang: CodeLang::Rust,
                    code: "Effect::new(move |_| {\n    let algo = algorithm.get();\n    let p = preset.get();\n    let n = array_len.get();\n    let s = seed.get();\n    let step = player.step_index.get();\n    let playing = player.is_playing.get();\n    // Avoid rewriting URL 60 times per second while animating\n    if !playing {\n        replace_query_url(algo, p, n, s, step);\n    }\n});",
                    focus_lines: &[9, 10],
                    annotations: &[LineNote {
                        lines: "L9",
                        note: "Syncing only when paused keeps browser history API calls off the hot animation path.",
                    }],
                }],
            },
            DocSection {
                id: "playback-dock-a11y",
                heading: "2. Accessible Playback Dock & Macro Pitfalls",
                paragraphs: &[
                    "`PlaybackDock` is reused across every timeline-based visualizer. It displays the scrubbable `<input type=\"range\">`, step counter (`tabular-nums` prevents width jitter), and five >=44x44px transport buttons annotated with `aria-label` and `aria-keyshortcuts`.",
                    "A subtle Rust/Leptos lesson caught during development: writing `disabled=move || x >= y` without curly braces caused the `rstml` parser to treat `>` as closing the `<button>` tag and swallow the following `on:click` handler. Wrapping it in `disabled={move || x >= y}` fixes the ambiguity completely.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "How Clippy Caught a Macro Bug",
                    body: "Because `on:click` got swallowed inside the attribute string, `step_forward` became dead code—and Clippy with `-D warnings` immediately caught the silent bug before it ever reached a browser.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-app/src/components/playback_dock.rs",
                    lang: CodeLang::Rust,
                    code: "<button\n    type=\"button\"\n    class=\"dock-btn\"\n    aria-label=\"Next step\"\n    aria-keyshortcuts=\"ArrowRight\"\n    // Braces prevent `>` inside `>=` from prematurely closing `<button>`\n    disabled={move || player.step_index.get() >= player.max_index()}\n    on:click=move |_| player.step_forward()\n>",
                    focus_lines: &[5, 7],
                    annotations: &[
                        LineNote {
                            lines: "L5",
                            note: "`aria-keyshortcuts` exposes the global keyboard bindings to assistive technologies.",
                        },
                        LineNote {
                            lines: "L7",
                            note: "Always brace complex closures containing `<` or `>` inside Leptos `view!` attributes.",
                        },
                    ],
                }],
            },
        ],
    },
];
