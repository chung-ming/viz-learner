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
    DocChapter {
        part: StudyPart::Core,
        slug: "two-pointers-window",
        number: "08",
        short_title: "Windows & Pointers",
        title: "Two Pointers & Sliding Window: Linear Scans with Moving Windows",
        subtitle: "How fixed windows slide, variable windows expand and shrink, and opposite-end pointers discard only candidates that can never improve the answer.",
        files: &[
            "crates/viz-core/src/topics/two_pointers.rs",
            "crates/viz-app/src/topics/two_pointers.rs",
            "crates/viz-core/src/engine/strip.rs",
        ],
        cs_tags: &[
            "Sliding Window",
            "Two Pointers",
            "Frequency Map",
            "Linear Scan",
        ],
        rust_concepts: &[
            RustConcept {
                term: "BTreeMap<char, usize>",
                meaning: "An ordered frequency table; inserting with `entry` returns a mutable count without a second lookup.",
            },
            RustConcept {
                term: "CellStripScene",
                meaning: "A validated strip snapshot with cells, pointer labels, and an active `[L, R]` window.",
            },
            RustConcept {
                term: "monotonic pointers",
                meaning: "Each pointer only moves forward or inward, so a profile cannot revisit an index and the total work stays linear.",
            },
        ],
        sections: &[
            DocSection {
                id: "variable-window-frequency",
                heading: "1. Variable Windows: Expand, Repair, Record",
                paragraphs: &[
                    "In Longest Substring Without Repeating Characters, R grows the window by one character. If that character now appears twice, the window is invalid, so L drops characters from the left until the duplicate is gone. Only then is the current window a candidate for the best length.",
                    "Minimum Window Substring uses the same shape with a coverage counter: expand until every required character is present, record the window, then shrink from the left while coverage survives. The frequency map is the window's memory, and every source index enters and leaves at most once.",
                    "Fixed-size windows are simpler still: seed the first sum, then each slide adds the entering right element and subtracts the element leaving at the left.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: The Window Invariant",
                    body: "State the invariant after repair—unique characters for Longest Substring, full coverage for Minimum Window. Recording answers only while the invariant holds is what makes the one-pass proof work.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/two_pointers.rs (variable-window excerpt)",
                    lang: CodeLang::Rust,
                    code: "// Expand R; counts are the window's memory\nfor right in 0..n {\n    *counts.entry(s[right]).or_insert(0) += 1;\n    while counts[&s[right]] > 1 {\n        counts[s[left]] -= 1; left += 1;\n    }\n    best = best.max(right - left + 1);\n}",
                    focus_lines: &[3, 4, 7],
                    annotations: &[
                        LineNote {
                            lines: "L3",
                            note: "`entry(...).or_insert(0)` finds or creates the count in one lookup.",
                        },
                        LineNote {
                            lines: "L4–L6",
                            note: "Shrink only until the duplicate disappears; L never moves backward.",
                        },
                        LineNote {
                            lines: "L7",
                            note: "Record after repair, when the window satisfies the uniqueness invariant.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "opposite-ends-fast-slow",
                heading: "2. Opposite Ends, Sorted Pairs, and Fast/Slow Pointers",
                paragraphs: &[
                    "Container With Most Water starts at both ends because width is largest there. The shorter wall is the bottleneck: keeping it and moving the taller wall inward can only shrink width without raising the limiting height, so the shorter pointer is safely discarded.",
                    "Trapping Rain Water keeps the discard idea but tracks the best wall seen from each side. 3Sum first sorts, fixes one index, and then uses the same convergence: a negative sum needs a larger left value, while a positive sum needs a smaller right value.",
                    "Fast and slow pointers move in the same direction at different speeds. When the fast pointer has covered the whole list, the slow pointer has covered exactly half of it.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Discard With a Proof",
                    body: "A pointer move is safe only when the discarded candidate is dominated: for Max Water it is shorter and stays shorter from the other side. If no dominance argument exists, use a window, stack, heap, or DP instead of guessing.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/two_pointers.rs (opposite-ends excerpt)",
                    lang: CodeLang::Rust,
                    code: "while left < right {\n    let area = min(h[left], h[right]) * (right - left);\n    best = best.max(area);\n    if h[left] < h[right] {\n        left += 1;\n    } else {\n        right -= 1;\n    }\n}",
                    focus_lines: &[2, 4, 5],
                    annotations: &[
                        LineNote {
                            lines: "L2",
                            note: "Area is limited by the shorter wall and the current width.",
                        },
                        LineNote {
                            lines: "L4–L6",
                            note: "Only the shorter wall's pointer moves; the other candidate is dominated.",
                        },
                    ],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "graphs-trees-traversal",
        number: "09",
        short_title: "Graphs & Trees",
        title: "Graphs & Trees: Frontiers That Decide the Visit Order",
        subtitle: "Queues, stacks, min-heaps, and disjoint-set parents turn the same connected-structure idea into BFS, DFS, topological order, shortest paths, and cycle detection.",
        files: &[
            "crates/viz-core/src/topics/graphs.rs",
            "crates/viz-app/src/topics/graphs.rs",
            "crates/viz-core/src/engine/graph.rs",
        ],
        cs_tags: &["BFS", "DFS", "Topological Sort", "Dijkstra", "Union-Find"],
        rust_concepts: &[
            RustConcept {
                term: "VecDeque",
                meaning: "A double-ended queue; `pop_front` gives FIFO order for level-by-level BFS.",
            },
            RustConcept {
                term: "BinaryHeap<Reverse<T>>",
                meaning: "Rust's heap is a max-heap, so wrapping distances in `Reverse` yields a min-heap for Dijkstra.",
            },
            RustConcept {
                term: "&'static str ids",
                meaning: "Nodes and edges borrow compile-time string ids, while labels and distances remain owned `String` values.",
            },
            RustConcept {
                term: "parent[] compression",
                meaning: "Union-Find rewrites parent links during `find`, flattening future searches toward the root.",
            },
        ],
        sections: &[
            DocSection {
                id: "frontier-discipline",
                heading: "1. The Frontier Is the Algorithm",
                paragraphs: &[
                    "Number of Islands uses a stack to flood one connected land mass before scanning elsewhere. Course Schedule and Word Ladder use queues: Kahn's algorithm releases in-degree-zero courses level by level, while BFS reaches the target word through the fewest one-letter edges first.",
                    "Network Delay Time needs weighted order, so its frontier is a min-heap keyed by tentative distance. Dijkstra settles the closest unsettled node because any later alternative would have to leave that settled frontier with a length of at least the same size.",
                    "The page draws that frontier explicitly. When the heap head changes after a relaxation, you are watching the proof obligation move from one node to the next.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Level = Distance in Unweighted BFS",
                    body: "A FIFO queue processes every depth-d node before depth d+1. Therefore the parent chain recorded when the target is first dequeued has the smallest possible number of edges.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/graphs.rs (frontier excerpt)",
                    lang: CodeLang::Rust,
                    code: "match frontier_kind {\n    Queue => queue.push_back(next),\n    Stack => stack.push(next),\n    MinHeap => heap.push(Reverse((dist, next))),\n    UnionFind => union_roots(a, b),\n}",
                    focus_lines: &[2, 3, 4],
                    annotations: &[
                        LineNote {
                            lines: "L2–L3",
                            note: "Insertion end differs, but both containers store discovered, unprocessed vertices.",
                        },
                        LineNote {
                            lines: "L4",
                            note: "`Reverse` turns Rust's max-heap into the min-heap Dijkstra needs.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "grid-tree-dsu-variants",
                heading: "2. Multi-Source BFS, Backtracking, and Disjoint Sets",
                paragraphs: &[
                    "Rotting Oranges seeds every rotten cell in the queue before minute zero. That multi-source choice makes each queue level exactly one minute; seeded one at a time, BFS levels would no longer correspond to elapsed time.",
                    "Lowest Common Ancestor is post-order DFS with memory on the recursion stack. A target returns upward, and the first node receiving targets from two different child subtrees is the split point. Branches containing no target simply backtrack.",
                    "Union-Find answers a different question: not the order of visitation, but whether two vertices already share a root. Union by rank keeps trees shallow, path compression flattens `find`, and an edge whose endpoints have the same root proves a cycle.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Choose the State, Not Just the Traversal",
                    body: "Grids need visited cells, topological sort needs in-degrees, Dijkstra needs distances and a settled set, LCA needs stack returns, and Union-Find needs parents and ranks. The traversal skeleton is shared; the correctness proof lives in that auxiliary state.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/graphs.rs (Kahn excerpt)",
                    lang: CodeLang::Rust,
                    code: "while let Some(u) = queue.pop_front() {\n    order.push(u);\n    for v in adj[u] {\n        indeg[v] -= 1;\n        if indeg[v] == 0 { queue.push_back(v); }\n    }\n}",
                    focus_lines: &[1, 4, 5],
                    annotations: &[
                        LineNote {
                            lines: "L1–L2",
                            note: "Emit a course only after every prerequisite edge into it has been removed.",
                        },
                        LineNote {
                            lines: "L4–L5",
                            note: "A node enters the queue exactly when its last incoming prerequisite disappears.",
                        },
                    ],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "dynamic-programming-tables",
        number: "10",
        short_title: "DP Tables",
        title: "Dynamic Programming: Overlapping Subproblems in Dependency Order",
        subtitle: "One-dimensional recurrences, memoized recursion, and two-dimensional prefix tables that name what dp[i] or dp[i][j] means before filling it.",
        files: &[
            "crates/viz-core/src/topics/dynamic_programming.rs",
            "crates/viz-app/src/topics/dynamic_programming.rs",
        ],
        cs_tags: &[
            "Dynamic Programming",
            "Memoization",
            "Tabulation",
            "Backtracking",
        ],
        rust_concepts: &[
            RustConcept {
                term: "Vec<Vec<Option<String>>>",
                meaning: "The visualization table stores `None` for an unfilled cell and `Some(text)` after that state has been computed.",
            },
            RustConcept {
                term: "Option<i32> memo",
                meaning: "Outer `None` means unasked; `Some(-1)` records a computed unreachable amount in Coin Change.",
            },
            RustConcept {
                term: "tuple coordinates",
                meaning: "Active, dependency, and path cells are `(row, column)` pairs, so one snapshot can highlight a whole recurrence.",
            },
            RustConcept {
                term: "saturating_add",
                meaning: "Candidate arithmetic clamps instead of overflowing while comparative examples probe unreachable states.",
            },
        ],
        sections: &[
            DocSection {
                id: "one-dimensional-recurrences",
                heading: "1. Name the 1D State, Then Fill or Memoize",
                paragraphs: &[
                    "Bottom-up Coin Change defines dp[a] as the fewest coins for amount a. Amounts increase, every candidate reads dp[a - coin], and those smaller cells are already final. Top-down Coin Change asks the same recurrence backwards from the target; recursion discovers only needed amounts and the memo table makes each one solved once.",
                    "Longest Increasing Subsequence defines dp[i] as the best run ending exactly at i. Comparing every j < i exposes the predecessor, and following predecessor links reconstructs one optimal sequence rather than merely its length.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: Two DP Ingredients",
                    body: "Optimal substructure means an optimal answer is built from optimal smaller answers. Overlapping subproblems means those smaller answers recur, so storing them changes exponential branching into one computation per state.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/dynamic_programming.rs (bottom-up excerpt)",
                    lang: CodeLang::Rust,
                    code: "dp[0] = 0;\nfor amount in 1..=target {\n    for coin in coins {\n        best = min(best, dp[amount - coin] + 1);\n    }\n    dp[amount] = best;\n}",
                    focus_lines: &[1, 4, 6],
                    annotations: &[
                        LineNote {
                            lines: "L1",
                            note: "Base states must be true under the state's definition, not placeholders.",
                        },
                        LineNote {
                            lines: "L4",
                            note: "Each candidate chooses a last coin and reuses its optimal remainder.",
                        },
                        LineNote {
                            lines: "L6",
                            note: "Publish the state only after every predecessor candidate has been considered.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "two-dimensional-dependencies",
                heading: "2. 2D Tables: Dependencies and Backtracking",
                paragraphs: &[
                    "LCS and Edit Distance index prefixes: dp[i][j] concerns the first i characters of one string and first j of another. Equal LCS characters extend the diagonal; unequal characters choose the better drop. Edit Distance instead chooses the cheapest diagonal operation, deletion from above, or insertion from the left.",
                    "Partition and 0/1 Knapsack index items by rows and capacity by columns. Their crucial dependency is the previous row: skip looks at dp[r - 1][c], while take looks at dp[r - 1][c - weight]. Reading the same row for take would accidentally reuse the current item.",
                    "Backtracking is the second pass. LCS follows equal-character diagonals, Edit Distance follows whichever neighbor attained the stored minimum, and Knapsack walks upward whenever the cell above already contains the optimum.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Draw Dependencies Before Values",
                    body: "If a highlighted recurrence reads a cell that is still empty, the fill order is wrong. The table view makes that invariant visible: dependencies must already be filled, and the current cell is published only afterward.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/dynamic_programming.rs (knapsack excerpt)",
                    lang: CodeLang::Rust,
                    code: "// dp[r][c]: best value using first r items within capacity c\nlet skip = dp[r - 1][c];\nlet take = value[r] + dp[r - 1][c - weight[r]];\ndp[r][c] = max(skip, take);",
                    focus_lines: &[2, 3, 4],
                    annotations: &[
                        LineNote {
                            lines: "L2",
                            note: "Skip stays in the previous item row at the same capacity.",
                        },
                        LineNote {
                            lines: "L3",
                            note: "Take also reads the previous row, guaranteeing each item is used at most once.",
                        },
                    ],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "binary-search-answer",
        number: "11",
        short_title: "Binary Search",
        title: "Binary Search & Answer Space",
        subtitle: "Classic lookup, lower bound, rotated arrays, and binary search over a monotonic feasibility predicate.",
        files: &[
            "crates/viz-core/src/topics/binary_search.rs",
            "crates/viz-app/src/topics/binary_search.rs",
        ],
        cs_tags: &["Binary Search", "Lower Bound", "Rotated Array", "Predicate"],
        rust_concepts: &[
            RustConcept {
                term: "lo + (hi - lo) / 2",
                meaning: "Overflow-safe midpoint calculation that stays inside the active window.",
            },
            RustConcept {
                term: "partition_point",
                meaning: "Standard library reference used inside proptest to verify Lower Bound.",
            },
        ],
        sections: &[
            DocSection {
                id: "window-invariants",
                heading: "1. Window Invariants: Closed vs. Half-Open",
                paragraphs: &[
                    "Exact-match Binary Search uses a closed interval [lo, hi] and terminates when lo > hi. Lower Bound uses a half-open interval [lo, hi) so the loop converges on the first index where a[i] >= target without special-casing duplicates.",
                    "In a rotated sorted array, comparing a[lo] with a[mid] identifies which half is guaranteed to be ordered. Once the sorted half is known, a single range check decides which side to discard.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "Discard Half Every Step",
                    body: "Each comparison cuts the remaining candidate range in half, bounding the total probes to O(log n).",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/binary_search.rs (lower bound excerpt)",
                    lang: CodeLang::Rust,
                    code: "let mut lo = 0usize;\nlet mut hi = values.len();\nwhile lo < hi {\n    let mid = lo + (hi - lo) / 2;\n    if values[mid] < target { lo = mid + 1; } else { hi = mid; }\n}",
                    focus_lines: &[4, 5],
                    annotations: &[
                        LineNote {
                            lines: "L4",
                            note: "Computes the midpoint without integer overflow.",
                        },
                        LineNote {
                            lines: "L5",
                            note: "Keeps mid as a candidate whenever values[mid] >= target.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "answer-space",
                heading: "2. Binary Search on the Answer",
                paragraphs: &[
                    "When a problem asks for the smallest feasible rate or threshold, the search space can be the answer itself rather than array indices. For eating speed k, feasibility is monotonic: if speed k finishes in time, every faster speed also finishes in time.",
                ],
                callout: None,
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/binary_search.rs (predicate excerpt)",
                    lang: CodeLang::Rust,
                    code: "fn hours_needed(piles: &[i32], speed: i32) -> i64 {\n    let s = i64::from(speed.max(1));\n    piles.iter().map(|&p| (i64::from(p.max(0)) + s - 1) / s).sum()\n}",
                    focus_lines: &[3],
                    annotations: &[LineNote {
                        lines: "L3",
                        note: "Integer ceiling division avoids floating-point rounding bugs.",
                    }],
                }],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "heaps-priority-queues",
        number: "12",
        short_title: "Heaps & PQ",
        title: "Heaps & Priority Queues",
        subtitle: "Complete binary tree duality with flat arrays, sift up/down, Top-K filtering, and merging k sorted lists.",
        files: &[
            "crates/viz-core/src/topics/heaps.rs",
            "crates/viz-app/src/topics/heaps.rs",
        ],
        cs_tags: &["Min-Heap", "Priority Queue", "Top-K", "Merge k Lists"],
        rust_concepts: &[
            RustConcept {
                term: "(idx - 1) / 2",
                meaning: "Implicit parent index in a 0-indexed binary heap array.",
            },
            RustConcept {
                term: "sift_up / sift_down",
                meaning: "Restore heap order in O(log n) swaps after push or pop.",
            },
        ],
        sections: &[
            DocSection {
                id: "tree-array-duality",
                heading: "1. Tree Shape Meets Flat Array",
                paragraphs: &[
                    "A binary heap stores a complete tree densely inside a Vec. Because there are no gaps between levels, children of index i always sit at 2i + 1 and 2i + 2, and its parent sits at (i - 1) / 2—requiring zero pointers.",
                    "The heap visualizer renders both views simultaneously: GraphStage draws the tree hierarchy while CellStrip displays the exact backing array so you can trace every sift swap across both representations.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "Heap-Order Invariant",
                    body: "In a min-heap, every parent value is less than or equal to both of its children. The global minimum is always at index 0.",
                }),
                snippets: &[CodeSnippet {
                    label: "crates/viz-core/src/topics/heaps.rs (sift_up excerpt)",
                    lang: CodeLang::Rust,
                    code: "while idx > 0 {\n    let parent = (idx - 1) / 2;\n    if heap.get(idx) < heap.get(parent) {\n        heap.swap(idx, parent);\n        idx = parent;\n    } else {\n        break;\n    }\n}",
                    focus_lines: &[2, 4],
                    annotations: &[
                        LineNote {
                            lines: "L2",
                            note: "Maps any child slot back to its parent without extra pointers.",
                        },
                        LineNote {
                            lines: "L4",
                            note: "Swaps upward until the parent is smaller or index 0 is reached.",
                        },
                    ],
                }],
            },
            DocSection {
                id: "topk-and-merge-k",
                heading: "2. Top-K and Merge k Sorted Lists",
                paragraphs: &[
                    "To retain the k largest values in a stream, maintain a min-heap capped at size k. Every time size reaches k + 1, evicting the minimum discards the weakest candidate in O(log k) time.",
                    "Merging k sorted lists keeps only one active head from each list in the heap. Popping the global minimum immediately yields the next output element and pushes that list's successor.",
                ],
                callout: None,
                snippets: &[],
            },
        ],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "monotonic-stack-patterns",
        number: "13",
        short_title: "Monotonic Stack",
        title: "Monotonic Stack Patterns",
        subtitle: "Resolving next-greater elements and widest histogram rectangles in amortized O(n) time.",
        files: &[
            "crates/viz-core/src/topics/monotonic_stack.rs",
            "crates/viz-app/src/topics/monotonic_stack.rs",
        ],
        cs_tags: &[
            "Monotonic Stack",
            "Amortized O(n)",
            "Histogram",
            "Next Greater",
        ],
        rust_concepts: &[
            RustConcept {
                term: "Vec<(usize, i32)>",
                meaning: "Stores index-value pairs so distance and width calculations stay direct.",
            },
            RustConcept {
                term: "while let Some(&top)",
                meaning: "Safely inspects the stack top without panicking on an empty stack.",
            },
        ],
        sections: &[DocSection {
            id: "amortized-linear",
            heading: "1. Why Nested Loops Stay O(n)",
            paragraphs: &[
                "A monotonic stack keeps elements strictly ordered from bottom to top. Although there is a while loop inside the outer for loop, each index is pushed once and popped at most once—bounding total stack work to 2n operations.",
                "In Daily Temperatures, a warmer day resolves every cooler unresolved day waiting at the top of the decreasing stack. In Largest Rectangle in Histogram, a shorter bar pops taller bars whose maximum horizontal span just ended.",
            ],
            callout: Some(DocCallout {
                kind: CalloutKind::DesignChoice,
                title: "Sentinel Flush at i == n",
                body: "Running the histogram loop to i == n with sentinel height 0 forces every remaining bar off the stack so no candidate rectangle is missed.",
            }),
            snippets: &[CodeSnippet {
                label: "crates/viz-core/src/topics/monotonic_stack.rs (histogram excerpt)",
                lang: CodeLang::Rust,
                code: "let width = match stack.last() {\n    Some(&(left_idx, _)) => i.saturating_sub(left_idx + 1),\n    None => i,\n};\nlet area = i64::from(popped_h.max(0)) * (width as i64);\nbest = best.max(area);",
                focus_lines: &[1, 2, 5],
                annotations: &[
                    LineNote {
                        lines: "L2",
                        note: "Span stretches strictly between the new stack top and current index i.",
                    },
                    LineNote {
                        lines: "L5",
                        note: "Widens to i64 before multiplication to avoid overflow.",
                    },
                ],
            }],
        }],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "backtracking-trees",
        number: "14",
        short_title: "Backtracking",
        title: "Backtracking & Decision Trees",
        subtitle: "Explore constrained search spaces with choose, recurse, undo, and early pruning.",
        files: &[
            "crates/viz-core/src/topics/backtracking.rs",
            "crates/viz-app/src/topics/backtracking.rs",
        ],
        cs_tags: &["Backtracking", "DFS", "Pruning", "Decision Tree"],
        rust_concepts: &[
            RustConcept {
                term: "path.push / path.pop",
                meaning: "Reuses a single mutable path vector across recursive calls, cloning only when saving a solution.",
            },
            RustConcept {
                term: "rem < 0",
                meaning: "Prunes impossible Combination Sum branches before expanding deeper subtrees.",
            },
        ],
        sections: &[DocSection {
            id: "choose-explore-undo",
            heading: "1. Choose, Explore, Undo",
            paragraphs: &[
                "Every backtracking solver follows the same three-step rhythm: append a candidate to the current path, recurse to explore extensions, and pop the candidate afterward so sibling branches start from the exact prior state.",
                "Subsets records every visited prefix (2^n total), Permutations records only full-length paths using a used boolean array (n! total), and Combination Sum reuses indices while pruning whenever the remaining target drops below zero.",
            ],
            callout: Some(DocCallout {
                kind: CalloutKind::CsConcept,
                title: "Single Mutable Buffer",
                body: "Mutating one shared path vector and cloning only at solution leaves keeps auxiliary recursion memory at O(n).",
            }),
            snippets: &[CodeSnippet {
                label: "crates/viz-core/src/topics/backtracking.rs (subsets excerpt)",
                lang: CodeLang::Rust,
                code: "for i in start..nums.len() {\n    path.push(nums[i]);\n    dfs(nums, i + 1, path, solutions, ops, timeline);\n    path.pop();\n}",
                focus_lines: &[2, 4],
                annotations: &[
                    LineNote {
                        lines: "L2",
                        note: "Choose: extend the active branch.",
                    },
                    LineNote {
                        lines: "L4",
                        note: "Undo: restore state before testing the next sibling.",
                    },
                ],
            }],
        }],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "intervals-greedy",
        number: "15",
        short_title: "Intervals",
        title: "Intervals & Greedy Sweep-Line",
        subtitle: "Sort-and-merge overlaps, peak concurrency event sweeps, and greedy farthest reachability.",
        files: &[
            "crates/viz-core/src/topics/intervals.rs",
            "crates/viz-app/src/topics/intervals.rs",
        ],
        cs_tags: &["Intervals", "Sweep-Line", "Greedy", "Sorting"],
        rust_concepts: &[
            RustConcept {
                term: "sort_unstable()",
                meaning: "Orders interval tuples or sweep events in O(n log n) before the linear scan.",
            },
            RustConcept {
                term: "windows(2)",
                meaning: "Used in proptest to assert every pair of merged intervals is strictly disjoint.",
            },
        ],
        sections: &[DocSection {
            id: "sort-then-scan",
            heading: "1. Sort Once, Scan Linearly",
            paragraphs: &[
                "Sorting intervals by start time guarantees any interval overlapping the current merged range must appear immediately next. Merging is then a single comparison against the previous end time.",
                "Meeting Rooms II transforms each interval into two events: (start, +1) and (end, -1). Because -1 sorts before +1 at identical timestamps, back-to-back meetings reuse the same room without overcounting.",
            ],
            callout: Some(DocCallout {
                kind: CalloutKind::CsConcept,
                title: "Greedy Reachability",
                body: "In Jump Game, tracking farthest = max(farthest, i + nums[i]) proves reachability in O(n) time and O(1) space without building a DP table.",
            }),
            snippets: &[CodeSnippet {
                label: "crates/viz-core/src/topics/intervals.rs (merge excerpt)",
                lang: CodeLang::Rust,
                code: "if let Some(last) = merged.last_mut() && lo <= last.1 {\n    last.1 = last.1.max(hi);\n} else {\n    merged.push((lo, hi));\n}",
                focus_lines: &[1, 2],
                annotations: &[
                    LineNote {
                        lines: "L1",
                        note: "Overlap holds when the next start is at or before the current end.",
                    },
                    LineNote {
                        lines: "L2",
                        note: "Extends the right endpoint to cover both intervals.",
                    },
                ],
            }],
        }],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "linked-lists-lru",
        number: "16",
        short_title: "Linked Lists",
        title: "Linked Lists & LRU Cache",
        subtitle: "In-place reversal, Floyd's tortoise-and-hare cycle detection, and O(1) LRU eviction order.",
        files: &[
            "crates/viz-core/src/topics/linked_lists.rs",
            "crates/viz-app/src/topics/linked_lists.rs",
        ],
        cs_tags: &["Linked List", "Two Pointers", "LRU Cache", "O(1) Eviction"],
        rust_concepts: &[
            RustConcept {
                term: "prev / curr / next",
                meaning: "Three-pointer discipline that rewires links without losing the rest of the chain.",
            },
            RustConcept {
                term: "MRU / LRU",
                meaning: "Ordering invariant keeping recently accessed keys at the head and eviction candidates at the tail.",
            },
        ],
        sections: &[DocSection {
            id: "pointers-and-eviction",
            heading: "1. Pointer Discipline and Cache Ordering",
            paragraphs: &[
                "Reversing a linked list in place tracks prev and curr while advancing through the chain so every edge flips cleanly in O(n) time and O(1) extra space.",
                "Floyd's cycle detector advances slow by 1 step and fast by 2 steps; when a cycle exists they are guaranteed to meet inside the loop. An LRU Cache pairs fast key lookup with recency ordering so hits move to the MRU head and full inserts evict the LRU tail.",
            ],
            callout: None,
            snippets: &[CodeSnippet {
                label: "crates/viz-core/src/topics/linked_lists.rs (cycle excerpt)",
                lang: CodeLang::Rust,
                code: "let next_idx = |i: usize| if i + 1 < n { i + 1 } else { entry };\nslow = next_idx(slow);\nfast = next_idx(next_idx(fast));",
                focus_lines: &[2, 3],
                annotations: &[
                    LineNote {
                        lines: "L2",
                        note: "Tortoise advances one link per step.",
                    },
                    LineNote {
                        lines: "L3",
                        note: "Hare advances two links per step, closing the gap inside any cycle.",
                    },
                ],
            }],
        }],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "trie-prefix-tree",
        number: "17",
        short_title: "Trie",
        title: "Trie (Prefix Tree)",
        subtitle: "Character-by-character branching for O(L) insertion, exact word lookup, and prefix matching.",
        files: &[
            "crates/viz-core/src/topics/trie.rs",
            "crates/viz-app/src/topics/trie.rs",
        ],
        cs_tags: &["Trie", "Prefix Tree", "String Lookup", "O(L)"],
        rust_concepts: &[
            RustConcept {
                term: "is_end",
                meaning: "Distinguishes a complete stored word from a shorter prefix that only passes through a node.",
            },
            RustConcept {
                term: "starts_with",
                meaning: "Checks whether any dictionary word shares the walked prefix in linear time relative to query length.",
            },
        ],
        sections: &[DocSection {
            id: "trie-operations",
            heading: "1. Word Search vs. Prefix Search",
            paragraphs: &[
                "A Trie shares common prefixes along edges from the root so lookup time depends only on query length L rather than dictionary size.",
                "Search and StartsWith walk the exact same character path. Search succeeds only when the final node is marked is_end = true, while StartsWith succeeds as soon as the entire prefix path exists.",
            ],
            callout: None,
            snippets: &[CodeSnippet {
                label: "crates/viz-core/src/topics/trie.rs (query excerpt)",
                lang: CodeLang::Rust,
                code: "let final_ok = match algo {\n    TrieAlgorithm::Insert => true,\n    TrieAlgorithm::Search => matched && dict.contains(&target.as_str()),\n    TrieAlgorithm::StartsWith => matched,\n};",
                focus_lines: &[3, 4],
                annotations: &[
                    LineNote {
                        lines: "L3",
                        note: "Exact word search requires an end-of-word match.",
                    },
                    LineNote {
                        lines: "L4",
                        note: "Prefix search accepts any reachable path.",
                    },
                ],
            }],
        }],
    },
    DocChapter {
        part: StudyPart::Core,
        slug: "prefix-sums-subarrays",
        number: "18",
        short_title: "Prefix Sums",
        title: "Prefix Sums & HashMap Subarrays",
        subtitle: "Turn O(n^2) subarray sums into O(n) scans using running prefix frequencies and suffix passes.",
        files: &[
            "crates/viz-core/src/topics/prefix_sums.rs",
            "crates/viz-app/src/topics/prefix_sums.rs",
        ],
        cs_tags: &["Prefix Sum", "HashMap", "Subarrays", "O(n)"],
        rust_concepts: &[
            RustConcept {
                term: "seen.insert(0, 1)",
                meaning: "Seeds the empty prefix so subarrays starting at index 0 are counted cleanly.",
            },
            RustConcept {
                term: "(0..n).rev()",
                meaning: "Walks backward to multiply right-hand suffix products without using division.",
            },
        ],
        sections: &[DocSection {
            id: "prefix-frequency",
            heading: "1. Prefix Frequency Counting",
            paragraphs: &[
                "A contiguous subarray [l..=r] sums to k whenever prefix[r] - prefix[l - 1] == k. Storing how often each prefix sum has appeared lets every step count all matching subarrays ending at r in O(1) average time.",
                "Product of Array Except Self applies the same two-direction idea to multiplication: store left prefix products in one forward pass, then multiply right suffix products in one reverse pass.",
            ],
            callout: None,
            snippets: &[CodeSnippet {
                label: "crates/viz-core/src/topics/prefix_sums.rs (subarray sum excerpt)",
                lang: CodeLang::Rust,
                code: "sum += x;\nlet need = sum - k;\nlet hits = seen.get(&need).copied().unwrap_or(0);\ncount += hits;\n*seen.entry(sum).or_insert(0) += 1;",
                focus_lines: &[2, 3],
                annotations: &[
                    LineNote {
                        lines: "L2",
                        note: "Any prior prefix equal to sum - k starts a valid subarray.",
                    },
                    LineNote {
                        lines: "L3",
                        note: "Adds every matching prior occurrence before recording the current prefix.",
                    },
                ],
            }],
        }],
    },
];
