pub mod sorting;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopicCategory {
    All,
    Dsa,
    LeetCode,
    Systems,
    Security,
    Web3,
    Architecture,
}

impl TopicCategory {
    pub const FILTERS: &'static [Self] = &[
        Self::All,
        Self::Dsa,
        Self::LeetCode,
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
            Self::LeetCode => "LeetCode",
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
        slug: "pub-sub",
        title: "Pub-Sub Event Bus",
        category: TopicCategory::Systems,
        summary: "Publishers, topic brokers, fan-out delivery, and backpressure.",
        status: TopicStatus::Planned,
        route: "/topics/pub-sub",
    },
    TopicMeta {
        slug: "two-pointers",
        title: "Two Pointers & Sliding Window",
        category: TopicCategory::LeetCode,
        summary: "Window expansion, contraction, and pointer invariants.",
        status: TopicStatus::Planned,
        route: "/topics/two-pointers",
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn topic_registry_is_consistent() {
        let mut slugs = HashSet::new();
        let mut routes = HashSet::new();
        for topic in TOPICS {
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
