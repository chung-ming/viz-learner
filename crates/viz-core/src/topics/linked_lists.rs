use crate::engine::graph::{GraphEdge, GraphNode, GraphScene, NodeTone};
use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkedListAlgorithm {
    ReverseList,
    CycleDetect,
    LruCache,
}

impl LinkedListAlgorithm {
    pub const ALL: &'static [Self] = &[Self::ReverseList, Self::CycleDetect, Self::LruCache];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ReverseList => "Reverse Linked List",
            Self::CycleDetect => "Floyd's Cycle Detection",
            Self::LruCache => "LRU Cache (HashMap + DLL)",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::ReverseList => "Reverse",
            Self::CycleDetect => "Cycle",
            Self::LruCache => "LRU Cache",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::ReverseList => "reverse",
            Self::CycleDetect => "cycle",
            Self::LruCache => "lru",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "reverse" => Some(Self::ReverseList),
            "cycle" => Some(Self::CycleDetect),
            "lru" => Some(Self::LruCache),
            _ => None,
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        match self {
            Self::ReverseList | Self::CycleDetect => "O(n)",
            Self::LruCache => "O(1) / op",
        }
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        match self {
            Self::ReverseList | Self::CycleDetect => "O(1)",
            Self::LruCache => "O(cap)",
        }
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::ReverseList => {
                "Rewire curr.next to prev while saving next first so the remainder of the list is never dropped."
            }
            Self::CycleDetect => {
                "Advance slow by 1 step and fast by 2. If a cycle exists they meet inside it; resetting one pointer finds the entry."
            }
            Self::LruCache => {
                "Most recently used items sit at the head. On overflow, evict the tail in O(1) time."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::ReverseList => &[
                "prev = None; curr = head",
                "while curr is Some:",
                "  next = curr.next",
                "  curr.next = prev",
                "  prev = curr; curr = next",
                "return prev",
            ],
            Self::CycleDetect => &[
                "slow = head; fast = head",
                "while fast and fast.next:",
                "  slow = slow.next; fast = fast.next.next",
                "  if slow == fast: break  // meeting point",
                "p = head",
                "while p != slow: advance both  // entry",
            ],
            Self::LruCache => &[
                "get(k): move k to head; return val",
                "put(k, v):",
                "  if k exists: update & move to head",
                "  else:",
                "    if len == cap: evict tail",
                "    insert (k, v) at head",
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LinkedListState {
    pub graph: GraphScene,
    pub metrics: Vec<(&'static str, String)>,
    pub operations: usize,
    pub result: String,
}

const NODE_IDS: [&str; 8] = ["l0", "l1", "l2", "l3", "l4", "l5", "l6", "l7"];
const EDGE_IDS: [&str; 8] = ["e0", "e1", "e2", "e3", "e4", "e5", "e6", "e7"];

fn build_chain_graph(
    values: &[String],
    tones: &[NodeTone],
    sublabels: &[Option<String>],
    cycle_back_to: Option<usize>,
    reversed_prefix: usize,
) -> GraphScene {
    let n = values.len().min(NODE_IDS.len());
    let mut nodes = Vec::with_capacity(n);
    let mut edges = Vec::new();
    let step_x = if n > 1 {
        (460.0 / ((n - 1) as f64)).min(115.0)
    } else {
        115.0
    };

    for i in 0..n {
        let x = 72.0 + step_x * (i as f64);
        let y = 84.0;
        nodes.push(GraphNode {
            id: NODE_IDS[i],
            label: values[i].clone(),
            sublabel: sublabels.get(i).cloned().unwrap_or(None),
            x,
            y,
            tone: tones.get(i).copied().unwrap_or(NodeTone::Neutral),
        });
        if i + 1 < n {
            if i + 1 < reversed_prefix {
                edges.push(GraphEdge {
                    id: EDGE_IDS[i],
                    from: NODE_IDS[i + 1],
                    to: NODE_IDS[i],
                    label: None,
                    curve_offset: -22.0,
                    active: true,
                });
            } else if i + 1 > reversed_prefix {
                edges.push(GraphEdge {
                    id: EDGE_IDS[i],
                    from: NODE_IDS[i],
                    to: NODE_IDS[i + 1],
                    label: None,
                    curve_offset: 0.0,
                    active: true,
                });
            }
        }
    }

    if let Some(target) = cycle_back_to
        && n > 1
        && target < n
    {
        edges.push(GraphEdge {
            id: EDGE_IDS[n - 1],
            from: NODE_IDS[n - 1],
            to: NODE_IDS[target],
            label: Some("cycle".to_string()),
            curve_offset: 48.0,
            active: true,
        });
    }

    GraphScene {
        width: 600.0,
        height: 184.0,
        nodes,
        edges,
        packets: Vec::new(),
    }
}

#[must_use]
pub fn build_linked_lists_timeline(algo: LinkedListAlgorithm) -> Timeline<LinkedListState> {
    match algo {
        LinkedListAlgorithm::ReverseList => build_reverse_list_timeline(&[1, 2, 3, 4, 5]),
        LinkedListAlgorithm::CycleDetect => build_cycle_detect_timeline(&[3, 2, 0, -4, 7], 1),
        LinkedListAlgorithm::LruCache => build_lru_cache_timeline(
            3,
            &[
                ("put", 1, 10),
                ("put", 2, 20),
                ("put", 3, 30),
                ("get", 1, 0),
                ("put", 4, 40),
            ],
        ),
    }
}

#[must_use]
pub fn build_reverse_list_timeline(values: &[i32]) -> Timeline<LinkedListState> {
    let mut timeline = Timeline::new();
    let mut ops = 0usize;
    let labels: Vec<String> = values.iter().map(i32::to_string).collect();

    for step in 0..=values.len() {
        let tones: Vec<NodeTone> = (0..values.len())
            .map(|i| {
                if i < step {
                    NodeTone::Success
                } else if i == step {
                    NodeTone::Active
                } else {
                    NodeTone::Neutral
                }
            })
            .collect();
        let sublabels: Vec<Option<String>> = (0..values.len())
            .map(|i| {
                if i + 1 == step {
                    Some("prev".to_string())
                } else if i == step {
                    Some("curr".to_string())
                } else {
                    None
                }
            })
            .collect();
        let reversed: Vec<i32> = values.iter().rev().copied().collect();
        let phase = if step == 0 {
            "Initial"
        } else if step == values.len() {
            "Done"
        } else {
            "Rewire"
        };
        let msg = if step < values.len() {
            format!(
                "Rewire node {} to point backward; move prev and curr forward.",
                values[step]
            )
        } else {
            format!("All links reversed: {reversed:?}.")
        };
        if step > 0 {
            ops += 1;
        }
        timeline.push(
            LinkedListState {
                graph: build_chain_graph(&labels, &tones, &sublabels, None, step),
                metrics: vec![
                    ("Reversed Prefix", step.to_string()),
                    ("Output", format!("{reversed:?}")),
                ],
                operations: ops,
                result: format!("{reversed:?}"),
            },
            phase,
            msg,
            Some(if step == values.len() { 5 } else { 3 }),
        );
    }

    timeline
}

#[must_use]
pub fn build_cycle_detect_timeline(values: &[i32], entry: usize) -> Timeline<LinkedListState> {
    let mut timeline = Timeline::new();
    let n = values.len();
    let labels: Vec<String> = values.iter().map(i32::to_string).collect();
    let mut slow = 0usize;
    let mut fast = 0usize;
    let mut ops = 0usize;

    let next_idx = |i: usize| -> usize { if i + 1 < n { i + 1 } else { entry } };

    // Phase 1: tortoise (1 step) and hare (2 steps) meet inside the cycle.
    for _ in 0..(n * 2) {
        if n == 0 {
            break;
        }
        slow = next_idx(slow);
        fast = next_idx(next_idx(fast));
        ops += 1;

        let tones: Vec<NodeTone> = (0..n)
            .map(|i| {
                if i == slow && i == fast {
                    NodeTone::Success
                } else if i == slow {
                    NodeTone::Active
                } else if i == fast {
                    NodeTone::Warn
                } else {
                    NodeTone::Neutral
                }
            })
            .collect();
        let sublabels: Vec<Option<String>> = (0..n)
            .map(|i| match (i == slow, i == fast) {
                (true, true) => Some("S=F".to_string()),
                (true, false) => Some("slow".to_string()),
                (false, true) => Some("fast".to_string()),
                _ => None,
            })
            .collect();

        let met = slow == fast;
        timeline.push(
            LinkedListState {
                graph: build_chain_graph(&labels, &tones, &sublabels, Some(entry), 0),
                metrics: vec![
                    ("slow", slow.to_string()),
                    ("fast", fast.to_string()),
                    ("Phase", "1 (meet)".to_string()),
                ],
                operations: ops,
                result: "Searching".to_string(),
            },
            if met { "Met" } else { "Advance" },
            if met {
                format!("slow and fast met at index {slow}. Reset p to head (0) for Phase 2.")
            } else {
                format!("Moved slow → {slow}, fast → {fast}.")
            },
            Some(if met { 3 } else { 2 }),
        );

        if met {
            break;
        }
    }

    // Phase 2: advance p from head and slow from meeting point 1 step at a time.
    let mut p = 0usize;
    let mut guard = 0usize;
    while n > 0 && p != slow && guard <= n {
        p = next_idx(p);
        slow = next_idx(slow);
        ops += 1;
        guard += 1;

        let found = p == slow;
        let tones: Vec<NodeTone> = (0..n)
            .map(|i| {
                if found && i == p {
                    NodeTone::Success
                } else if i == p {
                    NodeTone::Active
                } else if i == slow {
                    NodeTone::Warn
                } else {
                    NodeTone::Neutral
                }
            })
            .collect();
        let sublabels: Vec<Option<String>> = (0..n)
            .map(|i| match (i == p, i == slow) {
                (true, true) => Some("entry".to_string()),
                (true, false) => Some("p".to_string()),
                (false, true) => Some("slow".to_string()),
                _ => None,
            })
            .collect();

        timeline.push(
            LinkedListState {
                graph: build_chain_graph(&labels, &tones, &sublabels, Some(entry), 0),
                metrics: vec![
                    ("p", p.to_string()),
                    ("slow", slow.to_string()),
                    ("Phase", "2 (entry)".to_string()),
                ],
                operations: ops,
                result: if found {
                    p.to_string()
                } else {
                    "Searching".to_string()
                },
            },
            if found { "Entry" } else { "Find Entry" },
            if found {
                format!("p and slow met at cycle entry index {p}!")
            } else {
                format!("Phase 2: advance p → {p}, slow → {slow}.")
            },
            Some(5),
        );
    }

    if n > 0 && p == slow && guard == 0 {
        let tones: Vec<NodeTone> = (0..n)
            .map(|i| {
                if i == p {
                    NodeTone::Success
                } else {
                    NodeTone::Neutral
                }
            })
            .collect();
        let sublabels: Vec<Option<String>> = (0..n)
            .map(|i| (i == p).then(|| "entry".to_string()))
            .collect();
        timeline.push(
            LinkedListState {
                graph: build_chain_graph(&labels, &tones, &sublabels, Some(entry), 0),
                metrics: vec![
                    ("p", p.to_string()),
                    ("slow", slow.to_string()),
                    ("Entry", p.to_string()),
                ],
                operations: ops,
                result: p.to_string(),
            },
            "Entry",
            format!("p and slow already meet at cycle entry index {p}!"),
            Some(5),
        );
    }

    timeline
}

#[must_use]
pub fn build_lru_cache_timeline(
    capacity: usize,
    actions: &[(&'static str, i32, i32)],
) -> Timeline<LinkedListState> {
    let mut timeline = Timeline::new();
    let mut order: Vec<(i32, i32)> = Vec::new();

    for (idx, &(op, key, val)) in actions.iter().enumerate() {
        let ops = idx + 1;
        let note = if op == "get" {
            if let Some(pos) = order.iter().position(|&(k, _)| k == key) {
                let entry = order.remove(pos);
                order.insert(0, entry);
                format!("get({key}) → {} (moved to MRU head).", entry.1)
            } else {
                format!("get({key}) → miss (-1).")
            }
        } else if let Some(pos) = order.iter().position(|&(k, _)| k == key) {
            order.remove(pos);
            order.insert(0, (key, val));
            format!("put({key}, {val}): updated & moved to head.")
        } else {
            let evicted = if capacity > 0 && order.len() >= capacity {
                order.pop().map(|(k, _)| k)
            } else {
                None
            };
            if capacity > 0 {
                order.insert(0, (key, val));
            }
            match evicted {
                Some(ev) => format!("put({key}, {val}): evicted LRU key {ev}."),
                None => format!("put({key}, {val}): inserted at head."),
            }
        };

        let labels: Vec<String> = order.iter().map(|(k, v)| format!("{k}:{v}")).collect();
        let tones: Vec<NodeTone> = (0..order.len())
            .map(|i| {
                if i == 0 {
                    NodeTone::Success
                } else {
                    NodeTone::Neutral
                }
            })
            .collect();
        let sublabels: Vec<Option<String>> = (0..order.len())
            .map(|i| {
                if i == 0 {
                    Some("MRU".to_string())
                } else if i + 1 == order.len() {
                    Some("LRU".to_string())
                } else {
                    None
                }
            })
            .collect();
        let keys: Vec<i32> = order.iter().map(|&(k, _)| k).collect();

        timeline.push(
            LinkedListState {
                graph: build_chain_graph(&labels, &tones, &sublabels, None, 0),
                metrics: vec![
                    ("Capacity", capacity.to_string()),
                    ("Order", format!("{keys:?}")),
                ],
                operations: ops,
                result: format!("{keys:?}"),
            },
            op,
            note,
            Some(if op == "get" { 0 } else { 5 }),
        );
    }

    timeline
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn reverse_list_flips_edges_as_prefix_grows() {
        let tl = build_reverse_list_timeline(&[1, 2, 3, 4]);
        let Some(mid) = tl.frame(2) else {
            assert!(tl.frame(2).is_some());
            return;
        };
        assert!(
            mid.state
                .graph
                .edges
                .iter()
                .any(|e| e.from == "l1" && e.to == "l0")
        );
        assert!(
            !mid.state
                .graph
                .edges
                .iter()
                .any(|e| (e.from == "l1" && e.to == "l2") || (e.from == "l2" && e.to == "l1"))
        );
        assert!(
            mid.state
                .graph
                .edges
                .iter()
                .any(|e| e.from == "l2" && e.to == "l3")
        );
    }

    #[test]
    fn representative_linked_list_results() {
        assert_eq!(
            build_linked_lists_timeline(LinkedListAlgorithm::ReverseList)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("[5, 4, 3, 2, 1]")
        );
        assert_eq!(
            build_linked_lists_timeline(LinkedListAlgorithm::CycleDetect)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("1")
        );
        assert_eq!(
            build_linked_lists_timeline(LinkedListAlgorithm::LruCache)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("[4, 1, 3]")
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]
        #[test]
        fn proptest_reverse_list_matches_std_rev(
            values in prop::collection::vec(-50i32..50i32, 1..8)
        ) {
            let mut expected = values.clone();
            expected.reverse();
            let tl = build_reverse_list_timeline(&values);
            let exp_str = format!("{expected:?}");
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(exp_str.as_str())
            );
        }

        #[test]
        fn proptest_cycle_detect_finds_entry(
            len in 2usize..7usize,
            entry_raw in 0usize..7usize
        ) {
            let entry = entry_raw % len;
            let values: Vec<i32> = (0..(len as i32)).collect();
            let tl = build_cycle_detect_timeline(&values, entry);
            let exp_str = entry.to_string();
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(exp_str.as_str())
            );
        }
    }
}
