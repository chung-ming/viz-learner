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
                id: "beginner-timeline-and-generics",
                heading: "Start here: an animation can be a list of pictures",
                paragraphs: &[
                    "A timeline is an ordered list of snapshots. A snapshot is the complete relevant state at one moment: bar heights, highlighted indexes, a phase label such as Compare, and a sentence explaining that moment. Discrete means a sequence of separate steps; continuous motion means values that can take any number between steps. The timeline stores discrete steps, and the player interpolates—calculates intermediate values—between them.",
                    "A generic type such as `Timeline<S>` is a reusable recipe with a type slot. `S` is a type parameter, a placeholder replaced by a concrete state type such as `SortState` or `i32`. Monomorphization means the compiler generates a specialized copy for each concrete type actually used. There is no runtime dictionary lookup; the sorting timeline and a counter timeline can share source code while becoming different machine-code layouts.",
                    "Ownership matters here because each frame owns its snapshot. `state.clone()` makes an independent copy before storing it, so later mutation of the working state does not rewrite history. `impl Into<String>` accepts either a borrowed `&str` or an owned `String` and converts it to the owned text stored in the frame. That convenience does not change where the text lives after conversion.",
                    "A `Vec<T>` is a growable list stored as one contiguous heap array plus length and capacity metadata. Contiguous means elements sit next to each other in memory, which makes index lookup fast. `frame(index)` uses `.get(index)`, returning `Option<&StepFrame<S>>`: `Some` inside bounds and `None` outside. The caller must decide what an out-of-range step means instead of crashing.",
                    "Worked miniature: a sorting timeline for `[3, 1]` might contain frame 0 Initial `[3, 1]`, frame 1 Compare indices 0 and 1, frame 2 Swap to `[1, 3]`, and frame 3 Done. Scrubbing backward simply displays an earlier immutable frame; no algorithm has to run in reverse.",
                    "Beginner trap: deterministic means the same inputs always produce the same sequence of frames. It does not mean the animation is slow. The browser still animates smoothly by interpolating between deterministic endpoints.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "Generic code is checked with placeholders",
                    body: "Inside `Timeline<S>`, the compiler knows only the operations written in the generic definition. If `push` stores `S`, any `S` works. If code needed `S + S`, it would demand an addition trait bound. The placeholder is powerful because the compiler can verify the recipe once and specialize it safely.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-easing-worked-example",
                heading: "Beginner checkpoint: interpolation and easing are different ideas",
                paragraphs: &[
                    "Interpolation calculates a value between two endpoints. Linear interpolation, or lerp, uses `start + (end - start) * t`, where `t` is progress from 0 to 1. At `t = 0` the result is exactly start; at `t = 1` it is exactly end. Clamping means forcing a value into an allowed range, so progress below 0 becomes 0 and progress above 1 becomes 1.",
                    "Easing changes how progress is spaced over time without changing the endpoints. With ease-in-out cubic, `t = 0.25` becomes about `0.0625`, `t = 0.5` stays `0.5`, and `t = 0.75` becomes about `0.9375`. The object begins slowly, travels quickly in the middle, and settles gently. A pure function is one whose output depends only on its inputs and has no hidden side effects, so easing can be tested without a browser.",
                    "Arc lift adds a sideways journey a vertical bump: `(sin(pi * t) * peak)`. Sine starts at 0, rises to 1 at the midpoint, and returns to 0, so two swapped bars can pass over and under each other instead of overlapping. `requestAnimationFrame` asks the browser to call back before the next screen refresh; the elapsed timestamp becomes sub-progress for the current step.",
                    "Worked bar motion: suppose a bar moves from x = 100 to x = 200. At raw progress 0.25, linear interpolation gives 125. Ease-in-out gives about 106.25 because easing has slowed the early motion. Both reach 200 at progress 1; only the path through time differs.",
                    "Beginner trap: easing is not physics and not the sorting algorithm. Bubble Sort still decides which bars swap; easing only decides how the pixels travel between two already-decided states. Likewise, a frame is a logical step, while a rendered screen update may show fractional progress between frames.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Keep decisions pure; let the player add time",
                    body: "The simulation decides endpoints. The player decides when to show them and how to interpolate. Separating those responsibilities makes scrubbing, testing, and accessibility preferences much easier.",
                }),
                snippets: &[],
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
                id: "beginner-state-machine-model",
                heading: "Start here: a state machine turns events into new snapshots",
                paragraphs: &[
                    "A state is everything needed to describe the present situation: a counter's number, a broker's subscriptions, or a blockchain's current blocks. A command, also called an event when it records something that happened, is an instruction or occurrence such as Increment, Publish(message), or Tamper(block). A transition is the rule that takes the old state plus a command and produces a new state.",
                    "A trait is a contract written before any concrete machine exists. It says every machine must provide an initial state, an initial narration, and an `apply` method. Associated types let each machine choose its own exact state and command types while sharing one session implementation. A pub-sub machine might use `PubSubState` and `PubSubCmd`; a counter machine might use integers and `CounterCmd`.",
                    "A session is the running record: current machine, command history, and timeline of snapshots. Replay means starting again and applying the recorded commands in order. Forking means copying history up to a chosen step and then taking a different branch. Truncating means discarding the future after that step so the new branch becomes the only timeline.",
                    "Worked miniature: a counter starts at 0. `apply(state = 0, Increment)` returns state 1 and narration 'incremented'. Applying Increment again returns 2. Scrubbing back to frame 0 and dispatching Reset truncates frames after 0, records Reset as the second command, and appends state 0. The old future is intentionally discarded by that user action.",
                    "Beginner trap: a state machine is not just an `if` statement. The value of the design is the disciplined boundary: commands are data, transitions are repeatable, and history can be inspected. If a transition secretly reads the clock or a random source, replay stops being deterministic.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: pure transition, recorded history",
                    body: "`apply` is easiest to reason about when it is pure: same state and command always produce the same outcome. The session records commands outside the machine, which turns live interaction into auditable event history.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-borrowing-and-replay",
                heading: "Beginner checkpoint: why `apply` borrows instead of owning",
                paragraphs: &[
                    "The signature `apply(&self, state: &State, cmd: &Command)` mixes two kinds of borrowing. `&self` lets the method read machine configuration. `&State` lets it inspect the current snapshot without consuming or mutating it. `&Command` lets it read the event before the session stores that owned command in its history.",
                    "Returning a new `StepOutcome` is the key safety move. The old state remains intact while the new state is calculated. Only after `apply` succeeds does the session push the command and append the outcome. If a transition needed to fail, the design could return a `Result`; silently mutating the old snapshot would destroy the ability to replay or branch.",
                    "The `let Some(latest) = ... else { return; }` pattern is a guard. It asks for the last frame; on `Some` it binds `latest` and continues, while on `None` it exits early. This is often clearer than nesting the whole function inside an `if let` block. The pattern does not hide an error—it is the explicit empty-session case.",
                    "Clamping with `.min(last_index())` prevents a stale UI step number from slicing beyond the timeline. Slicing here means taking a prefix of frames. If the user has already truncated the session, an old step number may be larger than the new timeline; clamping turns that into the latest valid frame instead of a panic.",
                    "Self-check: to fork at step 3, which two collections must change together? The timeline keeps frames `0..=3`, and the command log keeps the first 3 commands that produced frames 1 through 3. Keeping them synchronized is the invariant that makes replay from the new branch meaningful.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "History is data, not a side effect",
                    body: "When commands are stored as values, tests can generate random command sequences and compare whole timelines. Interactive branching becomes an ordinary data operation rather than a browser-only trick.",
                }),
                snippets: &[],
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
                id: "beginner-geometry-and-scenes",
                heading: "Start here: coordinates, vectors, and where NaN comes from",
                paragraphs: &[
                    "A coordinate is a number naming a position. In SVG, the coordinate system used for scalable drawings, `x` usually increases rightward and `y` increases downward. A `Point` bundles `(x, y)`. A vector is a displacement—a direction plus length—such as `(dx, dy) = (to.x - from.x, to.y - from.y)`. Length is `sqrt(dx*dx + dy*dy)` by the Pythagorean theorem.",
                    "A unit vector has length 1. Rotating `(dx, dy)` by 90 degrees gives `(-dy, dx)`, a perpendicular direction at right angles to the original. Dividing by length normalizes that direction, meaning it rescales it to length 1. Multiplying by `curve_offset` moves the Bezier control point sideways. `NaN`, meaning not-a-number, is the floating-point result of invalid operations such as dividing by zero; once NaN enters coordinates, drawing positions become meaningless.",
                    "A graph scene is a small database: nodes with ids and positions, edges connecting ids, and packets traveling along edges. Ids are names used for lookup, not visual labels. `find` searches for an id; if it is absent, the function returns `None`. The `?` operator is an early-exit shortcut for `Option`: on `None` the whole function returns `None`, and on `Some(value)` it unwraps the value and continues.",
                    "Worked curve: let P0 be `(0, 0)` and P2 be `(100, 0)`, with offset 20. The midpoint is `(50, 0)`, the direction is `(100, 0)`, and the unit perpendicular is `(0, 1)`, so P1 is `(50, 20)`. At `t = 0.5`, the quadratic Bezier weights are `0.25`, `0.5`, and `0.25`, producing `(50, 10)`. That point is halfway along the curve, not halfway to the control point.",
                    "Beginner trap: an edge and a packet are different. The edge is the road; the packet is a vehicle with a progress value. Moving a packet does not change the road. Likewise, validation is not rendering: `validate()` proves that pointer indexes and windows are in bounds before SVG tries to draw them.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: parameters turn geometry into functions",
                    body: "A parameter such as `t` is a dial from 0 to 1. Evaluating a curve at many dial settings creates motion. The same idea appears in easing, interpolation, and animation progress.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-validating-drawings",
                heading: "Beginner checkpoint: an invariant is a promise checked every frame",
                paragraphs: &[
                    "An invariant is a statement that must remain true for the data to make sense. For a cell strip, every cell's stored index must equal its actual position; every pointer must be less than the number of cells; and a window `(lo, hi)` must satisfy `lo <= hi < len`. Zero-based indexing means the first cell is index 0, so valid indexes run from 0 through `len - 1`.",
                    "Iterator words describe repeated checking. `.all(...)` asks whether every item passes and stops at the first failure. `.any(...)` asks whether at least one item triggers a condition and also stops early. `.filter_map(...)` transforms items while discarding `None` results, which is useful when drawing only edges whose endpoints exist.",
                    "Worked invalid scenes: with 4 cells, pointer index 4 is out of bounds because valid indexes are 0, 1, 2, and 3. Window `(2, 1)` is backwards. A cell stored at position 2 but claiming index 5 would draw in one slot while algorithms read another. Validation catches those contradictions before they become visual lies.",
                    "Shared primitives matter because geometry is easy to get subtly wrong in every topic. Solving Bezier curves, pointer positions, and hit bounds once means later topics inherit tested behavior. The scene remains pure data in `viz-core`; the app component merely turns that data into SVG elements.",
                    "Self-check: if a packet references edge `e9` but the scene has no such edge, what should happen? `packet_position` returns `None`, and the renderer skips that packet. That is graceful degradation for drawing, while tests and validation are responsible for treating the scene itself as a bug.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Validate at boundaries",
                    body: "A scene crosses from simulation data to pixels at a clear boundary. Checking bounds there protects every renderer for free and turns vague rendering glitches into precise data errors.",
                }),
                snippets: &[],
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
        sections: &[
            DocSection {
                id: "beginner-text-tokens-lifetimes",
                heading: "Start here: text is bytes, characters, and labeled slices",
                paragraphs: &[
                    "Source code is stored as bytes, meaning individual numbers from 0 to 255. A character such as `a` is one byte in UTF-8, while `←` needs three bytes. UTF-8 is the encoding that maps Unicode characters to byte sequences and lets ASCII letters occupy one byte. A slice is a contiguous view into existing bytes or characters, described by a start position and length.",
                    "A lexer, also called a scanner or tokenizer, reads text left to right and groups it into tokens: keywords, identifiers, numbers, strings, comments, lifetimes, and punctuation. A token is a meaningful chunk plus a kind label. Lexing is only the first compiler stage; a parser later checks grammar such as whether expressions combine legally. Highlighting only needs tokens, so it can be simpler than a full compiler front end.",
                    "Ownership is the reason lifetimes exist. If a token stores `&'a str`, the apostrophe and letter name a region called `'a` during which the borrowed source must stay alive. Without that promise, a token could point to freed memory—a dangling pointer. Zero-copy means tokens point into the original source instead of allocating a new `String` for every word.",
                    "Worked tokenization: the text `let total = 42;` becomes keyword `let`, plain space, plain identifier `total`, plain space, punctuation `=`, plain space, number token `42`, and punctuation `;`. The lexer does not need to know what `total` means; it only needs rules for where one chunk ends and the next begins.",
                    "Beginner trap: a byte offset is not the same as a character number. `←` is one character but three bytes, so advancing a cursor by 1 byte from its first byte would land inside the character. Safe slicing must advance by whole UTF-8 characters using `char::len_utf8`.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: lexical scanning is a state machine",
                    body: "At each position the scanner asks what kind of chunk could start here, consumes the longest valid chunk, emits a token, and repeats. Longest-match matters because `//` should become one comment start to end-of-line, not two punctuation tokens.",
                }),
                snippets: &[],
            },
            DocSection {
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
            },
            DocSection {
                id: "beginner-scanner-rules",
                heading: "Beginner checkpoint: scanner rules are ordered decisions",
                paragraphs: &[
                    "The highlighter first chooses a language-specific scanner. Rust has attributes, lifetimes, and char literals; TOML and YAML use config rules; Bash and Python share a shell-like scanner; JavaScript and Java share a related scanner; CSS has selectors and properties. Dispatch means selecting the right rule set before scanning a line.",
                    "Order matters. A comment consumes the rest of the line, so symbols inside a comment must not start strings or keywords. A quoted string scanner skips escaped quotes, because a backslash before a quote means that quote is part of the string rather than its end. An attribute scanner tracks bracket depth and also skips strings inside brackets, so a closing bracket inside text does not end the attribute early.",
                    "Number scanning recognizes decimal digits, underscores as visual separators, hexadecimal after `0x`, binary after `0b`, a fractional part, and suffix letters such as `u16`. Identifier scanning starts with a letter or underscore and continues with letters, digits, or underscores. If no special rule matches, one punctuation byte or one plain character is consumed. That fallback is what keeps unknown syntax from stopping the highlighter.",
                    "The lossless invariant says tokenization may classify text but may not lose or invent text. Concatenating token slices reproduces each scanned line; the renderer handles the line breaks between lines. This separates two possible bugs: wrong color is a classification bug, while missing text is a data-loss bug. Property tests are powerful here because they can generate punctuation, arrows, quotes, and partial tokens that a human test list would forget.",
                    "Beginner trap: highlighting is not compiling. The lexer does not need to prove that `let = 4;` is valid Rust. It only needs plausible token boundaries for coloring. A real compiler would run a parser and type checker afterward and reject that line.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Fallback beats perfection for display code",
                    body: "A documentation highlighter should always produce a view. Specialized scanners handle common syntax, and the plain fallback guarantees progress on malformed or newer language constructs.",
                }),
                snippets: &[],
            },
            DocSection {
                id: "beginner-inline-span-parser",
                heading: "Inline prose spans: code and emphasis without raw markup",
                paragraphs: &[
                    "Documentation paragraphs are plain Rust strings, but the rendered page should show some words as inline code and some as strong emphasis. A delimiter is a marker that opens and closes a span. Here the markers are a backtick for code and a pair of asterisks for strong text. A span is a slice of the original paragraph between markers.",
                    "The inline parser walks the paragraph once. When it finds a complete opening and closing marker, it emits the preceding plain slice, then the code or strong slice, and resumes after the closer. When a marker has no closer, the text is preserved as plain prose instead of causing a panic. Panicking means abrupt failure; preserving the text is safer for prose.",
                    "Worked example: the sentence with the `get` method contains plain text before the first backtick, code text `get`, and plain text afterward. The parser searches for the next backtick rather than assuming a fixed word length. Positions are byte indexes, so after each ordinary character it advances by that character's UTF-8 length.",
                    "This design explains a strict authoring rule: every backtick in prose must be paired, because a lone backtick would remain visible in the rendered page. Tests scan headings, concepts, paragraphs, callouts, and annotations to enforce that rule across the whole guide.",
                    "Self-check: why not use a full Markdown library? The guide needs only two span types, and a tiny parser has fewer dependencies and more predictable output. The trade-off is that authors must use the supported syntax rather than every Markdown feature.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: a tiny parser is still a scanner",
                    body: "Inline parsing uses the same pattern as lexing: cursor, search for a delimiter, emit a slice, advance. The difference is the token set—plain, code, and strong instead of keywords and punctuation.",
                }),
                snippets: &[],
            },
        ],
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
                id: "beginner-sorting-vocabulary",
                heading: "Start here: sorting means same items, new order",
                paragraphs: &[
                    "An algorithm is a finite sequence of steps that transforms input into output. For sorting, the input is a list and the output must be a permutation—exactly the same items, rearranged—whose values are non-decreasing from left to right. Non-decreasing means each step is greater than or equal to the previous value; equal neighbors are allowed.",
                    "A comparison asks how two values relate. A write changes a stored slot. An index is a zero-based position in the list. Big-O notation describes how work grows as input size `n` grows: `O(n)` doubles when `n` doubles, while `O(n^2)` roughly quadruples. Space complexity measures extra memory. Stability means equal values keep their original relative order, which matters when equal keys carry different records.",
                    "Recursion means a function calls itself on a smaller problem. A pivot is a chosen value used to partition a range into smaller and larger parts. A prefix is the part already processed at the left; a suffix is the part not yet processed at the right. A pass is one sweep across some or all of the list.",
                    "Worked miniature on `[5, 2, 4]`: Bubble Sort compares 5 and 2, swaps to `[2, 5, 4]`, compares 5 and 4, swaps to `[2, 4, 5]`, then a clean pass proves sortedness. Insertion Sort treats `[5]` as sorted, inserts 2 before it, then inserts 4 between 2 and 5. Both outputs are permutations; only the sequence of operations differs.",
                    "Beginner trap: sorting the display is not the same as sorting identity. If two bars both show value 5, they may be different records. Storing an immutable `id` beside `value` lets the visualization prove that swaps moved the same records rather than inventing new ones.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: correctness versus cost",
                    body: "Correctness asks whether the output is a sorted permutation. Complexity asks how much time and memory the method spends getting there. A fast but wrong sort is useless; a correct but enormous one may be impractical.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-sorting-tradeoffs",
                heading: "Beginner checkpoint: five correct answers, five different costs",
                paragraphs: &[
                    "Bubble, Insertion, and Selection are easy to watch because each pass makes a visible local decision. Bubble moves large values right, Insertion grows a sorted left prefix, and Selection repeatedly finds the minimum of the unsorted suffix. Their worst-case comparisons grow quadratically, written `O(n^2)`, although Insertion and Bubble can stop early on friendly input.",
                    "Merge Sort divides the range in half until pieces have at most one element, sorts each piece, then merges two sorted runs by repeatedly taking the smaller head. Dividing in half creates about `log2(n)` levels, and merging each level costs `O(n)`, giving `O(n log n)` time with `O(n)` temporary storage. Quick Sort partitions around a pivot and recurses on both sides; it often uses little extra space, but a bad pivot sequence can degrade toward `O(n^2)`.",
                    "A deterministic pseudo-random number generator, or PRNG, uses arithmetic to produce repeatable irregular-looking values from a seed. A seed is the starting number. XOR combines bits: equal bits produce 0 and different bits produce 1. Shifting moves bits left or right. Wrapping arithmetic deliberately discards overflow bits modulo 2^64 for a `u64`. Determinism means the same seed always generates the same preset array, which makes bugs reproducible from a URL.",
                    "Borrowing explains the simulation code shape. `&mut SortState` gives one function temporary exclusive write access. It can mutate `items`, then clone the state into the timeline. `.get(index)` returns `Option` instead of panicking, and `.get_mut(k)` returns a safe mutable slot. The compiler is checking aliasing before runtime: two writers cannot silently modify the same state at once.",
                    "Self-check: a final frame is sorted but contains `[1, 2, 2, 9]` when the input was `[9, 2, 3, 1]`. Is the algorithm correct? No. Sortedness alone is not enough; the permutation invariant catches the invented 2 and missing 3. That is why property tests check both properties on every frame.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Choose by input and constraints, not by fashion",
                    body: "Tiny nearly sorted data favors Insertion Sort. Guaranteed latency favors Merge Sort. Memory limits may favor an in-place method. The visualization exists so those trade-offs can be seen rather than memorized.",
                }),
                snippets: &[],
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
                meaning: "An ordered key-to-count table. Iteration visits keys in sorted order, and `entry` finds or creates one count in a single lookup.",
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
                id: "beginner-window-vocabulary",
                heading: "Start here: a window is a movable contiguous range",
                paragraphs: &[
                    "A substring is a contiguous piece of a string; a subarray is the same idea for a list. Contiguous means no gaps: indexes `2, 3, 4` form one window, while `2, 4` does not. A window can be written `[L, R]`, where `L` is the left index and `R` is the right index. Its length is `R - L + 1` because both endpoints are included.",
                    "A frequency map counts how many times each symbol currently appears inside the window. Coverage means every required symbol has reached at least its required count. An invariant is the property restored after each repair step. Amortized analysis observes that a pointer may move many times in one outer iteration, yet each index moves at most once overall, so total movement remains linear.",
                    "Worked Longest Substring on `abcabcbb`: expand through `abc` for length 3. The next `a` duplicates index 0, so shrink L past the old `a`; the window becomes `bca`, still length 3. Continue until the final repeated `b` forces L forward, leaving `ab` of length 2. The answer remains 3.",
                    "Opposite-end pointers add a discard proof. A candidate is dominated when another candidate is at least as good in every relevant dimension, so the dominated one can never lead to a better answer. Sorting is a precondition for 3Sum: after sorting, comparing the total with zero tells us which side must move to increase or decrease the sum.",
                    "Beginner trap: unequal expansion and shrinking does not make the algorithm quadratic. R visits each index once and L visits each index once. The nested `while` looks alarming, but its total iterations across the whole run are bounded by `n`.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: windows trade memory for rescanning",
                    body: "The frequency map spends memory proportional to distinct symbols in the window. In exchange, the algorithm avoids restarting the search for every possible left edge, reducing a quadratic scan to one pass.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-pointer-decision-guide",
                heading: "Beginner checkpoint: choose the pointer motion from the invariant",
                paragraphs: &[
                    "Ask four questions in order. Is the desired range contiguous? If yes, a window may work. Must its length be fixed? If yes, slide by adding one and removing one. Must a property be repaired as the right edge grows? If yes, maintain counts and shrink from the left. Is the list sorted and are candidates at both ends? If yes, opposite-end pointers may discard a side.",
                    "Trapping Rain Water needs both side maxima. At the left pointer, the water over that bar cannot exceed `left_max - h[left]`; when the left bar is no taller than the right bar, a wall at least as tall is known to exist on the right, so the left side is final. The symmetric argument finalizes the right pointer.",
                    "Fast and slow pointers answer a distance question. If fast moves two edges per tick and slow moves one, then after `k` ticks fast is at distance `2k` and slow at `k`. When fast can no longer move twice, slow is at the middle. In a cycle, the hare eventually laps the tortoise and they meet; that is convergence, not the middle-node argument, so do not confuse the two uses.",
                    "Worked fixed window: values `[2, 1, 5, 1, 3, 2]`, `k = 3`. The first sum is 8. Sliding to `[1, 5, 1]` subtracts 2 and adds 1, giving 7. Sliding to `[5, 1, 3]` subtracts 1 and adds 3, giving 9, the maximum. No sum is recomputed from three new additions after the seed window.",
                    "Self-check: why does 3Sum sort first? Convergence relies on order. Without sorting, a positive sum does not tell us whether moving L or R will reduce it. The sort costs `O(n log n)` and buys a linear two-pointer scan for each fixed index.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Name the invariant before moving pointers",
                    body: "Write the sentence that is true after every repair step. If you cannot state it, the pointer motion is probably a guess. If you can state it, termination and complexity usually follow from monotonic movement.",
                }),
                snippets: &[],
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
                id: "beginner-graph-vocabulary",
                heading: "Start here: vertices, edges, paths, and frontiers",
                paragraphs: &[
                    "A graph is a set of vertices, often called nodes, connected by edges. A directed edge has a permitted direction; an undirected edge can be traversed either way. A weighted edge carries a cost, such as travel time. Degree is the number of edge endpoints at a vertex; in-degree counts incoming directed edges and out-degree counts outgoing directed edges.",
                    "A path is a sequence of valid edges. A component is a maximal set of vertices connected to one another. A cycle is a path that returns to its start without repeating intermediate vertices, except for that final return. Adjacency means connected by an edge. A tree is a connected acyclic graph: exactly one simple path joins any two vertices.",
                    "A frontier is the set of discovered vertices that have not yet been processed. A queue allows first-in, first-out processing, producing breadth-first search, or BFS, by layers. A stack allows last-in, first-out processing, producing depth-first search, or DFS, by plunging along one branch. A priority queue processes the smallest key first; a min-heap implements that efficiently.",
                    "Worked miniature: edges `A-B`, `A-C`, `B-D`, and `C-D`. Starting at A, BFS discovers B and C at distance 1, then D at distance 2 through either B or C. DFS might travel A-C-D and discover D before backtracking to B. Both can visit every vertex, but they answer distance questions differently.",
                    "Beginner trap: visiting a vertex is not the same as finishing it. Discovery means it entered the frontier; processing or settling means its outgoing edges were examined. Many bugs come from marking the wrong moment or forgetting to mark at discovery, allowing the same vertex to enter repeatedly.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: representation chooses the operation",
                    body: "An adjacency list stores outgoing neighbors and is efficient for sparse graphs. An adjacency matrix stores every pair and makes edge lookup constant time but uses quadratic memory. This project visualizes explicit node and edge records, then derives adjacency lists inside algorithms.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-choosing-a-frontier",
                heading: "Beginner checkpoint: match the frontier to the question",
                paragraphs: &[
                    "Use BFS when every edge has the same cost and the first time you reach a target must be shortest. Use DFS when the goal is to explore connected regions, exhaust branches, or naturally unwind a tree. Use a min-heap when edges have positive weights and the next safest vertex is the one with smallest tentative distance.",
                    "Worked Dijkstra relaxation: source S has distance 0. Edges S-A cost 4 and S-B cost 2 initially tentatively set A = 4 and B = 2. The heap settles B first. If B-A costs 1, relaxation improves A from 4 to 3. Settling order is therefore B, then A—unless another path improves A further before A is popped with its smallest entry.",
                    "Relaxation means testing whether going through the current settled vertex improves a neighbor's distance: `dist[u] + w(u,v) < dist[v]`. Tentative means not yet proven final. Settled means popped from the heap as the minimum and skipped if a stale larger heap entry appears later. Positive weights are essential; a hidden negative edge could improve a settled vertex afterward.",
                    "Topological order is a linear ordering of directed acyclic graph vertices such that every edge points forward. Kahn's algorithm repeatedly removes in-degree-zero vertices. If vertices remain with positive in-degree, each remaining vertex still waits on another remaining vertex, proving a cycle. A cycle is impossible for prerequisites because no first course can satisfy the loop.",
                    "Union-Find maintains components as rooted trees. `find(x)` returns the root representative. Rank is a height upper bound used to attach the shallower tree under the deeper one. Path compression rewires visited nodes directly to the root. If `find(a) == find(b)`, adding edge `a-b` creates redundancy and therefore a cycle in that component.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "State the sortedness or positivity premise",
                    body: "Binary search needs sorted order, Dijkstra needs nonnegative weights, and Kahn needs a directed acyclic graph for a complete order. Algorithms are contracts: inputs must satisfy the premise before the conclusion is guaranteed.",
                }),
                snippets: &[],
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
                id: "beginner-dp-vocabulary",
                heading: "Start here: DP is remembering answers to named subquestions",
                paragraphs: &[
                    "Dynamic programming, or DP, breaks a problem into overlapping subproblems: smaller questions that recur many times. A state is one precisely named subquestion, such as 'fewest coins for amount 7' or 'best knapsack value using the first 3 items with capacity 5.' A recurrence is the formula that builds a state from smaller states. A base case is a state small enough to answer directly.",
                    "A dependency is a state that must be known before the current state can be computed. Fill order is any order respecting those dependencies. Memoization is top-down: recursion asks the big question, recurses into needed smaller questions, and stores each answer in a memo table. Tabulation is bottom-up: loops fill a table from base cases upward. They compute the same recurrence in opposite discovery orders.",
                    "A prefix is everything up to an index, such as the first `i` characters. In a two-dimensional table, `dp[i][j]` usually means prefixes of both inputs. Backtracking follows stored choices or neighbor comparisons backward from the final cell to recover one optimal solution, not just its numeric answer.",
                    "Worked Fibonacci intuition: naive recursion for fib(5) repeatedly asks fib(3), fib(2), and fib(1). Memoization asks fib(5), which asks fib(4) and fib(3), and then reuses each computed value. Tabulation computes 0, 1, 1, 2, 3, 5 in increasing order. The recurrence is the same; the control flow differs.",
                    "Beginner trap: a table cell without a sentence definition is meaningless. Before writing `dp[i][j]`, say exactly what prefixes, items, capacity, or amount it represents. Most DP bugs are definition bugs: row and column meanings get swapped, an inclusive endpoint is treated as exclusive, or a base case contradicts the sentence.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: optimal substructure is a premise",
                    body: "DP is valid when an optimal solution can be assembled from optimal solutions to its smaller states. If a locally optimal remainder cannot be part of a global optimum, storing it may discard the true answer.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-dp-worked-tables",
                heading: "Beginner checkpoint: read a finished cell as a sentence",
                paragraphs: &[
                    "For Coin Change with coins `[1, 2, 5]`, read `dp[11] = 3` as 'amount 11 needs three coins.' A winning last coin might be 5, because `dp[6] = 2`, so the recurrence chooses `dp[6] + 1`. Backtracking repeatedly asks which last coin explains the stored optimum.",
                    "For LCS between `abcde` and `ace`, the final cell means 'the longest common subsequence of all five first-string characters and all three second-string characters.' It equals 3, and the subsequence is `ace`. Each diagonal step during backtracking corresponds to one matched character; each up or left step corresponds to dropping a character.",
                    "For Knapsack, read `dp[r][c]` as 'best value using a subset of the first r items whose total weight is at most c.' The previous row is mandatory for both choices. Skip means item `r` is absent; take means item `r` is present once and the remaining capacity is solved without it. That is the entire 0/1 constraint in one dependency rule.",
                    "Partition Equal Subset Sum is Boolean DP: `true` means reachable, `false` means not reachable. Its table answers many capacity questions while processing items. The final target cell is the only cell asked by the original problem, but intermediate cells are the memory that makes the answer efficient.",
                    "Self-check: if a knapsack cell reads the current row for its take candidate, what bug appears? The same item can be taken repeatedly because the subproblem already includes it. Previous-row dependencies are not a style preference; they encode the 'at most once' rule.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Test the definition at the corners",
                    body: "Check empty prefixes, zero capacity, zero amount, and one-item tables first. Corner cases expose off-by-one errors—mistakes between including and excluding an endpoint—before the full table hides them.",
                }),
                snippets: &[],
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
                meaning: "A standard-library binary search that returns the first index where a predicate becomes true; tests use it as an independent reference for Lower Bound.",
            },
        ],
        sections: &[
            DocSection {
                id: "beginner-binary-search-vocabulary",
                heading: "Start here: search only works when order gives information",
                paragraphs: &[
                    "Binary search assumes the list is sorted in non-decreasing order. That precondition is the key: comparing the middle value with the target tells us which half cannot contain the first acceptable position. An index is a position; a range is the set of indexes still possible. Exact search asks whether the target exists. Lower bound asks for the first index whose value is at least the target, whether or not that value equals it.",
                    "A closed interval `[lo, hi]` includes both endpoints. A half-open interval `[lo, hi)` includes `lo` but excludes `hi`, often using `hi = len` as a sentinel just past the end. Sentinel means a deliberate boundary value that simplifies termination. The midpoint formula `lo + (hi - lo) / 2` avoids adding two large indexes directly, which could overflow the integer type.",
                    "Worked trace on `[1, 3, 5, 7, 9]` for lower bound of 6: range `[0, 5)`, midpoint 2 has value 5, which is too small, so `lo = 3`. Next midpoint 4 has value 9, at least 6, so `hi = 4`. The loop ends at index 3, correctly pointing to 7, the first value at least 6.",
                    "A rotated sorted array is a sorted list cut at one point and swapped, such as `[7, 9, 1, 3, 5]`. One side of the midpoint is still sorted. Comparing `a[lo]` with `a[mid]` identifies that ordered side, after which one range test decides whether the target can live there.",
                    "Beginner trap: binary search is not 'check the middle.' It is maintaining a proof that the answer cannot be in the discarded half. If the invariant sentence is wrong at loop entry, halving only reaches the wrong answer faster.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: logarithmic search",
                    body: "Each probe discards about half the candidates. After `k` probes at most `n / 2^k` remain, so about `log2(n)` probes suffice. One million sorted values need roughly twenty probes, not a million comparisons.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-answer-space-checkpoint",
                heading: "Beginner checkpoint: when the index is the answer itself",
                paragraphs: &[
                    "A predicate is a yes-or-no question. It is monotonic when answers change only once, typically false, false, true, true as the candidate grows. Binary search on the answer searches over possible answers rather than array positions. Each probe asks, 'Is this candidate feasible?' A feasibility check is the separate computation that answers that question, often by simulating the whole input.",
                    "Worked eating-speed example: piles are `[3, 6, 7, 11]` and at most 8 hours are allowed. Speed 4 needs `1 + 2 + 2 + 3 = 8` hours, so feasible. Speed 3 needs `1 + 2 + 3 + 4 = 10`, not feasible. Because every speed above 4 is also feasible, the transition point is the minimum feasible speed.",
                    "Ceiling division computes `(p + s - 1) / s` for positive pile `p` and speed `s`. It rounds partial hours up because one hour can finish only one pile in the classic problem. Converting to `i64` prevents intermediate overflow in the simulation; overflow means exceeding the largest representable integer.",
                    "Initial bounds need care. The low bound should be the smallest candidate worth considering, and high bound should be feasible or a documented sentinel. If no candidate is feasible, the problem statement must say what to return. Binary search finds a transition only when the predicate has that single-transition shape.",
                    "Self-check: if feasibility is true for small candidates and false for large candidates, the predicate is decreasing instead of increasing. Reverse the comparison in the search, but first prove the pattern; do not merely flip branches until tests pass.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Separate the predicate from the search",
                    body: "Write `feasible(x)` as a plain simulation, prove or test its monotonic pattern, then binary-search it. This separation turns a clever answer transformation into two understandable pieces.",
                }),
                snippets: &[],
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
                id: "beginner-heap-vocabulary",
                heading: "Start here: a heap is priority order, not sorted order",
                paragraphs: &[
                    "A regular queue removes items in arrival order. A priority queue removes the item with the smallest or largest priority key, regardless of arrival order. A heap is a data structure that supports inserting a key and repeatedly extracting the minimum or maximum. It is not a fully sorted list: only the extreme key is guaranteed to be at the root.",
                    "A complete binary tree is filled level by level from the left, with no gaps. Storing that tree in a flat array lets index arithmetic find relatives: for zero-based index `i`, children are `2i + 1` and `2i + 2`, and the parent is `(i - 1) / 2` using integer division. Because a complete tree with `n` nodes has height about `log2(n)`, walking to the root or leaf takes logarithmic steps.",
                    "A min-heap invariant says every parent is less than or equal to each child. Therefore the minimum is at index 0. Push places a new value at the end and sifts it up while it is smaller than its parent. Pop moves the last value to the root and sifts it down while a child is smaller. Sift means repeatedly swapping to restore the invariant along one path.",
                    "Worked pushes into an empty min-heap: push 5 gives `[5]`; push 3 sifts above 5 giving `[3, 5]`; push 8 appends giving `[3, 5, 8]`; push 1 appends at index 3, swaps with parent index 1 value 5, then with root 3, giving `[1, 3, 8, 5]`. The array is not sorted because 3 sits before 8 and 5, yet the next pop is correctly 1.",
                    "Beginner trap: after popping 1, the last value 5 moves to the root and may sift down. The heap does not become sorted by one pop; it becomes a valid heap whose new root is the next minimum. Sorting by repeated pops works, but costs `O(n log n)` and uses the heap as a sorting engine.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: a balanced tree hidden in an array",
                    body: "Completeness gives balance, and balance gives logarithmic height. Index arithmetic replaces child pointers, so the heap is cache-friendly and compact while retaining tree operations.",
                }),
                snippets: &[],
            },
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
            DocSection {
                id: "beginner-heap-applications",
                heading: "Beginner checkpoint: keep only the candidates that can win",
                paragraphs: &[
                    "Top-K largest values in a stream uses a min-heap of size at most `k`. The heap contains the best `k` values seen so far, and its root is the weakest of those winners. A new value replaces the root only when it is larger than that weakest winner. The losing values are discarded immediately, so memory stays `O(k)` instead of storing the entire stream.",
                    "Merging k sorted lists uses the same candidate idea. Each list contributes only its current head, because every later element in that list is at least as large. Pop the smallest head, append it to the output, and push that list's next element. The heap never contains `k` copies of whole lists.",
                    "Worked stream `[4, 1, 9, 7]` with `k = 2`: after 4 and 1, heap is `[1, 4]`. Value 9 evicts root 1, heap becomes `[4, 9]` after sifting. Value 7 evicts 4, leaving `[7, 9]`. The heap root always tells you the current threshold for entering the top two.",
                    "Tie-breaking matters when keys compare equal. A heap may return equal keys in an order determined by insertion and tree shape, not FIFO order. If stable priority order is required, store `(key, sequence_number)` and compare the sequence as a secondary key.",
                    "Self-check: why not keep all values and sort at the end for Top-K? Sorting all `n` values costs `O(n log n)` time and `O(n)` stored candidates. A size-`k` heap costs `O(n log k)` and `O(k)` candidates, a major saving when `k` is small and the stream is huge.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "The heap is a filter at the frontier",
                    body: "Whether the frontier is a graph frontier, a stream of candidates, or list heads, the heap answers one question quickly: what is the best next thing? That is why the same structure appears in Dijkstra, Top-K, and merging.",
                }),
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
                meaning: "Repeatedly matches the stack's last element: on `Some` it binds a copy of the top pair and continues; on `None` the loop ends without unwrapping an empty stack.",
            },
        ],
        sections: &[
            DocSection {
                id: "beginner-monotonic-stack-vocabulary",
                heading: "Start here: a stack remembers what is still unresolved",
                paragraphs: &[
                    "A stack is a last-in, first-out container: `push` adds to the top and `pop` removes from the top. Monotonic means the stored values follow one order, such as strictly decreasing from bottom to top. Unresolved means an item is waiting for a later item that will reveal its answer, such as the next warmer day.",
                    "Amortized analysis averages cost over a whole run. A nested while loop looks quadratic, but each index is pushed once and popped at most once, so total pushes and pops are at most `2n`. The expensive inner iterations are paid for by earlier pushes; that is why the pattern stays linear.",
                    "Worked Daily Temperatures `[73, 74, 75, 71, 69, 72, 76, 73]`: 73 waits for 74, 74 waits for 75, and 75 remains at the bottom while cooler days 71 and 69 stack above it. When 72 arrives it resolves 69 and 71. When 76 arrives it resolves 72 and finally 75. Answers are `[1, 1, 4, 2, 1, 1, 0, 0]`, where 0 means no warmer day follows.",
                    "Histograms use the same stack differently. A bar stays on the stack while it could be the limiting height of a rectangle extending rightward. When a shorter bar arrives, taller bars can no longer extend past it, so they pop and their widths are computed from the new stack top.",
                    "Beginner trap: the stack stores indexes as well as values. The value tells us when to pop; the index tells us distance or width. Storing only values would force a second search to recover positions.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: charge work to pushes",
                    body: "Every pop removes an item that was previously pushed. Counting pushes and pops separately proves linear total work even though one outer iteration may pop many items.",
                }),
                snippets: &[],
            },
            DocSection {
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
            },
            DocSection {
                id: "beginner-monotonic-stack-checkpoint",
                heading: "Beginner checkpoint: boundaries turn stack order into widths",
                paragraphs: &[
                    "For a popped histogram bar, the previous smaller bar is the left boundary and the current shorter-or-sentinel bar is the right boundary. Width is the distance between those boundaries minus one place for the popped index itself. The exact formula depends on whether equal heights are popped, so state the tie rule before coding.",
                    "Worked histogram `[2, 1, 5, 6, 2, 3]`: when height 2 at index 4 arrives, it pops 6 at index 3 with previous smaller index 2 and width 1, area 6; then pops 5 at index 2 with previous smaller index 1 and width 2, area 10. The best rectangle is heights 5 and 6 across indexes 2 and 3, area 10.",
                    "A sentinel is an extra boundary value that forces cleanup. Appending height 0 at virtual index `n` pops every positive bar; empty stack then means width extends to the left edge. This avoids a separate flush loop, but only because 0 is less than or equal to every nonnegative histogram bar.",
                    "Strict versus non-strict comparisons decide equal-height handling. Popping on `current <= top` resolves equal values immediately; popping only on `current < top` preserves older equal items. Either can be correct if distance and width formulas match that choice. Beginner bugs often mix a strict pop rule with a non-strict width rule.",
                    "Self-check: in a decreasing stack for next greater element, can a new value resolve an item below the top without resolving the top first? No. It must pop from the top down because the top is the nearest unresolved candidate; monotonic order guarantees the first current value that pops it is its answer.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Write the boundary sentence",
                    body: "For every popped item, name its left boundary, right boundary, and why the current item proves no wider rectangle or farther answer is possible. If that sentence is missing, the width formula is likely accidental.",
                }),
                snippets: &[],
            },
        ],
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
        sections: &[
            DocSection {
                id: "beginner-backtracking-vocabulary",
                heading: "Start here: backtracking is DFS with undo",
                paragraphs: &[
                    "A decision tree draws every possible sequence of choices. Each node is a partial path, each branch is a choice, and each leaf is a point where the search stops or records an answer. Recursion is the automatic stack of function calls that remembers where to return after exploring a branch. Depth-first search follows one branch to its end before trying siblings.",
                    "Append means add to the end of the current path; pop means remove that same last item. Undo restores the exact state before a choice. Pruning means stopping early when a branch cannot possibly succeed, such as when a remaining target is already negative. A constraint is a rule every valid path must keep satisfying.",
                    "For subsets, each element has two choices—take or skip—so `n` elements create `2^n` paths. For permutations, order matters and used flags prevent repeats, creating `n!` full paths. For combinations, order usually does not matter; a start index prevents choosing the same set in a different order while allowing controlled reuse in Combination Sum.",
                    "Worked subsets of `[1, 2]`: start with empty path and record `[]`; choose 1, record `[1]`; choose 2, record `[1, 2]`; undo 2 and 1; choose only 2, record `[2]`. Recording at every tree node gives all subsets, not only leaves.",
                    "Beginner trap: forgetting to pop corrupts sibling branches because choices leak into one another. Mutating one shared path is efficient only if every recursive call restores it before returning. Clone the path only when saving a solution that must outlive the recursion.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: search state includes call arguments",
                    body: "The current path is not the whole state. Start index, used flags, remaining target, and depth also describe where the search is. Undo must restore all mutable parts, not just the visible path.",
                }),
                snippets: &[],
            },
            DocSection {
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
            },
            DocSection {
                id: "beginner-backtracking-checkpoint",
                heading: "Beginner checkpoint: correctness lives in what you restore",
                paragraphs: &[
                    "Before recursing, list every mutable thing the branch changed: path, used flags, remaining target, current sum, or board marks. The undo step must reverse each one in the opposite spirit of the choice. If a flag was set, clear it; if a sum was added, subtract it or recompute from immutable arguments; if a path item was pushed, pop it.",
                    "Pruning is safe only when the discarded subtree cannot contain an answer. In Combination Sum with positive candidates, `remaining < 0` proves overshoot. With sorted candidates, a candidate larger than the remaining target may also prove later candidates too large. If negative numbers were allowed, that proof would collapse.",
                    "Duplicates require a deliberate policy. Sorting and skipping equal siblings prevents the same subset or combination from being generated through different index paths. Permutations with duplicate values need a used array plus a rule for choosing which copy represents each value; otherwise identical outputs multiply.",
                    "The decision-tree size is the real cost. Subsets explore one node per subset; permutations explore all prefixes, not just leaves; Combination Sum explores only branches surviving pruning. Space is usually recursion depth plus the saved solutions, unless every solution is stored.",
                    "Self-check: after `path.push(x)` and recursion returns, why must `path.pop()` execute even if the recursive call found a solution? Because the caller still has sibling choices totry from the parent path. A solution record is a clone; the live path must return to its prior shape.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Make undo mirror choose",
                    body: "Write the pair together: push/pop, mark/unmark, add/subtract. Reviewers can then audit symmetry. Most backtracking bugs are lost-state bugs, not algorithm-discovery bugs.",
                }),
                snippets: &[],
            },
        ],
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
                meaning: "Sorts without preserving the original order of equal keys. Event tuples include a tie-breaker, so equal-time order is deliberate rather than accidental.",
            },
            RustConcept {
                term: "windows(2)",
                meaning: "An iterator adapter that yields neighboring pairs. Tests use it to check that every adjacent pair of merged intervals is disjoint.",
            },
        ],
        sections: &[
            DocSection {
                id: "beginner-interval-vocabulary",
                heading: "Start here: intervals are ranges with endpoint rules",
                paragraphs: &[
                    "An interval is a range from a start endpoint to an end endpoint. This project treats intervals as inclusive ranges in the merge rule: `[1, 3]` and `[3, 5]` overlap at endpoint 3 and merge. Other problems may use half-open ranges, so always state whether endpoints are included before writing a comparison.",
                    "Two intervals overlap when neither ends before the other begins. Sorting by start time turns a global overlap search into a neighbor check: once sorted, only the current merged interval can overlap the next interval. Sorting cost dominates at `O(n log n)`; the scan afterward is `O(n)`.",
                    "A sweep line imagines a vertical line moving from left to right through time. Each meeting becomes a start event `+1` and an end event `-1`. Concurrency, meaning overlapping at one moment, is the running sum of events. At equal timestamps, ends are processed before starts when back-to-back meetings may reuse a room.",
                    "Worked merge: `[[1,3],[2,6],[8,10],[15,18]]` sorts by start. `[2,6]` overlaps `[1,3]`, extending the merged end to 6. `[8,10]` starts after 6, so it becomes a new interval. The result is `[[1,6],[8,10],[15,18]]`.",
                    "Greedy means making the best available local choice without a table of all futures. Jump Game keeps `farthest`, the farthest index reachable so far. If the current index passes `farthest`, it is unreachable; otherwise its jump may extend the frontier. The proof relies on processing indexes in order and retaining only the maximum reach.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: sort to expose locality",
                    body: "Sorting does not merely arrange output. It changes which comparisons are necessary. After sorting by start, any interval that could overlap the current merged block must be the next one encountered.",
                }),
                snippets: &[],
            },
            DocSection {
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
            },
            DocSection {
                id: "beginner-interval-checkpoint",
                heading: "Beginner checkpoint: endpoint ties are part of the problem",
                paragraphs: &[
                    "Before merging or sweeping, write the endpoint convention in one sentence: touching intervals merge, or an end at time `t` frees the resource before a start at `t`. That sentence determines `<=` versus `<` and the event sort tie-break. Code cannot infer the convention from the word 'overlap' alone.",
                    "Worked concurrency: meetings `[0,5]`, `[5,10]`, and `[3,7]`. Events process end at 5 before start at 5, so the running count goes 1, then 2 when `[3,7]` starts, back to 1 at 5, then 2 at the next start. The peak is 2 rooms.",
                    "Sorting stability is irrelevant when the sort key fully determines event order, but event kind must be part of the key at equal times. `sort_unstable` may reorder equal keys arbitrarily; therefore equal-time event order cannot be left to stability. Put the delta tie-break in the tuple itself.",
                    "Greedy farthest reachability has an invariant: when index `i` is reached, every index up to `farthest` is reachable. Processing `i` can only extend that frontier to `i + nums[i]`. If `i` itself exceeds `farthest`, the frontier has a gap and later indexes cannot be reached by jumping over it under the rules.",
                    "Self-check: why does merging need only compare with the last merged interval after sorting? Starts are non-decreasing, so the next start is the earliest possible start among all remaining intervals. If it begins after the current merged end, no later interval can overlap that block either.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Greedy is a proof, not optimism",
                    body: "A greedy choice is justified when exchanging it into an optimal solution never makes that solution worse. If you cannot state the exchange or invariant, use DP or exhaustive search instead of hoping the local choice works.",
                }),
                snippets: &[],
            },
        ],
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
        sections: &[
            DocSection {
                id: "beginner-linked-list-vocabulary",
                heading: "Start here: a linked list is a chain of next pointers",
                paragraphs: &[
                    "An array stores elements in neighboring slots, so index 3 directly predicts where an element lives. A linked list stores nodes, and each node contains a value plus a `next` pointer to the following node. The head is the first node; the tail is the last node, whose next is empty or null. Without index arithmetic, reaching the fifth node means following four next pointers.",
                    "In-place means rearranging existing nodes without building a second list. Reversal tracks `prev`, `curr`, and `next`: save curr's successor before redirecting curr back to prev, then advance both pointers. Saving `next` is essential because overwriting curr's link would otherwise lose the rest of the chain.",
                    "A cycle occurs when following next pointers revisits a node instead of ending. Floyd's tortoise and hare move slow by one edge and fast by two. On a finite path fast reaches the end; inside a cycle fast gains one edge per step on slow and must eventually land on it.",
                    "An LRU cache evicts the least recently used item when capacity is full. MRU means most recently used. A hash map gives fast key-to-value lookup, while an ordered linked list tracks recency. A hit moves the node to the MRU head; a miss inserts there, and overflow removes the LRU tail.",
                    "Worked reversal: `[1 -> 2 -> 3]`. Start prev = empty, curr = 1. Save next = 2, point 1 to empty, advance. Save next = 3, point 2 to 1, advance. Point 3 to 2 and finish with head 3 chains `[3 -> 2 -> 1]`. No values were copied; only links changed.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: pointers encode traversal order",
                    body: "An array encodes order in addresses; a linked list encodes order in explicit next fields. That freedom allows constant-time relinking after a node is found, but searching from the head remains linear.",
                }),
                snippets: &[],
            },
            DocSection {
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
            },
            DocSection {
                id: "beginner-linked-list-checkpoint",
                heading: "Beginner checkpoint: draw the three pointers before changing a link",
                paragraphs: &[
                    "Every in-place list operation should name the node before the change, the node being changed, and the successor that would be lost. Draw those three roles first. If a step overwrites `curr.next`, ask whether `next` was saved. If a node is removed, ask whether both neighbors were reconnected and whether head changed.",
                    "Worked LRU trace with capacity 2: put A, put B, order MRU-to-LRU is B, A. Get A moves A to the head, giving A, B. Put C evicts tail B, giving C, A. A hash map alone cannot find B for eviction in constant time; the list alone cannot find A by key quickly. The pair supplies both operations.",
                    "Cycle meeting proof: once both pointers are inside a cycle of length `m`, fast gains exactly one position per step relative to slow. It cannot jump over slow forever; the relative distance cycles modulo `m` and reaches zero. Outside a cycle, fast reaches the end first, proving acyclicity.",
                    "The visualization uses indexes into a node arena rather than raw pointers. An arena is one vector storing all node records; an index acts like a safe pointer. This keeps the algorithm inspectable and avoids unsafe memory operations while preserving the same next-link reasoning.",
                    "Self-check: reversing `[1, 2]` starts prev empty and curr at 1. After saving next = 2 and pointing 1 to empty, which value is head? Not yet 2 until curr advances and 2 points back; at the temporary midpoint the processed reversed prefix is `[1]`, and the unprocessed suffix begins at 2. Naming both parts prevents premature head updates.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "One operation, one invariant",
                    body: "For reversal the invariant is processed prefix reversed plus untouched suffix. For LRU it is map and list contain the same keys in recency order. State the invariant, then make each pointer update preserve it.",
                }),
                snippets: &[],
            },
        ],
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
        sections: &[
            DocSection {
                id: "beginner-trie-vocabulary",
                heading: "Start here: follow characters, not whole words",
                paragraphs: &[
                    "A trie, pronounced 'try,' is a rooted tree where each edge is labeled with one character. The root represents the empty prefix. Following edges for `c`, `a`, `r` reaches the node for prefix `car`. A terminal flag, here `is_end`, marks whether that prefix is also a complete stored word.",
                    "A prefix is an initial piece of a word. Every complete word is its own prefix, but not every prefix is a complete word. That distinction is the entire difference between Search and StartsWith: Search requires the terminal flag; StartsWith only requires that the path exists.",
                    "Insertion walks or creates one node per character and marks the final node terminal. Search walks existing edges and fails as soon as one is missing. If the query length is `L`, both operations take `O(L)` steps, independent of how many words are stored. Memory can be large, however, because shared prefixes save nodes while unique suffixes still need their own paths.",
                    "Worked dictionary `cat`, `car`, `card`: all share `ca`. At the node after `car`, one branch continues with `d` for `card`, while the terminal flag records that `car` itself is a word. Searching `car` succeeds; searching `ca` as a complete word fails unless `ca` was inserted, but StartsWith for `ca` succeeds.",
                    "Beginner trap: reaching a node is not proof a word exists. A node can exist merely as an internal prefix for a longer word. Always check the operation's acceptance condition at the final node.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: sharing prefixes trades space for query certainty",
                    body: "A sorted list or hash set stores whole words independently. A trie stores shared beginnings once. It shines when many queries ask about prefixes, spellings, or autocomplete paths.",
                }),
                snippets: &[],
            },
            DocSection {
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
            },
            DocSection {
                id: "beginner-trie-checkpoint",
                heading: "Beginner checkpoint: three operations, one walk",
                paragraphs: &[
                    "Insert, Search, and StartsWith share a character walk. Insert creates missing child edges; the two queries never create nodes. All three stop early on a missing edge during queries. This shared walk is why one visualization can compare acceptance rules without changing the underlying tree shape.",
                    "Worked query set on `car`, `card`, and `cat`: Search `car` follows `c-a-r` and sees terminal true. Search `ca` follows `c-a` but terminal is false. StartsWith `ca` follows the same path and accepts. Search `can` follows `c-a` then fails because there is no `n` edge.",
                    "Alphabet size affects node storage. An array of 26 child slots per node is fast for lowercase English but wasteful for sparse alphabets. A hash map stores only present children and saves memory, at the cost of hash computation per character. The algorithm's logical walk is unchanged.",
                    "Deletion is harder than insertion because removing a word must clear its terminal flag and optionally prune nodes no longer used by other words. Simply deleting the final node could break longer words sharing its prefix.",
                    "Self-check: after inserting `app` and starting to insert `apple`, which nodes already exist? The root-to-`app` path exists and its terminal flag is already true; insertion continues creating `l` and `e`, then marks the new final node. Shared prefixes are reused, not duplicated.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "Separate path existence from word acceptance",
                    body: "Name two booleans: `matched` for path existence and `is_end` for complete-word status. StartsWith uses the first; Search uses both. Keeping them separate prevents the most common trie error.",
                }),
                snippets: &[],
            },
        ],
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
        sections: &[
            DocSection {
                id: "beginner-prefix-sum-vocabulary",
                heading: "Start here: prefix sums turn subarray sums into subtraction",
                paragraphs: &[
                    "A prefix sum `P[i]` is the sum of the first `i` elements, with `P[0] = 0` for the empty prefix. For a subarray from inclusive index `l` to inclusive index `r`, its sum is `P[r + 1] - P[l]`. The two cumulative totals cancel every element before `l`, leaving exactly the contiguous block.",
                    "Contiguous means the subarray is one uninterrupted segment. A hash map is a key-to-value table designed for average constant-time lookup and insertion. Here the key is a prefix sum and the value is how many times that prefix has occurred. Counting frequencies matters because several earlier starts can all produce valid subarrays ending at the current position.",
                    "Worked example `[1, 2, 1, 2, 1]` with `k = 3`: prefixes are `0, 1, 3, 4, 6, 7`. At prefix 3, need `3 - 3 = 0`, seen once. At prefix 4, need 1, seen once. At prefix 6, need 3, seen once. At prefix 7, need 4, seen once. The count is 4.",
                    "Order is essential: query how many matching prefixes occurred before inserting the current prefix. Querying after insertion would count the empty subarray ending where it starts. Seeding prefix 0 before the scan handles subarrays that begin at index 0 under the shifted prefix convention used by the code.",
                    "Product Except Self uses products instead of sums. A forward pass stores the product of everything to the left; a reverse pass multiplies by the product of everything to the right. It avoids division, so zeros in the input do not create division-by-zero failures.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::CsConcept,
                    title: "CS Concept: cumulative history as an index",
                    body: "Prefix sums compress every possible left edge into one number per boundary. The hash map then indexes history by the exact value needed to complete a subarray, replacing a nested scan with one lookup.",
                }),
                snippets: &[],
            },
            DocSection {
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
            },
            DocSection {
                id: "beginner-prefix-sum-checkpoint",
                heading: "Beginner checkpoint: query history before recording the present",
                paragraphs: &[
                    "The scan invariant is that `seen` contains only prefix sums for boundaries strictly before the current boundary. That is why the order is update running sum, compute `need = sum - k`, add `seen[need]`, then record the current sum. Swapping the last two steps counts a zero-length answer that the problem did not ask for.",
                    "Negative values do not break the equation. Prefix sums may move down as well as up, but the difference identity still holds. The hash map also does not care whether keys were seen in increasing order; it only needs exact equality with `need`.",
                    "Product Except Self has a similar direction discipline. The left pass stores, for each index, the product of all elements before it. The right pass carries the product of all elements after it. Multiplying the two stored sides gives the answer without division and without a second array of totals.",
                    "Worked product example `[1, 2, 3, 4]`: left products are `[1, 1, 2, 6]`; right products are `[24, 12, 4, 1]`; pairwise multiplication gives `[24, 12, 8, 6]`. Each output excludes exactly its own index.",
                    "Self-check: if `k = 0` and the current prefix equals a previous prefix, what does the frequency count add? It adds every previous occurrence, because the subarray between those equal prefixes sums to 0. Frequencies, not mere presence, are essential.",
                ],
                callout: Some(DocCallout {
                    kind: CalloutKind::DesignChoice,
                    title: "History must lag the present",
                    body: "Many one-pass counting algorithms have the same rhythm: query the past, use it, then record the present. Reversing query and record often creates a subtle off-by-one that only empty or repeated cases expose.",
                }),
                snippets: &[],
            },
        ],
    },
];
