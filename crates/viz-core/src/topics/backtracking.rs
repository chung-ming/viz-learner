use crate::engine::graph::{GraphEdge, GraphNode, GraphScene, NodeTone};
use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BacktrackingAlgorithm {
    Subsets,
    Permutations,
    CombinationSum,
}

impl BacktrackingAlgorithm {
    pub const ALL: &'static [Self] = &[Self::Subsets, Self::Permutations, Self::CombinationSum];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Subsets => "Subsets (Power Set)",
            Self::Permutations => "Permutations",
            Self::CombinationSum => "Combination Sum",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::Subsets => "Subsets",
            Self::Permutations => "Permutations",
            Self::CombinationSum => "Comb Sum",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Subsets => "subsets",
            Self::Permutations => "permutations",
            Self::CombinationSum => "combination-sum",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "subsets" => Some(Self::Subsets),
            "permutations" => Some(Self::Permutations),
            "combination-sum" => Some(Self::CombinationSum),
            _ => None,
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        match self {
            Self::Subsets => "O(n · 2ⁿ)",
            Self::Permutations => "O(n · n!)",
            Self::CombinationSum => "O(n^(T/M))",
        }
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        "O(n)"
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::Subsets => {
                "Choose whether to include each element, recurse to the next index, then undo to explore the sibling branch."
            }
            Self::Permutations => {
                "Pick any unused element for the next slot, recurse, and mark it unused again on backtrack."
            }
            Self::CombinationSum => {
                "Reuse candidates while remaining >= 0; prune immediately as soon as remaining drops below zero."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::Subsets => &[
                "fn backtrack(start, path):",
                "  solutions.push(path.clone())",
                "  for i in start..n:",
                "    path.push(nums[i])  // choose",
                "    backtrack(i + 1, path)  // explore",
                "    path.pop()  // undo",
            ],
            Self::Permutations => &[
                "fn backtrack(path, used):",
                "  if path.len() == n: save path; return",
                "  for i in 0..n:",
                "    if used[i]: continue",
                "    mark used[i]; path.push(nums[i])",
                "    backtrack(path, used); undo both",
            ],
            Self::CombinationSum => &[
                "fn backtrack(start, rem, path):",
                "  if rem == 0: save path; return",
                "  if rem < 0: return  // prune",
                "  for i in start..n:",
                "    path.push(c[i])",
                "    backtrack(i, rem - c[i], path); pop()",
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BacktrackingState {
    pub tree: GraphScene,
    pub path: Vec<i32>,
    pub metrics: Vec<(&'static str, String)>,
    pub operations: usize,
    pub result: String,
}

const NODE_IDS: [&str; 12] = [
    "n0", "n1", "n2", "n3", "n4", "n5", "n6", "n7", "n8", "n9", "n10", "n11",
];

const EDGE_IDS: [&str; 11] = [
    "e1", "e2", "e3", "e4", "e5", "e6", "e7", "e8", "e9", "e10", "e11",
];

fn build_path_graph(path: &[i32], tone: NodeTone, status: &str) -> GraphScene {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();

    nodes.push(GraphNode {
        id: NODE_IDS[0],
        label: "root".to_string(),
        sublabel: Some(status.to_string()),
        x: 78.0,
        y: 80.0,
        tone: if path.is_empty() {
            tone
        } else {
            NodeTone::Neutral
        },
    });

    let count = path.len().min(NODE_IDS.len() - 1);
    let step_x = if count > 0 {
        (460.0 / (count as f64)).min(110.0)
    } else {
        110.0
    };

    for (idx, &val) in path.iter().take(count).enumerate() {
        let node_idx = idx + 1;
        let x = 78.0 + step_x * (node_idx as f64);
        let is_leaf = idx + 1 == count;
        if let Some(&id) = NODE_IDS.get(node_idx) {
            nodes.push(GraphNode {
                id,
                label: val.to_string(),
                sublabel: Some(format!("d={node_idx}")),
                x,
                y: 80.0,
                tone: if is_leaf { tone } else { NodeTone::Active },
            });
        }
        if let (Some(&from), Some(&to), Some(&edge_id)) =
            (NODE_IDS.get(idx), NODE_IDS.get(node_idx), EDGE_IDS.get(idx))
        {
            edges.push(GraphEdge {
                id: edge_id,
                from,
                to,
                label: None,
                curve_offset: 0.0,
                active: true,
            });
        }
    }

    GraphScene {
        width: 600.0,
        height: 160.0,
        nodes,
        edges,
        packets: Vec::new(),
    }
}

#[must_use]
pub fn build_backtracking_timeline(algo: BacktrackingAlgorithm) -> Timeline<BacktrackingState> {
    match algo {
        BacktrackingAlgorithm::Subsets => build_subsets_timeline(&[1, 2, 3]),
        BacktrackingAlgorithm::Permutations => build_permutations_timeline(&[1, 2, 3]),
        BacktrackingAlgorithm::CombinationSum => build_combination_sum_timeline(&[2, 3, 6], 6),
    }
}

#[must_use]
pub fn build_subsets_timeline(nums: &[i32]) -> Timeline<BacktrackingState> {
    let mut timeline = Timeline::new();
    let mut path = Vec::new();
    let mut solutions: Vec<Vec<i32>> = Vec::new();
    let mut ops = 0usize;

    fn dfs(
        nums: &[i32],
        start: usize,
        path: &mut Vec<i32>,
        solutions: &mut Vec<Vec<i32>>,
        ops: &mut usize,
        timeline: &mut Timeline<BacktrackingState>,
    ) {
        solutions.push(path.clone());
        *ops += 1;
        timeline.push(
            BacktrackingState {
                tree: build_path_graph(path, NodeTone::Success, "save"),
                path: path.clone(),
                metrics: vec![
                    ("Depth", path.len().to_string()),
                    ("Found", solutions.len().to_string()),
                ],
                operations: *ops,
                result: solutions.len().to_string(),
            },
            "Save",
            format!("Record subset {path:?} (total {}).", solutions.len()),
            Some(1),
        );

        for i in start..nums.len() {
            let val = nums[i];
            path.push(val);
            *ops += 1;
            timeline.push(
                BacktrackingState {
                    tree: build_path_graph(path, NodeTone::Active, "choose"),
                    path: path.clone(),
                    metrics: vec![
                        ("Choose", val.to_string()),
                        ("Found", solutions.len().to_string()),
                    ],
                    operations: *ops,
                    result: solutions.len().to_string(),
                },
                "Choose",
                format!("Push {val} onto path → {path:?}."),
                Some(3),
            );
            dfs(nums, i + 1, path, solutions, ops, timeline);
            path.pop();
            *ops += 1;
            timeline.push(
                BacktrackingState {
                    tree: build_path_graph(path, NodeTone::Warn, "undo"),
                    path: path.clone(),
                    metrics: vec![
                        ("Undo", val.to_string()),
                        ("Found", solutions.len().to_string()),
                    ],
                    operations: *ops,
                    result: solutions.len().to_string(),
                },
                "Undo",
                format!("Pop {val} to backtrack to {path:?}."),
                Some(5),
            );
        }
    }

    dfs(nums, 0, &mut path, &mut solutions, &mut ops, &mut timeline);
    timeline
}

#[must_use]
pub fn build_permutations_timeline(nums: &[i32]) -> Timeline<BacktrackingState> {
    let mut timeline = Timeline::new();
    let mut path = Vec::new();
    let mut used = vec![false; nums.len()];
    let mut solutions: Vec<Vec<i32>> = Vec::new();
    let mut ops = 0usize;

    fn dfs(
        nums: &[i32],
        used: &mut [bool],
        path: &mut Vec<i32>,
        solutions: &mut Vec<Vec<i32>>,
        ops: &mut usize,
        timeline: &mut Timeline<BacktrackingState>,
    ) {
        if path.len() == nums.len() {
            solutions.push(path.clone());
            *ops += 1;
            timeline.push(
                BacktrackingState {
                    tree: build_path_graph(path, NodeTone::Success, "done"),
                    path: path.clone(),
                    metrics: vec![
                        ("Depth", path.len().to_string()),
                        ("Found", solutions.len().to_string()),
                    ],
                    operations: *ops,
                    result: solutions.len().to_string(),
                },
                "Save",
                format!("Record permutation {path:?} (total {}).", solutions.len()),
                Some(1),
            );
            return;
        }

        for i in 0..nums.len() {
            if used[i] {
                continue;
            }
            used[i] = true;
            path.push(nums[i]);
            *ops += 1;
            timeline.push(
                BacktrackingState {
                    tree: build_path_graph(path, NodeTone::Active, "choose"),
                    path: path.clone(),
                    metrics: vec![
                        ("Choose", nums[i].to_string()),
                        ("Found", solutions.len().to_string()),
                    ],
                    operations: *ops,
                    result: solutions.len().to_string(),
                },
                "Choose",
                format!("Pick unused {} → {path:?}.", nums[i]),
                Some(4),
            );
            dfs(nums, used, path, solutions, ops, timeline);
            path.pop();
            used[i] = false;
            *ops += 1;
            timeline.push(
                BacktrackingState {
                    tree: build_path_graph(path, NodeTone::Warn, "undo"),
                    path: path.clone(),
                    metrics: vec![
                        ("Undo", nums[i].to_string()),
                        ("Found", solutions.len().to_string()),
                    ],
                    operations: *ops,
                    result: solutions.len().to_string(),
                },
                "Undo",
                format!("Unmark {} and backtrack to {path:?}.", nums[i]),
                Some(5),
            );
        }
    }

    dfs(
        nums,
        &mut used,
        &mut path,
        &mut solutions,
        &mut ops,
        &mut timeline,
    );
    timeline
}

#[must_use]
pub fn build_combination_sum_timeline(
    candidates: &[i32],
    target: i32,
) -> Timeline<BacktrackingState> {
    let mut timeline = Timeline::new();
    let mut path = Vec::new();
    let mut solutions: Vec<Vec<i32>> = Vec::new();
    let mut ops = 0usize;

    fn dfs(
        candidates: &[i32],
        start: usize,
        rem: i32,
        path: &mut Vec<i32>,
        solutions: &mut Vec<Vec<i32>>,
        ops: &mut usize,
        timeline: &mut Timeline<BacktrackingState>,
    ) {
        if rem == 0 {
            solutions.push(path.clone());
            *ops += 1;
            timeline.push(
                BacktrackingState {
                    tree: build_path_graph(path, NodeTone::Success, "match"),
                    path: path.clone(),
                    metrics: vec![
                        ("Remaining", "0".to_string()),
                        ("Found", solutions.len().to_string()),
                    ],
                    operations: *ops,
                    result: solutions.len().to_string(),
                },
                "Save",
                format!("Exact match {path:?}! Total found: {}.", solutions.len()),
                Some(1),
            );
            return;
        }
        if rem < 0 {
            *ops += 1;
            timeline.push(
                BacktrackingState {
                    tree: build_path_graph(path, NodeTone::Danger, "prune"),
                    path: path.clone(),
                    metrics: vec![
                        ("Remaining", rem.to_string()),
                        ("Found", solutions.len().to_string()),
                    ],
                    operations: *ops,
                    result: solutions.len().to_string(),
                },
                "Prune",
                format!("Remaining {rem} < 0; prune branch {path:?}."),
                Some(2),
            );
            return;
        }

        for i in start..candidates.len() {
            let val = candidates[i];
            if val <= 0 {
                continue;
            }
            path.push(val);
            *ops += 1;
            timeline.push(
                BacktrackingState {
                    tree: build_path_graph(path, NodeTone::Active, "choose"),
                    path: path.clone(),
                    metrics: vec![
                        ("Choose", val.to_string()),
                        ("Remaining", (rem - val).to_string()),
                    ],
                    operations: *ops,
                    result: solutions.len().to_string(),
                },
                "Choose",
                format!("Add {val}; remaining target is {}.", rem - val),
                Some(4),
            );
            dfs(candidates, i, rem - val, path, solutions, ops, timeline);
            path.pop();
        }
    }

    dfs(
        candidates,
        0,
        target,
        &mut path,
        &mut solutions,
        &mut ops,
        &mut timeline,
    );
    timeline
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn representative_backtracking_counts() {
        assert_eq!(
            build_backtracking_timeline(BacktrackingAlgorithm::Subsets)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("8")
        );
        assert_eq!(
            build_backtracking_timeline(BacktrackingAlgorithm::Permutations)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("6")
        );
        assert_eq!(
            build_backtracking_timeline(BacktrackingAlgorithm::CombinationSum)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("3")
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(24))]
        #[test]
        fn proptest_subsets_count_matches_power_of_two(
            nums in prop::collection::vec(0i32..10i32, 0..5)
        ) {
            let expected = (1usize << nums.len()).to_string();
            let tl = build_subsets_timeline(&nums);
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected.as_str())
            );
        }

        #[test]
        fn proptest_permutations_count_matches_factorial(
            len in 0usize..5usize
        ) {
            let nums: Vec<i32> = (1..=(len as i32)).collect();
            let expected: usize = (1..=len).product::<usize>().max(1);
            let expected_str = expected.to_string();
            let tl = build_permutations_timeline(&nums);
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected_str.as_str())
            );
        }

        #[test]
        fn proptest_combination_sum_saves_only_valid_sums(
            target in 1i32..8i32
        ) {
            let tl = build_combination_sum_timeline(&[2, 3, 4], target);
            for frame in tl.frames() {
                if frame.phase == "Save" {
                    let sum: i32 = frame.state.path.iter().sum();
                    prop_assert_eq!(sum, target);
                }
            }
        }
    }
}
