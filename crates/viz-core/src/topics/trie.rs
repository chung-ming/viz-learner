use crate::engine::graph::{GraphEdge, GraphNode, GraphScene, NodeTone};
use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrieAlgorithm {
    Insert,
    Search,
    StartsWith,
}

impl TrieAlgorithm {
    pub const ALL: &'static [Self] = &[Self::Insert, Self::Search, Self::StartsWith];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Insert => "Trie Insert",
            Self::Search => "Trie Word Search",
            Self::StartsWith => "Trie Prefix Search",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::Insert => "Insert",
            Self::Search => "Search",
            Self::StartsWith => "StartsWith",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Insert => "insert",
            Self::Search => "search",
            Self::StartsWith => "starts-with",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "insert" => Some(Self::Insert),
            "search" => Some(Self::Search),
            "starts-with" => Some(Self::StartsWith),
            _ => None,
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        "O(L)"
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        match self {
            Self::Insert => "O(L)",
            Self::Search | Self::StartsWith => "O(1)",
        }
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::Insert => {
                "Walk character by character from root, creating missing child nodes and marking the final node as a complete word."
            }
            Self::Search => {
                "Follow character edges from root. A word exists only if the path completes and the final node has is_end == true."
            }
            Self::StartsWith => {
                "Follow character edges from root. A prefix matches as soon as every character edge exists, regardless of is_end."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::Insert => &[
                "node = root",
                "for ch in word:",
                "  if ch not in node.children:",
                "    node.children[ch] = new TrieNode()",
                "  node = node.children[ch]",
                "node.is_end = true",
            ],
            Self::Search => &[
                "node = root",
                "for ch in word:",
                "  if ch not in node.children: return false",
                "  node = node.children[ch]",
                "return node.is_end",
            ],
            Self::StartsWith => &[
                "node = root",
                "for ch in prefix:",
                "  if ch not in node.children: return false",
                "  node = node.children[ch]",
                "return true",
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrieState {
    pub graph: GraphScene,
    pub metrics: Vec<(&'static str, String)>,
    pub operations: usize,
    pub result: String,
}

const NODE_IDS: [&str; 12] = [
    "t0", "t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8", "t9", "t10", "t11",
];
const EDGE_IDS: [&str; 11] = [
    "te1", "te2", "te3", "te4", "te5", "te6", "te7", "te8", "te9", "te10", "te11",
];

fn build_word_chain(
    word: &str,
    cursor: usize,
    is_match: Option<bool>,
    mark_end: bool,
    status: &str,
) -> GraphScene {
    let chars: Vec<char> = word.chars().take(NODE_IDS.len() - 1).collect();
    let count = chars.len();
    let step_x = if count > 0 {
        (480.0 / (count as f64)).min(110.0)
    } else {
        110.0
    };

    let mut nodes = Vec::with_capacity(count + 1);
    let mut edges = Vec::new();

    nodes.push(GraphNode {
        id: NODE_IDS[0],
        label: "root".to_string(),
        sublabel: Some(status.to_string()),
        x: 78.0,
        y: 84.0,
        tone: if cursor == 0 {
            NodeTone::Active
        } else {
            NodeTone::Neutral
        },
    });

    for (idx, &ch) in chars.iter().enumerate() {
        let node_idx = idx + 1;
        let x = 78.0 + step_x * (node_idx as f64);
        let is_last = node_idx == count;
        let tone = if node_idx == cursor {
            match is_match {
                Some(true) => NodeTone::Success,
                Some(false) => NodeTone::Danger,
                None => NodeTone::Active,
            }
        } else if node_idx < cursor {
            NodeTone::Success
        } else {
            NodeTone::Neutral
        };
        let sub = if is_last && mark_end {
            Some("end".to_string())
        } else {
            Some(format!("d={node_idx}"))
        };
        nodes.push(GraphNode {
            id: NODE_IDS[node_idx],
            label: ch.to_string(),
            sublabel: sub,
            x,
            y: 84.0,
            tone,
        });
        edges.push(GraphEdge {
            id: EDGE_IDS[idx],
            from: NODE_IDS[idx],
            to: NODE_IDS[node_idx],
            label: None,
            curve_offset: 0.0,
            active: node_idx <= cursor,
        });
    }

    GraphScene {
        width: 640.0,
        height: 168.0,
        nodes,
        edges,
        packets: Vec::new(),
    }
}

#[must_use]
pub fn default_trie_query(algo: TrieAlgorithm) -> &'static str {
    match algo {
        TrieAlgorithm::Insert => "rust",
        TrieAlgorithm::Search => "cat",
        TrieAlgorithm::StartsWith => "ca",
    }
}

#[must_use]
pub fn default_dictionary() -> &'static [&'static str] {
    &["car", "cat", "cart", "dog", "rust", "run"]
}

#[must_use]
pub fn build_trie_timeline(algo: TrieAlgorithm, query: &str) -> Timeline<TrieState> {
    let dict = default_dictionary();
    let clean: String = query
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .take(10)
        .collect();
    let target = if clean.is_empty() {
        default_trie_query(algo).to_string()
    } else {
        clean
    };

    let mut timeline = Timeline::new();
    let mut ops = 0usize;
    let chars: Vec<char> = target.chars().collect();
    let mut matched = true;

    timeline.push(
        TrieState {
            graph: build_word_chain(&target, 0, None, false, "start"),
            metrics: vec![
                ("Query", target.clone()),
                ("Dictionary", dict.len().to_string()),
            ],
            operations: ops,
            result: "Scanning".to_string(),
        },
        "Initial",
        format!("Start at root node for \"{target}\"."),
        Some(0),
    );

    for (idx, &ch) in chars.iter().enumerate() {
        let prefix: String = chars.iter().take(idx + 1).collect();
        ops += 1;

        match algo {
            TrieAlgorithm::Insert => {
                timeline.push(
                    TrieState {
                        graph: build_word_chain(
                            &target,
                            idx + 1,
                            Some(true),
                            idx + 1 == chars.len(),
                            "insert",
                        ),
                        metrics: vec![("Char", ch.to_string()), ("Prefix", prefix.clone())],
                        operations: ops,
                        result: "Inserted".to_string(),
                    },
                    "Step",
                    format!("Ensure edge '{ch}' exists for prefix \"{prefix}\"."),
                    Some(4),
                );
            }
            TrieAlgorithm::Search | TrieAlgorithm::StartsWith => {
                let exists = dict.iter().any(|w| w.starts_with(&prefix));
                if !exists {
                    matched = false;
                }
                timeline.push(
                    TrieState {
                        graph: build_word_chain(
                            &target,
                            idx + 1,
                            Some(exists),
                            dict.contains(&prefix.as_str()),
                            if exists { "match" } else { "miss" },
                        ),
                        metrics: vec![("Char", ch.to_string()), ("Prefix", prefix.clone())],
                        operations: ops,
                        result: if exists {
                            "Searching".to_string()
                        } else {
                            "false".to_string()
                        },
                    },
                    if exists { "Match" } else { "Miss" },
                    if exists {
                        format!("Followed edge '{ch}' → prefix \"{prefix}\" exists.")
                    } else {
                        format!("No outgoing edge '{ch}' from previous node; return false.")
                    },
                    Some(if exists { 3 } else { 2 }),
                );
                if !exists {
                    break;
                }
            }
        }
    }

    let final_ok = match algo {
        TrieAlgorithm::Insert => true,
        TrieAlgorithm::Search => matched && dict.contains(&target.as_str()),
        TrieAlgorithm::StartsWith => matched,
    };
    let final_str = final_ok.to_string();

    timeline.push(
        TrieState {
            graph: build_word_chain(
                &target,
                chars.len(),
                Some(final_ok),
                algo == TrieAlgorithm::Insert || dict.contains(&target.as_str()),
                if final_ok { "ok" } else { "false" },
            ),
            metrics: vec![("Query", target.clone()), ("Result", final_str.clone())],
            operations: ops,
            result: final_str,
        },
        "Done",
        match algo {
            TrieAlgorithm::Insert => {
                format!("Inserted \"{target}\" and marked final node is_end = true.")
            }
            TrieAlgorithm::Search => format!("Word \"{target}\" found: {final_ok}."),
            TrieAlgorithm::StartsWith => format!("Prefix \"{target}\" exists: {final_ok}."),
        },
        Some(match algo {
            TrieAlgorithm::Insert => 5,
            TrieAlgorithm::Search | TrieAlgorithm::StartsWith => 4,
        }),
    );

    timeline
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn representative_trie_results() {
        assert_eq!(
            build_trie_timeline(TrieAlgorithm::Insert, "rust")
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("true")
        );
        assert_eq!(
            build_trie_timeline(TrieAlgorithm::Search, "cat")
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("true")
        );
        assert_eq!(
            build_trie_timeline(TrieAlgorithm::Search, "ca")
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("false")
        );
        assert_eq!(
            build_trie_timeline(TrieAlgorithm::StartsWith, "ca")
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("true")
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(40))]
        #[test]
        fn proptest_trie_matches_reference_dictionary(word in "[a-z]{1,6}") {
            let dict = default_dictionary();
            let search_expected = dict.contains(&word.as_str()).to_string();
            let prefix_expected = dict.iter().any(|w| w.starts_with(&word)).to_string();

            let s_tl = build_trie_timeline(TrieAlgorithm::Search, &word);
            prop_assert_eq!(
                s_tl.frames().last().map(|f| f.state.result.as_str()),
                Some(search_expected.as_str())
            );

            let p_tl = build_trie_timeline(TrieAlgorithm::StartsWith, &word);
            prop_assert_eq!(
                p_tl.frames().last().map(|f| f.state.result.as_str()),
                Some(prefix_expected.as_str())
            );
        }
    }
}
