use crate::engine::graph::{GraphEdge, GraphNode, GraphScene, NodeTone};
use crate::engine::strip::{CellStripScene, CellTone, StripCell, StripPointer};
use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeapAlgorithm {
    MinHeapOps,
    TopK,
    MergeKLists,
}

impl HeapAlgorithm {
    pub const ALL: &'static [Self] = &[Self::MinHeapOps, Self::TopK, Self::MergeKLists];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::MinHeapOps => "Min-Heap Operations",
            Self::TopK => "Top-K Largest (Size-K Min-Heap)",
            Self::MergeKLists => "Merge k Sorted Lists",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::MinHeapOps => "Push / Pop",
            Self::TopK => "Top-K",
            Self::MergeKLists => "Merge k",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::MinHeapOps => "min-heap",
            Self::TopK => "top-k",
            Self::MergeKLists => "merge-k",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "min-heap" => Some(Self::MinHeapOps),
            "top-k" => Some(Self::TopK),
            "merge-k" => Some(Self::MergeKLists),
            _ => None,
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        match self {
            Self::MinHeapOps => "O(log n)",
            Self::TopK => "O(n log k)",
            Self::MergeKLists => "O(N log k)",
        }
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        match self {
            Self::MinHeapOps => "O(n)",
            Self::TopK | Self::MergeKLists => "O(k)",
        }
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::MinHeapOps => {
                "A complete binary tree stored in a flat array: parent(i) = (i - 1) / 2, children = 2i + 1 and 2i + 2."
            }
            Self::TopK => {
                "Keep a min-heap of size k. Whenever size exceeds k, pop the smallest so only the k largest values survive."
            }
            Self::MergeKLists => {
                "Seed a min-heap with each list's head, repeatedly pop the smallest item, and push its successor."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::MinHeapOps => &[
                "push(x): append x; sift_up(last)",
                "while i > 0 and h[i] < h[parent(i)]:",
                "  swap(h[i], h[parent(i)]); i = parent(i)",
                "pop_min(): move last to root; sift_down(0)",
                "pick smaller child c of i",
                "if h[c] < h[i]: swap(h[i], h[c])",
            ],
            Self::TopK => &[
                "min_heap = []",
                "for x in stream:",
                "  min_heap.push(x)",
                "  if min_heap.len() > k:",
                "    min_heap.pop_min()",
                "return sorted(min_heap)",
            ],
            Self::MergeKLists => &[
                "for list in lists: push (list[0], list_id, 0)",
                "output = []",
                "while heap not empty:",
                "  (val, list_id, idx) = heap.pop_min()",
                "  output.push(val)",
                "  if next exists: push next from same list",
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeapState {
    pub tree: GraphScene,
    pub array: CellStripScene,
    pub metrics: Vec<(&'static str, String)>,
    pub operations: usize,
    pub result: String,
}

const NODE_IDS: [&str; 15] = [
    "h0", "h1", "h2", "h3", "h4", "h5", "h6", "h7", "h8", "h9", "h10", "h11", "h12", "h13", "h14",
];

const EDGE_IDS: [&str; 14] = [
    "e1", "e2", "e3", "e4", "e5", "e6", "e7", "e8", "e9", "e10", "e11", "e12", "e13", "e14",
];

const NODE_POSITIONS: [(f64, f64); 15] = [
    (300.0, 38.0),
    (160.0, 102.0),
    (440.0, 102.0),
    (90.0, 168.0),
    (230.0, 168.0),
    (370.0, 168.0),
    (510.0, 168.0),
    (55.0, 224.0),
    (125.0, 224.0),
    (195.0, 224.0),
    (265.0, 224.0),
    (335.0, 224.0),
    (405.0, 224.0),
    (475.0, 224.0),
    (545.0, 224.0),
];

fn build_heap_visuals(
    heap: &[i32],
    active: &[usize],
    swapped: &[usize],
) -> (GraphScene, CellStripScene) {
    let limit = heap.len().min(NODE_IDS.len());
    let mut nodes = Vec::with_capacity(limit);
    let mut edges = Vec::with_capacity(limit.saturating_sub(1));
    let mut cells = Vec::with_capacity(limit);

    for (idx, &val) in heap.iter().take(limit).enumerate() {
        let (x, y) = NODE_POSITIONS.get(idx).copied().unwrap_or((300.0, 120.0));
        let (node_tone, cell_tone) = if swapped.contains(&idx) {
            (NodeTone::Danger, CellTone::Swap)
        } else if active.contains(&idx) {
            (NodeTone::Active, CellTone::Compare)
        } else if idx == 0 {
            (NodeTone::Success, CellTone::Sorted)
        } else {
            (NodeTone::Neutral, CellTone::Default)
        };

        if let Some(&id) = NODE_IDS.get(idx) {
            nodes.push(GraphNode {
                id,
                label: val.to_string(),
                sublabel: Some(format!("[{idx}]")),
                x,
                y,
                tone: node_tone,
            });
        }

        if idx > 0 {
            let parent = (idx - 1) / 2;
            if let (Some(&from), Some(&to), Some(&edge_id)) = (
                NODE_IDS.get(parent),
                NODE_IDS.get(idx),
                EDGE_IDS.get(idx - 1),
            ) {
                edges.push(GraphEdge {
                    id: edge_id,
                    from,
                    to,
                    label: None,
                    curve_offset: 0.0,
                    active: active.contains(&idx) || swapped.contains(&idx),
                });
            }
        }

        cells.push(StripCell {
            index: idx,
            value: val.to_string(),
            tone: cell_tone,
        });
    }

    let pointers = if !heap.is_empty() {
        vec![StripPointer {
            label: "min",
            index: 0,
            tone: CellTone::Sorted,
        }]
    } else {
        Vec::new()
    };

    (
        GraphScene {
            width: 600.0,
            height: 256.0,
            nodes,
            edges,
            packets: Vec::new(),
        },
        CellStripScene {
            cells,
            pointers,
            active_window: None,
        },
    )
}

fn sift_up(heap: &mut [i32], mut idx: usize) -> usize {
    let mut swaps = 0usize;
    while idx > 0 {
        let parent = (idx - 1) / 2;
        if heap.get(idx) < heap.get(parent) {
            heap.swap(idx, parent);
            idx = parent;
            swaps += 1;
        } else {
            break;
        }
    }
    swaps
}

fn sift_down(heap: &mut [i32], mut idx: usize) -> usize {
    let n = heap.len();
    let mut swaps = 0usize;
    loop {
        let left = idx * 2 + 1;
        let right = left + 1;
        let mut smallest = idx;
        if left < n && heap.get(left) < heap.get(smallest) {
            smallest = left;
        }
        if right < n && heap.get(right) < heap.get(smallest) {
            smallest = right;
        }
        if smallest == idx {
            break;
        }
        heap.swap(idx, smallest);
        idx = smallest;
        swaps += 1;
    }
    swaps
}

#[must_use]
pub fn is_valid_min_heap(heap: &[i32]) -> bool {
    for idx in 1..heap.len() {
        let parent = (idx - 1) / 2;
        if let (Some(&child), Some(&par)) = (heap.get(idx), heap.get(parent))
            && child < par
        {
            return false;
        }
    }
    true
}

#[must_use]
pub fn build_heaps_timeline(algo: HeapAlgorithm) -> Timeline<HeapState> {
    match algo {
        HeapAlgorithm::MinHeapOps => build_min_heap_ops_timeline(&[14, 9, 22, 5, 11, 3, 18]),
        HeapAlgorithm::TopK => build_top_k_timeline(&[7, 10, 4, 3, 20, 15, 12], 3),
        HeapAlgorithm::MergeKLists => {
            build_merge_k_timeline(&[vec![1, 4, 7], vec![2, 5, 8], vec![0, 3, 6]])
        }
    }
}

#[must_use]
pub fn build_min_heap_ops_timeline(inserts: &[i32]) -> Timeline<HeapState> {
    let mut timeline = Timeline::new();
    let mut heap: Vec<i32> = Vec::new();
    let mut ops = 0usize;

    let (tree, array) = build_heap_visuals(&heap, &[], &[]);
    timeline.push(
        HeapState {
            tree,
            array,
            metrics: vec![("Heap Size", "0".to_string()), ("Min", "—".to_string())],
            operations: ops,
            result: "[]".to_string(),
        },
        "Initial",
        format!("Insert {inserts:?} into a min-heap, then pop the smallest item."),
        Some(0),
    );

    for &val in inserts {
        heap.push(val);
        let mut idx = heap.len() - 1;
        ops += 1;
        let (tree, array) = build_heap_visuals(&heap, &[idx], &[]);
        timeline.push(
            HeapState {
                tree,
                array,
                metrics: vec![
                    ("Push", val.to_string()),
                    ("Heap Size", heap.len().to_string()),
                ],
                operations: ops,
                result: format!("{heap:?}"),
            },
            "Push",
            format!("Append {val} at index {idx} to preserve complete tree shape."),
            Some(0),
        );

        while idx > 0 {
            let parent = (idx - 1) / 2;
            if heap.get(idx) < heap.get(parent) {
                heap.swap(idx, parent);
                ops += 1;
                let (tree, array) = build_heap_visuals(&heap, &[], &[idx, parent]);
                timeline.push(
                    HeapState {
                        tree,
                        array,
                        metrics: vec![
                            ("Sift Up", format!("[{idx}] ↔ [{parent}]")),
                            ("Min", heap.first().map_or("—".to_string(), i32::to_string)),
                        ],
                        operations: ops,
                        result: format!("{heap:?}"),
                    },
                    "Sift Up",
                    format!("Swap child [{idx}] with larger parent [{parent}]."),
                    Some(2),
                );
                idx = parent;
            } else {
                break;
            }
        }
    }

    if let Some(min_val) = heap.first().copied() {
        let last = heap.pop();
        if let (Some(replacement), Some(root)) = (last, heap.first_mut()) {
            *root = replacement;
        }
        ops += 1;
        let (tree, array) = build_heap_visuals(&heap, &[0], &[]);
        timeline.push(
            HeapState {
                tree,
                array,
                metrics: vec![
                    ("Popped Min", min_val.to_string()),
                    ("Heap Size", heap.len().to_string()),
                ],
                operations: ops,
                result: format!("{heap:?}"),
            },
            "Pop Min",
            format!("Popped minimum {min_val}; moved last element to root [0]."),
            Some(3),
        );

        let mut idx = 0usize;
        loop {
            let left = idx * 2 + 1;
            let right = left + 1;
            let mut smallest = idx;
            if left < heap.len() && heap.get(left) < heap.get(smallest) {
                smallest = left;
            }
            if right < heap.len() && heap.get(right) < heap.get(smallest) {
                smallest = right;
            }
            if smallest == idx {
                break;
            }
            heap.swap(idx, smallest);
            ops += 1;
            let (tree, array) = build_heap_visuals(&heap, &[], &[idx, smallest]);
            timeline.push(
                HeapState {
                    tree,
                    array,
                    metrics: vec![
                        ("Sift Down", format!("[{idx}] ↔ [{smallest}]")),
                        ("Min", heap.first().map_or("—".to_string(), i32::to_string)),
                    ],
                    operations: ops,
                    result: format!("{heap:?}"),
                },
                "Sift Down",
                format!("Swap [{idx}] with smaller child [{smallest}]."),
                Some(5),
            );
            idx = smallest;
        }
    }

    let min_str = heap.first().map_or("—".to_string(), i32::to_string);
    let (tree, array) = build_heap_visuals(&heap, &[], &[]);
    timeline.push(
        HeapState {
            tree,
            array,
            metrics: vec![("Min", min_str.clone()), ("Size", heap.len().to_string())],
            operations: ops,
            result: min_str,
        },
        "Done",
        format!("Heap order restored. Final min-heap: {heap:?}."),
        None,
    );

    timeline
}

#[must_use]
pub fn build_top_k_timeline(values: &[i32], k: usize) -> Timeline<HeapState> {
    let mut timeline = Timeline::new();
    let mut heap: Vec<i32> = Vec::new();
    let mut ops = 0usize;

    let (tree, array) = build_heap_visuals(&heap, &[], &[]);
    timeline.push(
        HeapState {
            tree,
            array,
            metrics: vec![("k", k.to_string()), ("Stream", format!("{values:?}"))],
            operations: ops,
            result: "[]".to_string(),
        },
        "Initial",
        format!("Keep the {k} largest values from {values:?} using a size-{k} min-heap."),
        Some(0),
    );

    for &val in values {
        if k == 0 {
            break;
        }
        heap.push(val);
        let last_idx = heap.len() - 1;
        let swaps = sift_up(&mut heap, last_idx);
        ops += 1 + swaps;
        let (tree, array) = build_heap_visuals(&heap, &[0], &[]);
        timeline.push(
            HeapState {
                tree,
                array,
                metrics: vec![("Push", val.to_string()), ("Size", heap.len().to_string())],
                operations: ops,
                result: format!("{heap:?}"),
            },
            "Push",
            format!("Insert {val} into the min-heap (size {}).", heap.len()),
            Some(2),
        );

        if heap.len() > k {
            let evicted = heap[0];
            if let Some(last) = heap.pop()
                && !heap.is_empty()
            {
                heap[0] = last;
                ops += sift_down(&mut heap, 0);
            }
            ops += 1;
            let (tree, array) = build_heap_visuals(&heap, &[], &[0]);
            timeline.push(
                HeapState {
                    tree,
                    array,
                    metrics: vec![
                        ("Evicted", evicted.to_string()),
                        (
                            "Threshold",
                            heap.first().map_or("—".to_string(), i32::to_string),
                        ),
                    ],
                    operations: ops,
                    result: format!("{heap:?}"),
                },
                "Evict",
                format!("Size exceeded {k}; popped smallest value {evicted}."),
                Some(4),
            );
        }
    }

    let mut top = heap.clone();
    top.sort_unstable();
    let result = format!("{top:?}");
    let (tree, array) = build_heap_visuals(&heap, &[], &[]);
    timeline.push(
        HeapState {
            tree,
            array,
            metrics: vec![("Top-K", result.clone()), ("Ops", ops.to_string())],
            operations: ops,
            result,
        },
        "Done",
        format!("Remaining min-heap contains the {k} largest values: {top:?}."),
        Some(5),
    );

    timeline
}

fn sift_up_tuple(heap: &mut [(i32, usize, usize)], mut idx: usize) -> usize {
    let mut swaps = 0usize;
    while idx > 0 {
        let parent = (idx - 1) / 2;
        if heap[idx].0 < heap[parent].0 {
            heap.swap(idx, parent);
            idx = parent;
            swaps += 1;
        } else {
            break;
        }
    }
    swaps
}

fn sift_down_tuple(heap: &mut [(i32, usize, usize)], mut idx: usize) -> usize {
    let n = heap.len();
    let mut swaps = 0usize;
    loop {
        let left = idx * 2 + 1;
        let right = left + 1;
        let mut smallest = idx;
        if left < n && heap[left].0 < heap[smallest].0 {
            smallest = left;
        }
        if right < n && heap[right].0 < heap[smallest].0 {
            smallest = right;
        }
        if smallest == idx {
            break;
        }
        heap.swap(idx, smallest);
        idx = smallest;
        swaps += 1;
    }
    swaps
}

#[must_use]
pub fn build_merge_k_timeline(lists: &[Vec<i32>]) -> Timeline<HeapState> {
    let mut timeline = Timeline::new();
    let mut heap: Vec<(i32, usize, usize)> = Vec::new();
    let mut output: Vec<i32> = Vec::new();
    let mut ops = 0usize;

    for (list_id, list) in lists.iter().enumerate() {
        if let Some(&val) = list.first() {
            heap.push((val, list_id, 0));
            let last_idx = heap.len() - 1;
            ops += 1 + sift_up_tuple(&mut heap, last_idx);
        }
    }

    let vals: Vec<i32> = heap.iter().map(|e| e.0).collect();
    let (tree, array) = build_heap_visuals(&vals, &[], &[]);
    timeline.push(
        HeapState {
            tree,
            array,
            metrics: vec![
                ("Lists", lists.len().to_string()),
                ("Output", "[]".to_string()),
            ],
            operations: ops,
            result: "[]".to_string(),
        },
        "Initial",
        format!(
            "Seed binary min-heap with the head element of each of the {} sorted lists.",
            lists.len()
        ),
        Some(0),
    );

    while !heap.is_empty() {
        let (val, list_id, idx) = heap[0];
        if let Some(last) = heap.pop()
            && !heap.is_empty()
        {
            heap[0] = last;
            ops += sift_down_tuple(&mut heap, 0);
        }
        output.push(val);
        ops += 1;

        if let Some(next_list) = lists.get(list_id)
            && let Some(&next_val) = next_list.get(idx + 1)
        {
            heap.push((next_val, list_id, idx + 1));
            let last_idx = heap.len() - 1;
            ops += 1 + sift_up_tuple(&mut heap, last_idx);
        }

        let vals: Vec<i32> = heap.iter().map(|e| e.0).collect();
        let (tree, array) = build_heap_visuals(&vals, &[0], &[]);
        timeline.push(
            HeapState {
                tree,
                array,
                metrics: vec![
                    ("Popped", format!("{val} (L{list_id})")),
                    ("Output", format!("{output:?}")),
                ],
                operations: ops,
                result: format!("{output:?}"),
            },
            "Merge",
            format!(
                "Popped {val} from list {list_id}; output length is now {}.",
                output.len()
            ),
            Some(4),
        );
    }

    let result = format!("{output:?}");
    let (tree, array) = build_heap_visuals(&[], &[], &[]);
    timeline.push(
        HeapState {
            tree,
            array,
            metrics: vec![("Merged", result.clone()), ("Ops", ops.to_string())],
            operations: ops,
            result,
        },
        "Done",
        format!("Merged all lists into {output:?}."),
        None,
    );

    timeline
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn representative_heap_timelines_produce_expected_answers() {
        let min_tl = build_heaps_timeline(HeapAlgorithm::MinHeapOps);
        assert_eq!(
            min_tl.frames().last().map(|f| f.state.result.as_str()),
            Some("5")
        );

        let topk_tl = build_heaps_timeline(HeapAlgorithm::TopK);
        assert_eq!(
            topk_tl.frames().last().map(|f| f.state.result.as_str()),
            Some("[12, 15, 20]")
        );

        let merge_tl = build_heaps_timeline(HeapAlgorithm::MergeKLists);
        assert_eq!(
            merge_tl.frames().last().map(|f| f.state.result.as_str()),
            Some("[0, 1, 2, 3, 4, 5, 6, 7, 8]")
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(40))]
        #[test]
        fn proptest_min_heap_preserves_order_invariant(
            values in prop::collection::vec(-50i32..50i32, 1..12)
        ) {
            let mut heap = Vec::new();
            for v in values {
                heap.push(v);
                let last_idx = heap.len() - 1;
                sift_up(&mut heap, last_idx);
                prop_assert!(is_valid_min_heap(&heap));
            }
            if !heap.is_empty() {
                if let Some(last) = heap.pop()
                    && !heap.is_empty()
                {
                    heap[0] = last;
                    sift_down(&mut heap, 0);
                }
                prop_assert!(is_valid_min_heap(&heap));
            }
        }

        #[test]
        fn proptest_top_k_matches_sorted_tail(
            values in prop::collection::vec(-50i32..50i32, 1..12),
            k in 1usize..6usize
        ) {
            let tl = build_top_k_timeline(&values, k);
            let mut sorted = values.clone();
            sorted.sort_unstable();
            let start = sorted.len().saturating_sub(k);
            let expected = format!("{:?}", &sorted[start..]);
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected.as_str())
            );
        }

        #[test]
        fn proptest_merge_k_matches_sorted_flatten(
            raw in prop::collection::vec(prop::collection::vec(-30i32..30i32, 0..5), 1..4)
        ) {
            let lists: Vec<Vec<i32>> = raw
                .into_iter()
                .map(|mut l| {
                    l.sort_unstable();
                    l
                })
                .collect();
            let mut expected: Vec<i32> = lists.iter().flatten().copied().collect();
            expected.sort_unstable();
            let expected_str = format!("{expected:?}");
            let tl = build_merge_k_timeline(&lists);
            for frame in tl.frames() {
                prop_assert!(frame.state.array.validate());
            }
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected_str.as_str())
            );
        }
    }
}
