pub mod backtracking;
pub mod binary_search;
pub mod dynamic_programming;
pub mod graphs;
pub mod heaps;
pub mod intervals;
pub mod linked_lists;
pub mod monotonic_stack;
pub mod prefix_sums;
pub mod sorting;
pub mod trie;
pub mod two_pointers;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopicCategory {
    All,
    Dsa,
    Systems,
    Security,
    Web3,
    Architecture,
}

impl TopicCategory {
    pub const FILTERS: &'static [Self] = &[
        Self::All,
        Self::Dsa,
        Self::Systems,
        Self::Security,
        Self::Web3,
        Self::Architecture,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Dsa => "DSA",
            Self::Systems => "Systems",
            Self::Security => "Security",
            Self::Web3 => "Web3",
            Self::Architecture => "Architecture",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopicStatus {
    Live,
    Planned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopicMeta {
    pub slug: &'static str,
    pub title: &'static str,
    pub category: TopicCategory,
    pub summary: &'static str,
    pub status: TopicStatus,
    pub route: &'static str,
}

pub const TOPICS: &[TopicMeta] = &[
    TopicMeta {
        slug: "sorting",
        title: "Sorting",
        category: TopicCategory::Dsa,
        summary: "Bubble, Insertion, Selection, Merge, and Quick Sort.",
        status: TopicStatus::Live,
        route: "/topics/sorting",
    },
    TopicMeta {
        slug: "two-pointers",
        title: "Two Pointers & Sliding Window",
        category: TopicCategory::Dsa,
        summary: "Fixed and variable windows, opposite-end pointers, frequency maps, and fast/slow scans.",
        status: TopicStatus::Live,
        route: "/topics/two-pointers",
    },
    TopicMeta {
        slug: "graphs-trees",
        title: "Graphs & Trees",
        category: TopicCategory::Dsa,
        summary: "BFS, DFS, topological sort, Dijkstra, LCA backtracking, and Union-Find frontier views.",
        status: TopicStatus::Live,
        route: "/topics/graphs-trees",
    },
    TopicMeta {
        slug: "dynamic-programming",
        title: "Dynamic Programming",
        category: TopicCategory::Dsa,
        summary: "1D and 2D DP tables for Coin Change, LIS, LCS, Edit Distance, Partition, and Knapsack.",
        status: TopicStatus::Live,
        route: "/topics/dynamic-programming",
    },
    TopicMeta {
        slug: "binary-search",
        title: "Binary Search",
        category: TopicCategory::Dsa,
        summary: "Classic search, lower bound, rotated arrays, and binary search on the answer.",
        status: TopicStatus::Live,
        route: "/topics/binary-search",
    },
    TopicMeta {
        slug: "heaps",
        title: "Heaps & Priority Queues",
        category: TopicCategory::Dsa,
        summary: "Min-heap push/pop duality, Top-K selection, and merging k sorted lists.",
        status: TopicStatus::Live,
        route: "/topics/heaps",
    },
    TopicMeta {
        slug: "monotonic-stack",
        title: "Monotonic Stack",
        category: TopicCategory::Dsa,
        summary: "Daily Temperatures and Largest Rectangle in Histogram in linear time.",
        status: TopicStatus::Live,
        route: "/topics/monotonic-stack",
    },
    TopicMeta {
        slug: "backtracking",
        title: "Backtracking",
        category: TopicCategory::Dsa,
        summary: "Decision-tree search with choose, recurse, undo, and pruning.",
        status: TopicStatus::Live,
        route: "/topics/backtracking",
    },
    TopicMeta {
        slug: "intervals",
        title: "Intervals & Greedy",
        category: TopicCategory::Dsa,
        summary: "Merge Intervals, Meeting Rooms II sweep-line, and Jump Game.",
        status: TopicStatus::Live,
        route: "/topics/intervals",
    },
    TopicMeta {
        slug: "linked-lists",
        title: "Linked Lists & LRU Cache",
        category: TopicCategory::Dsa,
        summary: "In-place reversal, Floyd's cycle detection, and O(1) LRU eviction.",
        status: TopicStatus::Live,
        route: "/topics/linked-lists",
    },
    TopicMeta {
        slug: "trie",
        title: "Trie (Prefix Tree)",
        category: TopicCategory::Dsa,
        summary: "Insert, exact word search, and prefix matching in O(L) time.",
        status: TopicStatus::Live,
        route: "/topics/trie",
    },
    TopicMeta {
        slug: "prefix-sums",
        title: "Prefix Sums & Subarrays",
        category: TopicCategory::Dsa,
        summary: "Subarray Sum Equals K and Product Except Self in linear time.",
        status: TopicStatus::Live,
        route: "/topics/prefix-sums",
    },
    TopicMeta {
        slug: "pub-sub",
        title: "Pub-Sub Event Bus",
        category: TopicCategory::Systems,
        summary: "Publishers, topic brokers, fan-out delivery, and backpressure.",
        status: TopicStatus::Planned,
        route: "/topics/pub-sub",
    },
    TopicMeta {
        slug: "encryption",
        title: "Hashing & Encryption",
        category: TopicCategory::Security,
        summary: "Avalanche effects, block cipher rounds, and key exchange.",
        status: TopicStatus::Planned,
        route: "/topics/encryption",
    },
    TopicMeta {
        slug: "blockchain",
        title: "Blockchain & Merkle Trees",
        category: TopicCategory::Web3,
        summary: "Merkle proofs, hash chains, and tamper detection.",
        status: TopicStatus::Planned,
        route: "/topics/blockchain",
    },
    TopicMeta {
        slug: "ci-cd",
        title: "CI/CD Pipeline",
        category: TopicCategory::Architecture,
        summary: "Static analysis, test gates, artifact builds, and deployment.",
        status: TopicStatus::Planned,
        route: "/topics/ci-cd",
    },
];

/// Parses comma- or whitespace-separated integers for custom visualizer inputs.
pub fn parse_i32_list(
    input: &str,
    min_len: usize,
    max_len: usize,
) -> Result<Vec<i32>, &'static str> {
    let mut values = Vec::new();
    for raw in input.split(|c: char| c == ',' || c.is_whitespace()) {
        if raw.is_empty() {
            continue;
        }
        let parsed = raw
            .parse::<i32>()
            .map_err(|_| "Enter integers separated by commas or spaces.")?;
        if !(-999..=999).contains(&parsed) {
            return Err("Values must be between -999 and 999.");
        }
        values.push(parsed);
        if values.len() > max_len {
            return Err("Too many numbers entered.");
        }
    }
    if values.len() < min_len {
        return Err("Enter more numbers.");
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::collections::HashSet;

    proptest! {
        #[test]
        fn proptest_parse_i32_list_never_panics(raw in ".*") {
            if let Ok(vals) = parse_i32_list(&raw, 1, 16) {
                prop_assert!((1..=16).contains(&vals.len()));
                prop_assert!(vals.iter().all(|v| (-999..=999).contains(v)));
            }
        }
    }

    #[test]
    fn topic_registry_is_consistent() {
        let mut slugs = HashSet::new();
        let mut routes = HashSet::new();
        let mut seen_planned = false;
        for topic in TOPICS {
            if topic.status == TopicStatus::Planned {
                seen_planned = true;
            } else {
                assert!(
                    !seen_planned,
                    "live topic '{}' must appear before planned topics",
                    topic.slug
                );
            }
            assert!(!topic.slug.is_empty());
            assert!(!topic.title.is_empty());
            assert!(!topic.summary.is_empty());
            assert!(slugs.insert(topic.slug), "duplicate slug {}", topic.slug);
            assert!(
                routes.insert(topic.route),
                "duplicate route {}",
                topic.route
            );
            assert_eq!(topic.route, format!("/topics/{}", topic.slug));
        }
    }
}
