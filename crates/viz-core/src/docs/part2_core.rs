use super::highlight::CodeLang;
use super::{
    CalloutKind, CodeSnippet, DocCallout, DocChapter, DocSection, LineNote, RustConcept, StudyPart,
};

pub const CHAPTERS: &[DocChapter] = &[
    DocChapter {
        part: StudyPart::Core,
        slug: "timeline-easing",
        number: "03",
        short_title: "Timeline & Easing",
        title: "Generics, Ownership & the Deterministic Timeline",
        subtitle: "How one generic Timeline<S> powers every animation and how pure math functions create smooth motion.",
        files: &[
            "crates/viz-core/src/engine/timeline.rs",
            "crates/viz-core/src/engine/easing.rs",
        ],
        cs_tags: &["Generics", "Determinism", "Interpolation"],
        rust_concepts: &[
            RustConcept {
                term: "Timeline<S>",
                meaning: "A generic struct parameterized over any state type `S` (sorting bars, graph scenes, counters).",
            },
            RustConcept {
                term: "impl Into<String>",
                meaning: "Accepts either `&str` or an owned `String` and converts it seamlessly via `.into()`.",
            },
            RustConcept {
                term: "Vec<T>",
                meaning: "A growable, heap-allocated, contiguous array that owns its elements.",
            },
            RustConcept {
                term: "saturating_sub",
                meaning: "Subtracts integers safely, clamping at 0 instead of panicking on underflow.",
            },
        ],
        sections: &[
            DocSection {
                id: "generic-timeline",
                heading: "1. Generic `StepFrame<S>` and `Timeline<S>`",
                paragraphs: &[
                    "If animations updated mutable state inside timers, stepping backward or scrubbing a slider would be fragile and nearly impossible to unit-test. Instead, Viz Learner represents an entire animation as a `Timeline<S>`: an ordered `Vec` of immutable snapshots.",
                    "Making `StepFrame<S>` and `Timeline<S>` generic over `S` means the playback engine never needs to know whether it is animating sorting bars, message packets, or a counter. The compiler monomorphizes specialized machine code for each concrete `S`—giving you reuse with zero runtime overhead.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Monomorphization",
                    body: "Rust generics compile like type-checked templates. `Timeline<SortState>` and `Timeline<i32>` generate distinct, tightly packed structs in memory with no boxing or dynamic dispatch.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/engine/timeline.rs",
                    lang: CodeLang::Rust,
                    code: "#[derive(Clone, Debug, PartialEq)]\npub struct StepFrame<S> {\n    pub state: S,                       // Immutable snapshot at this step\n    pub phase: &'static str,            // Badge label e.g. \"Compare\", \"Swap\"\n    pub narration: String,              // Dynamic step explanation\n    pub pseudocode_line: Option<usize>, // Highlighted line, if any\n}\n\n#[derive(Clone, Debug, PartialEq)]\npub struct Timeline<S> {\n    frames: Vec<StepFrame<S>>,          // Private field enforces invariants\n}\n\nimpl<S> Timeline<S> {\n    pub fn push(\n        &mut self,\n        state: S,\n        phase: &'static str,\n        narration: impl Into<String>,   // Accepts &str OR String\n        pseudocode_line: Option<usize>,\n    ) {\n        self.frames.push(StepFrame {\n            state,\n            phase,\n            narration: narration.into(),\n            pseudocode_line,\n        });\n    }\n\n    pub fn last_index(&self) -> usize {\n        self.frames.len().saturating_sub(1) // Never underflows on empty Vec\n    }\n\n    pub fn frame(&self, index: usize) -> Option<&StepFrame<S>> {\n        self.frames.get(index)          // Bounds-checked borrow, never panics\n    }\n}",
                    focus_lines: &[2, 11, 19, 31, 35],
                    annotations: &[
                        LineNote {
                            lines: "L11",
                            note: "Keeping `frames` private ensures callers inspect frames safely through `frame()`, `len()`, and `frames()`.",
                        },
                        LineNote {
                            lines: "L19",
                            note: "`impl Into<String>` is syntactic sugar for a generic bound `<T: Into<String>>`.",
                        },
                        LineNote {
                            lines: "L31",
                            note: "Plain `0usize - 1` panics in debug builds or wraps to `usize::MAX` in release; `saturating_sub` returns `0`.",
                        },
                        LineNote {
                            lines: "L35",
                            note: "`Vec::get` returns `Option<&StepFrame<S>>`—borrowing a reference without cloning the entire state.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "easing-math",
                heading: "2. Pure Easing & Arc-Lift Math",
                paragraphs: &[
                    "Each frame in `Timeline<S>` is discrete, but human eyes follow continuous motion. Between step `k` and step `k + 1`, the browser's `requestAnimationFrame` loop advances `sub_progress` smoothly from `0.0` to `1.0`.",
                    "In `easing.rs`, every function first clamps its input to `[0.0, 1.0]` using `clamp01`. `ease_in_out_cubic` accelerates gently, cruises through the middle, and decelerates into the destination. `arc_lift` uses `sin(pi * t)` so two swapping bars curve past each other vertically instead of colliding horizontally.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/engine/easing.rs",
                    lang: CodeLang::Rust,
                    code: "use std::f64::consts::PI;\n\npub fn clamp01(t: f64) -> f64 {\n    t.clamp(0.0, 1.0)\n}\n\npub fn lerp(start: f64, end: f64, t: f64) -> f64 {\n    let clamped = clamp01(t);\n    start + (end - start) * clamped\n}\n\npub fn ease_in_out_cubic(t: f64) -> f64 {\n    let x = clamp01(t);\n    if x < 0.5 {\n        4.0 * x * x * x\n    } else {\n        // Last expression without a semicolon is implicitly returned\n        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0\n    }\n}\n\npub fn arc_lift(t: f64, peak: f64) -> f64 {\n    (clamp01(t) * PI).sin() * peak      // 0 at t=0, peak at t=0.5, 0 at t=1\n}",
                    focus_lines: &[9, 18, 23],
                    annotations: &[
                        LineNote {
                            lines: "L4",
                            note: "Rust attaches methods directly to primitive numeric types like `f64::clamp` and `f64::sin`.",
                        },
                        LineNote {
                            lines: "L18",
                            note: "Omitting the trailing semicolon makes the expression the return value of the `else` branch and function.",
                        },
                        LineNote {
                            lines: "L23",
                            note: "Using integer exponent `.powi(3)` is faster and more exact than floating-point `.powf(3.0)`.",
                        },
                    ],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "state-machines",
        number: "04",
        short_title: "State Machines",
        title: "Traits, Associated Types & Replayable Simulations",
        subtitle: "Extending precomputed timelines into interactive, event-driven simulations that support rewinding and branching.",
        files: &["crates/viz-core/src/engine/simulation.rs"],
        cs_tags: &["Traits", "Event Sourcing", "State Machines"],
        rust_concepts: &[
            RustConcept {
                term: "trait",
                meaning: "A shared contract of methods and types that concrete types implement (similar to an interface).",
            },
            RustConcept {
                term: "type State: Clone;",
                meaning: "An associated type: each implementor picks one exact State type that must implement `Clone`.",
            },
            RustConcept {
                term: "let Some(x) = ... else",
                meaning: "Early-return pattern matching: binds `x` on `Some`, otherwise executes the `else` block and exits.",
            },
        ],
        sections: &[
            DocSection {
                id: "trait-contract",
                heading: "1. Defining the `StateMachine` Trait",
                paragraphs: &[
                    "Sorting algorithms know all their steps upfront from an initial array. Future interactive visualizers (such as Pub-Sub brokers or Blockchain tampering) react to user commands dynamically. `StateMachine` models that contract cleanly as a pure function: `(state, command) -> StepOutcome<State>`.",
                    "Associated types (`type State`, `type Command`) prevent mismatched pairs: a `PubSubMachine` always receives `PubSubCmd` and produces `PubSubState`—no runtime type casts needed.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Event Sourcing",
                    body: "By recording the exact command history alongside the resulting `Timeline`, any session can be replayed deterministically, rewound to any step, or forked into an alternate timeline.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/engine/simulation.rs",
                    lang: CodeLang::Rust,
                    code: "pub struct StepOutcome<S> {\n    pub state: S,\n    pub phase: &'static str,\n    pub narration: String,\n    pub pseudocode_line: Option<usize>,\n}\n\npub trait StateMachine {\n    type State: Clone;      // Each machine declares its state shape\n    type Command: Clone;    // And its valid input commands\n\n    fn initial_state(&self) -> Self::State;\n    fn initial_narration(&self) -> String;\n    fn apply(&self, state: &Self::State, cmd: &Self::Command) -> StepOutcome<Self::State>;\n}",
                    focus_lines: &[8, 9, 10, 14],
                    annotations: &[
                        LineNote {
                            lines: "L9–L10",
                            note: "Associated types simplify signatures: `SimulationSession<M>` only takes one generic parameter instead of three.",
                        },
                        LineNote {
                            lines: "L14",
                            note: "`apply` borrows both `state` and `cmd` immutably and returns a brand-new `StepOutcome`—leaving history untouched.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "session-branching",
                heading: "2. Dispatching, Rewinding, and Branching",
                paragraphs: &[
                    "`SimulationSession<M>` wraps any type implementing `M: StateMachine`, keeps its command log in `commands: Vec<M::Command>`, and stores every snapshot in `timeline: Timeline<M::State>`.",
                    "Look at `truncate_and_dispatch`: if the user scrubs back to step 3 and triggers a new action, we rebuild the timeline from frames `0..=3`, truncate `commands` to match, and dispatch the new command. The `proptest!` suite proves replaying any random sequence of commands produces identical timelines every time.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/engine/simulation.rs",
                    lang: CodeLang::Rust,
                    code: "pub fn dispatch(&mut self, cmd: M::Command) {\n    // `let-else` avoids nested indentation and never unwraps\n    let Some(latest) = self.timeline.frames().last() else {\n        return;\n    };\n    let outcome = self.machine.apply(&latest.state, &cmd);\n    self.commands.push(cmd); // Moved into command history\n    self.timeline.push(\n        outcome.state,\n        outcome.phase,\n        outcome.narration,\n        outcome.pseudocode_line,\n    );\n}\n\npub fn truncate_and_dispatch(&mut self, step_index: usize, cmd: M::Command) {\n    let clamped = step_index.min(self.timeline.last_index());\n    let mut rebuilt = Timeline::new();\n    for frame in self.timeline.frames().iter().take(clamped + 1) {\n        rebuilt.push(frame.state.clone(), frame.phase, frame.narration.clone(), frame.pseudocode_line);\n    }\n    self.commands.truncate(clamped);\n    self.timeline = rebuilt;\n    self.dispatch(cmd);\n}",
                    focus_lines: &[3, 7, 19, 22],
                    annotations: &[
                        LineNote {
                            lines: "L3",
                            note: "`last()` returns `Option<&StepFrame<_>>`; if empty (impossible here), we return safely instead of panicking.",
                        },
                        LineNote {
                            lines: "L7",
                            note: "Note `&cmd` on line 6 borrowed `cmd` first, then line 7 moves ownership into `self.commands`.",
                        },
                        LineNote {
                            lines: "L19",
                            note: "`.take(clamped + 1)` keeps frames `0..=clamped` inclusive.",
                        },
                    ],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "primitives",
        number: "05",
        short_title: "Primitives",
        title: "Vector Geometry, `?` Operator & Shared Primitives",
        subtitle: "Reusable GraphStage (quadratic Bezier packet flow) and CellStrip (indexed arrays with pointers) that scale across dozens of topics.",
        files: &[
            "crates/viz-core/src/engine/graph.rs",
            "crates/viz-core/src/engine/strip.rs",
            "crates/viz-app/src/components/graph_stage.rs",
            "crates/viz-app/src/components/cell_strip.rs",
        ],
        cs_tags: &["Bezier Curves", "SVG Geometry", "Invariants"],
        rust_concepts: &[
            RustConcept {
                term: "? on Option",
                meaning: "If an expression is `None`, immediately return `None` from the function; otherwise unwrap the inner `Some` value.",
            },
            RustConcept {
                term: "filter_map",
                meaning: "Transforms an iterator while discarding any `None` items in one clean pass.",
            },
            RustConcept {
                term: "Iterator::all",
                meaning: "Returns `true` if every element satisfies a predicate, short-circuiting on the first failure.",
            },
        ],
        sections: &[
            DocSection {
                id: "graph-stage",
                heading: "1. GraphStage: Nodes, Curved Edges & Moving Packets",
                paragraphs: &[
                    "Distributed systems, CI/CD pipelines, Merkle trees, and network protocols all share one visual vocabulary: labeled nodes connected by directed edges carrying moving packets. `viz-core::engine::graph` defines pure coordinate math (`Point`, `GraphNode`, `GraphEdge`, `GraphPacket`, `GraphScene`).",
                    "To curve an edge neatly between two points `P0` and `P2`, `quadratic_control_point` finds their midpoint, rotates the direction vector `(dx, dy)` by 90 degrees to get the perpendicular normal `(-dy / len, dx / len)`, and offsets by `curve_offset`. The `?` operator in `packet_position` safely aborts if an edge or node ID is missing.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Quadratic Bezier Curves",
                    body: "At parameter `t` in `[0, 1]`, a quadratic Bezier point equals `(1 - t)^2 * P0 + 2(1 - t)t * P1 + t^2 * P2`. It always starts at `P0` (`t=0`), ends at `P2` (`t=1`), and bows smoothly toward `P1`.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/engine/graph.rs",
                    lang: CodeLang::Rust,
                    code: "pub fn quadratic_control_point(from: Point, to: Point, offset: f64) -> Point {\n    let mid_x = (from.x + to.x) * 0.5;\n    let mid_y = (from.y + to.y) * 0.5;\n    let dx = to.x - from.x;\n    let dy = to.y - from.y;\n    let len = (dx * dx + dy * dy).sqrt();\n    if len <= f64::EPSILON {            // Guard against divide-by-zero\n        return Point::new(mid_x, mid_y);\n    }\n    let nx = -dy / len;                 // Unit perpendicular normal vector\n    let ny = dx / len;\n    Point::new(mid_x + nx * offset, mid_y + ny * offset)\n}\n\npub fn packet_position(&self, packet: &GraphPacket) -> Option<Point> {\n    let edge = self.edges.iter().find(|e| e.id == packet.edge_id)?;\n    let (p0, p1, p2) = self.edge_endpoints(edge)?;\n    Some(bezier_point(p0, p1, p2, packet.progress))\n}",
                    focus_lines: &[7, 10, 16, 17],
                    annotations: &[
                        LineNote {
                            lines: "L7",
                            note: "If two nodes overlap (`len == 0`), dividing by `len` would yield NaN. Early return keeps coordinates finite.",
                        },
                        LineNote {
                            lines: "L10–L11",
                            note: "Swapping components and negating one gives an orthogonal vector of unit length 1.",
                        },
                        LineNote {
                            lines: "L16–L17",
                            note: "The `?` operator replaces nested `match` blocks—if the edge or endpoint node is missing, `packet_position` returns `None`.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "cell-strip",
                heading: "2. CellStrip: Indexed Arrays & Pointers",
                paragraphs: &[
                    "Binary search, sliding windows, two pointers, dynamic programming, and cipher rounds all visualize indexed cells with moving pointers and highlighted ranges. `CellStripScene::validate()` verifies pointer bounds, active window ordering (`lo <= hi < len`), and sequential cell indices.",
                    "Both `<GraphStage>` and `<CellStrip>` accept a reactive `Signal<...>` prop, so any topic updates them seamlessly at 60fps using Ayu Light & Ayu Dark CSS classes.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Build Primitives Once",
                    body: "Extracting shared SVG primitives prevents duplicating geometry math across dozens of topics and guarantees uniform accessibility and theme contrast.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/engine/strip.rs",
                    lang: CodeLang::Rust,
                    code: "impl CellStripScene {\n    #[must_use]\n    pub fn validate(&self) -> bool {\n        let len = self.cells.len();\n        if let Some((lo, hi)) = self.active_window\n            && (len == 0 || lo > hi || hi >= len)\n        {\n            return false;\n        }\n        if self.pointers.iter().any(|p| p.index >= len) {\n            return false;\n        }\n        // Verify every cell reports its exact slot index\n        self.cells.iter().enumerate().all(|(i, c)| c.index == i)\n    }\n}",
                    focus_lines: &[5, 10, 14],
                    annotations: &[
                        LineNote {
                            lines: "L5–L6",
                            note: "Rust 2024 supports `let` chains (`if let Some(...) = x && cond`), combining pattern matching and boolean checks cleanly.",
                        },
                        LineNote {
                            lines: "L10",
                            note: "`.any(...)` returns `true` as soon as one pointer points out of bounds.",
                        },
                        LineNote {
                            lines: "L14",
                            note: "`.enumerate()` pairs each cell with its zero-based position `(i, c)`.",
                        },
                    ],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "lexer",
        number: "06",
        short_title: "Lexer & Lifetimes",
        title: "Zero-Copy Borrowing & the Syntax Highlighter",
        subtitle: "How the colorized code blocks you are reading right now are tokenized in pure Rust with zero heap copies per token.",
        files: &["crates/viz-core/src/docs/highlight.rs"],
        cs_tags: &["Lexical Analysis", "Lifetimes", "UTF-8"],
        rust_concepts: &[
            RustConcept {
                term: "HighlightToken<'a>",
                meaning: "The lifetime `'a` promises this token cannot outlive the input `&'a str` it borrows from.",
            },
            RustConcept {
                term: "UTF-8 safety",
                meaning: "Rust strings are UTF-8 byte arrays; slicing inside a multi-byte char (like `←`) panics unless stepped by `char::len_utf8`.",
            },
            RustConcept {
                term: "lossless invariant",
                meaning: "Joining every emitted token's text must always equal the exact original source string.",
            },
        ],
        sections: &[DocSection {
            id: "lifetimes-tokens",
            heading: "1. Zero-Copy Tokens with Explicit Lifetimes",
            paragraphs: &[
                "Instead of bundling a large JavaScript highlighting library, Viz Learner ships a ~350-line pure-Rust lexer supporting Rust, TOML, Bash, JavaScript, YAML, and CSS. Every `HighlightToken<'a>` holds only a `TokenKind` tag and a borrowed slice `&'a str` pointing straight into the source code.",
                "Why write `<'a>`? Rust's borrow checker must prove a token never becomes a dangling pointer after its source string is freed. Here, `highlight_lines<'a>(lang, source: &'a str) -> Vec<Vec<HighlightToken<'a>>>` tells the compiler the returned tokens borrow directly from `source`.",
            ],
            callout: Some(DocCallout {
                kind: CalloutKind::CsConcept,
                title: "CS Concept: Single-Pass Lexical Scanning",
                body: "A lexer walks characters left-to-right maintaining a byte cursor `i`, matching the longest valid token at each position (comments, attributes, strings, lifetimes, numbers, keywords, types, functions). Time complexity is strictly O(n) in input length.",
            }),
            snippets: &[CodeSnippet {
                label: "crates/viz-core/src/docs/highlight.rs",
                lang: CodeLang::Rust,
                code: "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct HighlightToken<'a> {\n    pub kind: TokenKind,\n    pub text: &'a str,          // Borrowed slice, zero String allocation\n}\n\nfn next_char_len(s: &str, idx: usize) -> usize {\n    s.get(idx..)                // Safe slice starting at byte offset `idx`\n        .and_then(|rest| rest.chars().next())\n        .map_or(1, char::len_utf8)\n}\n\n// Lossless invariant enforced across arbitrary UTF-8 inputs\nproptest! {\n    #[test]\n    fn proptest_highlight_is_lossless(source in \".{0,160}\") {\n        let lines = highlight_lines(CodeLang::Rust, &source);\n        prop_assert_eq!(reconstruct(&lines), source.as_str());\n    }\n}",
                focus_lines: &[2, 4, 8, 16, 18],
                annotations: &[
                    LineNote {
                        lines: "L2–L4",
                        note: "`'a` ties the lifetime of `text` to the caller's input string.",
                    },
                    LineNote {
                        lines: "L8–L10",
                        note: "Characters like `←` or `×` occupy multiple UTF-8 bytes; stepping by `char::len_utf8` guarantees valid slice boundaries.",
                    },
                    LineNote {
                        lines: "L16–L18",
                        note: "Even if the lexer misclassified a token color, this `proptest!` proves it can NEVER drop, duplicate, or corrupt a character.",
                    },
                ],
            }],
        }],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "sorting-algorithms",
        number: "07",
        short_title: "Sorting Core",
        title: "Sorting Algorithms, Borrowing & `proptest`",
        subtitle: "Walking through all five sorting simulations, deterministic PRNG presets, safe indexing, and mathematical invariant testing.",
        files: &["crates/viz-core/src/topics/sorting.rs"],
        cs_tags: &[
            "Algorithms",
            "Big-O",
            "Divide & Conquer",
            "Property Testing",
        ],
        rust_concepts: &[
            RustConcept {
                term: "&mut SortState",
                meaning: "An exclusive mutable borrow: only one function can mutate `state` at a time, preventing aliasing bugs.",
            },
            RustConcept {
                term: "wrapping_add / XOR",
                meaning: "Explicit bitwise/wrapping arithmetic used in our deterministic `XorShift64` PRNG.",
            },
            RustConcept {
                term: "proptest!",
                meaning: "Macro that generates dozens of random inputs and shrinks any failing case to the smallest counterexample.",
            },
        ],
        sections: &[
            DocSection {
                id: "sorting-state-prng",
                heading: "1. `SortState`, `SwapMotion` & Deterministic PRNG",
                paragraphs: &[
                    "Every sorting algorithm mutates a working `SortState` and calls `timeline.push(state.clone(), ...)` after each meaningful comparison, swap, pivot, or write. Notice `state.items` stores `BarItem { id, value }` rather than bare `u16` values so each element retains identity even when duplicates exist.",
                    "To generate repeatable presets (`Random`, `Nearly Sorted`, `Reversed`, `Few Unique`) without pulling a large `rand` crate into WASM, `sorting.rs` implements a 12-line `XorShift64` PRNG. Because the seed is deterministic, unit tests and URL bookmarks reproduce the exact same array every time.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/sorting.rs",
                    lang: CodeLang::Rust,
                    code: "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct BarItem {\n    pub id: usize,\n    pub value: u16,\n}\n\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct SwapMotion {\n    pub from: usize,\n    pub to: usize,\n}\n\nstruct XorShift64 { state: u64 }\n\nimpl XorShift64 {\n    fn next_u64(&mut self) -> u64 {\n        let mut x = self.state;\n        x ^= x << 13;                   // Bitwise XOR + shift mixing\n        x ^= x >> 7;\n        x ^= x << 17;\n        self.state = x;\n        x\n    }\n}",
                    focus_lines: &[8, 16, 18],
                    annotations: &[
                        LineNote {
                            lines: "L8–L11",
                            note: "`SwapMotion` records which two indices just traded places so the SVG stage can smoothly glide them along opposite arcs.",
                        },
                        LineNote {
                            lines: "L16",
                            note: "`&mut self` grants temporary exclusive access to update `self.state`.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "five-algorithms",
                heading: "2. How the Five Algorithms Differ in Code",
                paragraphs: &[
                    "Bubble Sort compares adjacent slots `(i, i + 1)` and breaks early if an entire pass makes zero swaps. Insertion Sort grows a sorted left prefix `a[0..=i]` by sliding each new key leftward while `left > curr`. Selection Sort scans the unsorted suffix for `min_idx` and swaps at most once per pass.",
                    "Merge Sort and Quick Sort use recursion. Merge Sort splits `[lo, hi)` at `mid`, copies both sorted halves into temporary `Vec<BarItem>` buffers, and writes the smaller head back into `state.items[k]` via safe `get_mut(k)`. Quick Sort picks `pivot = a[hi]` (Lomuto partitioning), sweeps smaller values left of `store`, drops the pivot into `store`, and recurses on both sides.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Stability & Complexity Trade-Offs",
                    body: "Bubble, Insertion, and Merge Sort are stable (equal keys preserve relative order via `<=` tie-breaking). Merge Sort guarantees O(n log n) worst-case time at the cost of O(n) space; Quick Sort sorts in place with O(log n) stack space on average.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/sorting.rs (Bubble + Merge excerpts)",
                    lang: CodeLang::Rust,
                    code: "// Safe helper avoids direct indexing panics under strict Clippy lints\nfn value_at(&self, index: usize) -> u16 {\n    self.items.get(index).map_or(0, |bar| bar.value)\n}\n\n// In Merge Sort: `<=` preserves relative order for equal keys (stability)\nlet chosen = if left_item.value <= right_item.value {\n    l += 1;\n    left_item\n} else {\n    r += 1;\n    right_item\n};\nif let Some(slot) = state.items.get_mut(k) {\n    *slot = chosen;                     // Dereference &mut BarItem to overwrite\n}",
                    focus_lines: &[3, 7, 14, 15],
                    annotations: &[
                        LineNote {
                            lines: "L3",
                            note: "`.get(index)` returns `Option<&BarItem>`; `.map_or(0, ...)` extracts the value or falls back to `0`.",
                        },
                        LineNote {
                            lines: "L7",
                            note: "Using `<=` instead of `<` ensures ties always take from `left_half` first, keeping Merge Sort stable.",
                        },
                        LineNote {
                            lines: "L14–L15",
                            note: "`get_mut(k)` safely borrows a mutable slot; `*slot = chosen` writes the new `BarItem` into that slot.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "proptest-invariants",
                heading: "3. Universal Invariants & Frame Budgets with `proptest`",
                paragraphs: &[
                    "Instead of testing only one or two hardcoded arrays, `assert_timeline_invariants` checks EVERY SINGLE intermediate frame of EVERY algorithm: non-empty timeline, `<= 2,500` frames (protecting mobile CPUs from runaway loops), constant array length, non-empty narration, valid `pseudocode_line` bounds, valid index highlights, monotonically non-decreasing counters, permutation preservation, and sorted final output.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Invariants Over Examples",
                    body: "Running 64 generated inputs (sizes `0..24`, values `1..100`) across all 5 algorithms checks 320 complete timelines in under 0.08 seconds on every commit.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/sorting.rs (tests)",
                    lang: CodeLang::Rust,
                    code: "proptest! {\n    #![proptest_config(ProptestConfig::with_cases(64))]\n    #[test]\n    fn proptest_all_algorithms_preserve_invariants(\n        values in prop::collection::vec(1u16..100u16, 0..24)\n    ) {\n        for &algo in SortAlgorithm::ALL {\n            assert_timeline_invariants(algo, &values);\n        }\n    }\n}",
                    focus_lines: &[2, 5, 7],
                    annotations: &[
                        LineNote {
                            lines: "L2",
                            note: "Configures 64 randomized cases per test run; `proptest` automatically shrinks failures to the minimal input.",
                        },
                        LineNote {
                            lines: "L5",
                            note: "Generates vectors of length 0..23 containing values 1..99, including empty arrays and duplicates.",
                        },
                        LineNote {
                            lines: "L7",
                            note: "`for &algo in SortAlgorithm::ALL` pattern-matches the reference away to copy each enum variant directly.",
                        },
                    ],
                }],
            },
        ],
    },
];
