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
                id: "beginner-routing-vocabulary",
                heading: "Start here: a URL is a path the app interprets",
                paragraphs: &[
                    "A browser address has parts. The host is the computer or service name. The path is the slash-separated location after the host, such as `/docs/primitives`. A query string begins with `?` and carries optional settings such as `?algo=quick&step=3`. A fragment begins with `#` and is not sent to a server. Client-side routing means JavaScript or WASM code reads the path and chooses which component to display without downloading a new page.",
                    "A single-page application, or SPA, downloads one HTML shell and then swaps components as the path changes. Static hosting means the server mostly returns files; it does not run the app's Rust code for every route. That is why deep links need a fallback page such as `404.html`: the host cannot find a real file for `/docs/primitives`, so it returns the shell and the client router takes over.",
                    "A route is a pattern connecting a path shape to a component. `:slug` is a named dynamic segment: in `/docs/:slug`, the actual segment `primitives` is captured as the slug value. A base path is a prefix under which the whole app lives. Locally the base can be empty; on GitHub Pages this repository lives under `/viz-learner/`.",
                    "Worked URL: `/viz-learner/docs/primitives?x=1` has base `/viz-learner`, route path `/docs/primitives`, captured slug `primitives`, and query `x=1`. The router should match `/docs/:slug` only after removing the base prefix. An anchor written as `/docs/primitives` without the base would leave the deployed folder and fail.",
                    "Beginner trap: HTTP status 404 means 'not found' at the file-serving layer. In an SPA fallback setup, the host may intentionally return the app shell with a 404 status for a deep link; the client router then renders the correct chapter. The status and the rendered page answer different layers of the same request.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: names are matched, not just displayed",
                    body: "A slug is a stable, URL-friendly identifier. Routes, chapter lookup, and neighbor links all agree on slugs. Changing a slug without updating links breaks bookmarks, which is why tests assert slug uniqueness.",
                }),
                snippets: &[],
            },
            DocSection {
                id: "boot-error-boundary",
                heading: "1. Booting the App & Fault Isolation",
                paragraphs: &[
                    "`main.rs` is only 15 lines long. In debug builds it installs `console_error_panic_hook::set_once()` so an unexpected panic logs a readable Rust stack trace to the browser console, then calls `mount_to_body(App)`; release builds omit that debug-only hook. Inside `app.rs`, `<App />` provides global theme and code-language context, configures `<Router base=BASE_PATH>`, and wraps `<Routes>` inside Leptos `<ErrorBoundary>` (the navbar stays outside that boundary). If a single route throws a rendering error, the user sees a clean recovery view with a link back to Topics instead of a blank screen.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "crates/viz-app/src/main.rs & app.rs",
                    lang: CodeLang::Rust,
                    code: "fn main() {\n    #[cfg(debug_assertions)]\n    console_error_panic_hook::set_once(); // Debug-only readable panics\n    mount_to_body(App);                   // Mount root component to <body>\n}\n\n#[component]\npub fn App() -> impl IntoView {\n    provide_theme();                      // Global Light/Dark signal context\n\n    view! {\n        <Router base=BASE_PATH>\n            <Navbar />\n            <main class=\"app-main\">\n                <ErrorBoundary fallback=|errors| { /* recovery card */ }>\n                    <Routes fallback=NotFoundPage>\n                        <Route path=path!(\"/\") view=HomePage />\n                        <Route path=path!(\"/topics/sorting\") view=SortingStudioPage />\n                        <Route path=path!(\"/docs\") view=DocsPage />\n                        <Route path=path!(\"/docs/:slug\") view=DocsPage />\n                    </Routes>\n                </ErrorBoundary>\n            </main>\n        </Router>\n    }\n}",
                    focus_lines: &[3, 4, 13, 16, 21],
                    annotations: &[
                        LineNote {
                            lines: "L3",
                            note: "The panic hook is debug-only; release builds rely on the error boundary and tests instead of shipping console diagnostics.",
                        },
                        LineNote {
                            lines: "L13",
                            note: "`BASE_PATH` is `\"\"` locally and `\"/viz-learner\"` when built with `VIZ_BASE_PATH=/viz-learner`.",
                        },
                        LineNote {
                            lines: "L16",
                            note: "`<ErrorBoundary>` catches errors inside any child route and renders the `fallback` closure.",
                        },
                        LineNote {
                            lines: "L21",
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
            DocSection {
                id: "beginner-boot-checkpoint",
                heading: "Beginner checkpoint: mount once, recover locally, resolve links centrally",
                paragraphs: &[
                    "Mounting means attaching the component tree to a real DOM root. `main` runs once, installs a panic hook for readable console errors, and mounts `<App />`. A panic hook is a callback invoked when Rust panics; it improves diagnostics but does not make the panic harmless. The `<ErrorBoundary>` is the recovery layer: if a child route fails while rendering, it shows the fallback instead of leaving a blank page.",
                    "Context is environment values provided near the root and read by descendants. `provide_theme()` publishes theme state so deep components do not need the same prop threaded through every layer; that threading is called prop drilling. Context is still explicit state, not a global variable that any code can mutate silently.",
                    "Compile-time environment reading with `option_env!` bakes `VIZ_BASE_PATH` into the binary when it is present at build time. That means changing the server environment after deployment does not change the compiled base path. Production and local builds intentionally produce different binaries.",
                    "Worked link resolution: base `/viz-learner/` becomes clean base `/viz-learner`; path `/docs` becomes clean path `docs`; joining with one slash gives `/viz-learner/docs`. Empty base and empty path produce `/`. Trimming repeated slashes prevents accidental double slashes, which some hosts treat as different paths.",
                    "Self-check: why ban direct router anchors outside `routes.rs`? Because the bug is systematic, not typographical. One wrapper plus one lint rule protects every future page. Fixing links one by one would leave the same failure available to the next contributor.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Isolate failure at the smallest useful boundary",
                    body: "A route error should replace that route, not the navigation shell or theme state. Error boundaries choose the blast radius deliberately: enough context to recover, not so much that one broken view hides the whole app.",
                }),
                snippets: &[],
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
        sections: &[
            DocSection {
                id: "beginner-reactivity-vocabulary",
                heading: "Start here: a signal is a value other code subscribes to",
                paragraphs: &[
                    "The DOM is the browser's live tree of elements. State is the information that can change, such as the selected topic category or the current animation step. A signal is a reactive cell holding state. Reading a signal inside a tracked closure subscribes that closure: when the value changes, the framework knows exactly which computations and DOM attributes depend on it.",
                    "A `Memo` is a derived signal: a cached value recomputed only when its tracked inputs change. An `Effect` is a side-effect runner for actions such as updating a URL; it is not meant to produce a displayed value. A closure is an anonymous function that captures variables from its surroundings. `move || ...` transfers ownership of captured variables into that function; Leptos signals are `Copy`, so the same signal handle can be captured by several closures.",
                    "A dependency graph has directed edges from producer to consumer. A DAG is a directed acyclic graph, meaning edges point one way and cannot loop. Topological order means producers update before consumers. Fine-grained updates mean only subscribed attributes or subtrees change. That contrasts with a Virtual DOM, an in-memory description of the page that a framework diffs—compares—to find changes after re-rendering.",
                    "Worked category click: the user selects DSA. The `selected_category` signal changes, the `filtered_topics` memo is marked stale and recomputes, and the topic-grid closure updates its DOM children. The navbar and theme button did not read that signal, so they are not rebuilt.",
                    "Beginner trap: reading a signal outside a tracked closure does not subscribe anything. Calling `.get_untracked()` deliberately reads the current value without creating a dependency. Tracking is invisible but deterministic: the dependency is registered by the read itself.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: push invalidation, pull evaluation",
                    body: "Writing a signal pushes a stale mark through the dependency graph. Reading a memo later pulls the recomputation. This lazy-plus-eager combination avoids both needless work and stale displayed values.",
                }),
                snippets: &[],
            },
            DocSection {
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
            },
            DocSection {
                id: "beginner-reactivity-checkpoint",
                heading: "Beginner checkpoint: reads create edges; writes propagate along them",
                paragraphs: &[
                    "Imagine three boxes: a writable signal S, a memo M that reads S, and a DOM text node that reads M. Writing S does not immediately redraw the page. It marks M stale; when the framework flushes updates, M recomputes if needed and the text closure reads the fresh value. The dependency edges were created during those tracked reads.",
                    "Effects are for synchronization with the outside world, such as writing the URL or playing a sound. They should not normally derive displayed values; a Memo is cleaner for derivation. If an Effect writes a signal that it also reads, it can create a cycle. The DAG rule—no cyclic dependencies—prevents update loops and ambiguous ordering.",
                    "Context solves a different problem from signals. A signal is a changing value; context is the mechanism for finding a controller provided by an ancestor. `use_context::<ThemeController>()` returns an optional handle. The navbar can then read the controller's own mode signal. Provider placement determines which subtree can access it.",
                    "`.into_any()` is a type-level adapter. Two branches of an `if` produce view types with different concrete Rust types, but a function or closure must return one type. Converting both to `AnyView` erases that difference after rendering structure is known. It is not a runtime cast of arbitrary data.",
                    "Self-check: a component reads a signal only inside an `on:click` handler. Will it update when the signal changes? No. Event handlers run later and usually read untracked values; subscriptions are registered in tracked computations such as memos, effects, and view closures.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Derive with Memo; synchronize with Effect",
                    body: "Ask what the work produces. A value shown on screen belongs in a Memo or DOM closure. A push to the browser URL, audio device, or storage belongs in an Effect or event handler. The distinction keeps data flow acyclic and testable.",
                }),
                snippets: &[],
            },
        ],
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
                id: "beginner-ffi-vocabulary",
                heading: "Start here: Rust and JavaScript meet at a typed boundary",
                paragraphs: &[
                    "FFI means foreign function interface: code in one language calling code written in another. Here Rust calls browser APIs through generated bindings in `web-sys` and `wasm-bindgen`. A binding is a typed wrapper whose Rust signature describes a JavaScript object or function. The browser still owns the real DOM object; Rust holds a handle that can call methods on it.",
                    "A callback is a function handed to another system to run later. `requestAnimationFrame` registers a callback the browser invokes before painting the next frame. The browser event loop is the repeating cycle that processes timers, input, network results, and animation callbacks on the main thread. Work queued there runs one callback at a time unless separate worker threads are explicitly created.",
                    "Ownership across that boundary is subtle. `Rc<T>` is reference-counted shared ownership for one thread: clones increase a counter, and the value is dropped when the counter reaches zero. `RefCell<T>` checks borrowing at runtime instead of compile time; borrowing twice mutably panics. Together `Rc<RefCell<T>>` lets multiple single-threaded callbacks share and mutate a slot.",
                    "`Arc<T>` is the thread-safe cousin of `Rc`, using atomic reference counting. Atomic means an operation is indivisible with respect to other threads, so counters are not corrupted by simultaneous increments. `Send` means a value can move to another thread; `Sync` means references can be shared safely. Leptos cleanup hooks require `Send + Sync + 'static`, where `'static` means no borrowed local data.",
                    "Worked lifecycle: pressing Play schedules a frame callback. The callback advances progress, schedules itself again, and stores its frame id. Pressing Pause or leaving the page runs cleanup, cancels the pending frame, clears the callback slot, and sets the id to the sentinel `-1`. Without cleanup, a zombie callback—one whose owner page is gone—could keep running.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: choose ownership from the threading contract",
                    body: "Single-thread callback slot: `Rc<RefCell<_>>`. Cleanup handle shared with a framework that demands thread safety: `Arc<AtomicI32>`. The type is not decoration; it encodes who may access the value, from where, and for how long.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-ffi-checkpoint",
                heading: "Beginner checkpoint: timestamps, targets, and safe casts",
                paragraphs: &[
                    "An animation timestamp is the browser's clock reading for the current frame. Delta time, usually shortened to dt, is the difference between consecutive timestamps. Dividing dt by the desired step duration converts elapsed wall-clock time into fractional step progress. Clamping dt prevents a background tab or dropped frame from producing one enormous jump when the page becomes visible again.",
                    "An event target is the object an event is aimed at. For keyboard events, the target might be the page body or a text input. Checking whether the target is editable prevents Space from toggling playback while the user is typing a custom array. Modifier keys are keys such as Ctrl, Alt, and Meta; preserving browser and operating-system shortcuts is safer than hijacking every key combination.",
                    "`JsCast` performs checked conversion between a generic JavaScript value and a typed DOM wrapper. `dyn_into::<HtmlMetaElement>()` asks whether the element really is a meta element and returns an error if not. Runtime checking is unavoidable because the DOM object was created by the browser, not by Rust's type system.",
                    "Theme persistence uses `localStorage`, a browser key-value store that survives reloads for that origin. The media query `(prefers-color-scheme: dark)` asks the operating system or browser preference. Priority is explicit: saved choice first, operating-system preference second, light default last. Writing `data-theme` on the root element lets CSS variables switch every component at once.",
                    "Self-check: why does the cleanup handle store only the frame id in an `Arc`, while the closure itself lives in `Rc<RefCell<_>>`? The closure is only invoked on the browser main thread, so single-threaded sharing suffices. The cleanup hook has a stricter `Send + Sync` signature, so the small integer handle uses the thread-safe atomic type.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Every registration needs a paired removal",
                    body: "Listeners, animation frames, and callbacks are resources. Creating them without a cleanup path leaks work and can duplicate behavior after navigation. Pair each registration with the exact handle needed to cancel it.",
                }),
                snippets: &[],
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
                id: "beginner-sorting-ui-vocabulary",
                heading: "Start here: the address bar is a saved-workspace format",
                paragraphs: &[
                    "Page state is the set of choices that define the current view: algorithm, preset, array length, seed, custom values, and animation step. A query string encodes some of that state after `?`, as key-value pairs joined by `&`. Parsing means converting text such as `\"14\"` into a typed number or enum; parsing can fail, so safe code supplies defaults.",
                    "Clamping means forcing a number into an allowed range, such as array length between 6 and 18. Replace-state changes the current browser URL without adding a Back-button entry. Push-state would add a history entry for every move. The sorting studio replaces while paused, because writing history sixty times per second would make navigation useless.",
                    "SVG is a vector drawing format described by elements and coordinates. A `viewBox` defines the coordinate rectangle that scales to the displayed size. Interpolation calculates positions between timeline frames. Retina sharpness comes from vector shapes being redrawn at device resolution rather than magnifying pixels.",
                    "Accessibility means people using assistive technology or keyboard-only input can operate the page. `aria-label` gives a control an accessible name. `aria-keyshortcuts` advertises keyboard commands. Focus is the element currently receiving keyboard input. A 44-pixel target is a minimum practical touch size. Tabular numerals keep digits the same width so counters do not jitter.",
                    "Worked deep link: `?algo=quick&preset=reversed&n=10&seed=42&step=14` is parsed field by field. Invalid pieces fall back independently: a bad algorithm becomes Bubble, a bad number becomes the default, and an excessive step clamps to the final frame. The page therefore degrades instead of failing.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: serialize only the smallest reproducible state",
                    body: "The URL stores choices, not pixels or the whole timeline. Rebuilding the timeline from those choices is deterministic, so a short link can reproduce a long animation exactly.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-ui-state-checkpoint",
                heading: "Beginner checkpoint: one source of truth, two representations",
                paragraphs: &[
                    "The in-memory signals are the source of truth while the page runs. The URL is a serialized representation used to restore that truth after reload or sharing. An Effect synchronizes memory to URL when paused; initial query parsing synchronizes URL to memory when the page mounts. Keeping directions separate avoids a feedback loop where writing the URL immediately triggers another write.",
                    "Parsing with `str::parse::<T>()` returns `Result<T, E>`, where `E` is the error type. The turbofish `::<T>` explicitly chooses the target type when the compiler cannot infer it from context. `.ok()` converts a successful result to `Some` and an error to `None`; `.unwrap_or(default)` then supplies a safe fallback.",
                    "Race mode is the same player driving two timelines. When the shorter timeline ends, `frame_clamped` keeps showing its last frame while the longer one continues. That is why race mode needs a maximum total step count and a per-stage finished indicator.",
                    "The `view!` brace rule is a parser-boundary lesson. Inside a tag, a bare `>` can be read as the end of the tag, especially inside an attribute expression. Wrapping the closure in braces tells the macro parser where the expression ends. The resulting bug was silent because the click handler was swallowed as attribute text until Clippy found dead code.",
                    "Self-check: if a shared link opens step 14 but the selected algorithm has only 10 frames, what should happen? The step clamps to frame 9. The link remains usable even though it was hand-edited or generated by a different timeline length.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Make shared state boring",
                    body: "A good deep link is short, stable, validated, and reconstructible. Users should be able to paste it into a bug report and see the same algorithm, input, and step without sending screenshots of hidden controls.",
                }),
                snippets: &[],
            },
        ],
    },
];
