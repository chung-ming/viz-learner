pub mod glossary;
pub mod highlight;
pub mod inline;
mod part1_foundations;
mod part2_core;
mod part3_app;
mod part4_engineering;

use highlight::CodeLang;

pub use glossary::{TERMS, find_term, find_term_by_label};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudyPart {
    Foundations,
    Core,
    App,
    Engineering,
}

impl StudyPart {
    #[must_use]
    pub const fn roman(self) -> &'static str {
        match self {
            Self::Foundations => "Part I",
            Self::Core => "Part II",
            Self::App => "Part III",
            Self::Engineering => "Part IV",
        }
    }

    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Foundations => "High-Level Architecture & Rust Foundations",
            Self::Core => "Pure-Rust Core Engine (crates/viz-core)",
            Self::App => "WebAssembly & Reactive UI (crates/viz-app)",
            Self::Engineering => "Styling, Offline PWA & Delivery Pipeline",
        }
    }

    #[must_use]
    pub const fn summary(self) -> &'static str {
        match self {
            Self::Foundations => {
                "Start with the physical journey from source files to a browser program, then learn the Rust value types used to describe every topic, chapter, and state."
            }
            Self::Core => {
                "Learn the reusable simulation engine first: snapshots, animation math, geometry, text scanning, sorting, windows, graphs, DP, and property tests that assert rules on thousands of generated cases."
            }
            Self::App => {
                "See how the browser turns those pure simulations into pages: routing, reactive signals that update only dependent elements, keyboard playback, themes, and safe calls into browser APIs."
            }
            Self::Engineering => {
                "Finish with the safety net around the app: theme tokens and responsive layout, offline caching, executable architecture rules, browser tests, and the pipeline that ships only verified builds."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartGroup {
    pub part: StudyPart,
    pub chapters: &'static [DocChapter],
}

pub const PARTS: &[PartGroup] = &[
    PartGroup {
        part: StudyPart::Foundations,
        chapters: part1_foundations::CHAPTERS,
    },
    PartGroup {
        part: StudyPart::Core,
        chapters: part2_core::CHAPTERS,
    },
    PartGroup {
        part: StudyPart::App,
        chapters: part3_app::CHAPTERS,
    },
    PartGroup {
        part: StudyPart::Engineering,
        chapters: part4_engineering::CHAPTERS,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalloutKind {
    CsConcept,
    DesignChoice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocCallout {
    pub kind: CalloutKind,
    pub title: &'static str,
    pub body: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RustConcept {
    pub term: &'static str,
    pub meaning: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineNote {
    pub lines: &'static str,
    pub note: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeSnippet {
    pub label: &'static str,
    pub lang: CodeLang,
    pub code: &'static str,
    pub focus_lines: &'static [usize],
    pub annotations: &'static [LineNote],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocSection {
    pub id: &'static str,
    pub heading: &'static str,
    pub paragraphs: &'static [&'static str],
    pub callout: Option<DocCallout>,
    pub snippets: &'static [CodeSnippet],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocChapter {
    pub part: StudyPart,
    pub slug: &'static str,
    pub number: &'static str,
    pub short_title: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub files: &'static [&'static str],
    pub cs_tags: &'static [&'static str],
    pub rust_concepts: &'static [RustConcept],
    pub sections: &'static [DocSection],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveLink {
    pub label: &'static str,
    pub href: &'static str,
}

const SORTING_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Insertion on Nearly Sorted",
        href: "/topics/sorting?algo=insertion&preset=nearly-sorted",
    },
    LiveLink {
        label: "Bubble vs. Merge Race",
        href: "/topics/sorting?algo=bubble&algo2=merge&race=1&preset=reversed",
    },
    LiveLink {
        label: "Quick Sort with Duplicates",
        href: "/topics/sorting?algo=quick&custom=9,1,5,5,2,8,5,3",
    },
];

const ROUTING_LIVE_LINKS: &[LiveLink] = &[LiveLink {
    label: "Open URL-Synced Sorting State",
    href: "/topics/sorting?algo=merge&preset=reversed&n=12&step=10",
}];

const SORTING_UI_LIVE_LINKS: &[LiveLink] = &[LiveLink {
    label: "Watch Bubble vs. Quick Race",
    href: "/topics/sorting?algo=bubble&algo2=quick&race=1&preset=random&n=12",
}];

const TWO_POINTERS_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Minimum Window Substring",
        href: "/topics/two-pointers?algo=min-window",
    },
    LiveLink {
        label: "Trapping Rain Water",
        href: "/topics/two-pointers?algo=trap-rain",
    },
];

const GRAPHS_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Dijkstra Network Delay",
        href: "/topics/graphs-trees?algo=network-delay",
    },
    LiveLink {
        label: "Union-Find Cycle",
        href: "/topics/graphs-trees?algo=union-find",
    },
];

const DP_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Knapsack Table",
        href: "/topics/dynamic-programming?algo=knapsack",
    },
    LiveLink {
        label: "Memoized Coin Change",
        href: "/topics/dynamic-programming?algo=coin-change-top-down",
    },
];

const BINARY_SEARCH_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Lower Bound",
        href: "/topics/binary-search?algo=lower-bound",
    },
    LiveLink {
        label: "Search on the Answer",
        href: "/topics/binary-search?algo=answer-space",
    },
];

const HEAPS_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Top-K Largest",
        href: "/topics/heaps?algo=top-k",
    },
    LiveLink {
        label: "Merge k Sorted Lists",
        href: "/topics/heaps?algo=merge-k",
    },
];

const MONOTONIC_STACK_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Daily Temperatures",
        href: "/topics/monotonic-stack?algo=daily-temps",
    },
    LiveLink {
        label: "Largest Rectangle",
        href: "/topics/monotonic-stack?algo=histogram",
    },
];

const BACKTRACKING_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Subsets",
        href: "/topics/backtracking?algo=subsets",
    },
    LiveLink {
        label: "Combination Sum",
        href: "/topics/backtracking?algo=combination-sum",
    },
];

const INTERVALS_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Merge Intervals",
        href: "/topics/intervals?algo=merge",
    },
    LiveLink {
        label: "Meeting Rooms II",
        href: "/topics/intervals?algo=meeting-rooms",
    },
];

const LINKED_LISTS_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Floyd's Cycle Detection",
        href: "/topics/linked-lists?algo=cycle",
    },
    LiveLink {
        label: "LRU Cache",
        href: "/topics/linked-lists?algo=lru",
    },
];

const TRIE_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Word Search",
        href: "/topics/trie?algo=search",
    },
    LiveLink {
        label: "Prefix Match",
        href: "/topics/trie?algo=starts-with",
    },
];

const PREFIX_SUMS_LIVE_LINKS: &[LiveLink] = &[
    LiveLink {
        label: "Subarray Sum Equals K",
        href: "/topics/prefix-sums?algo=subarray-sum-k",
    },
    LiveLink {
        label: "Product Except Self",
        href: "/topics/prefix-sums?algo=product-except-self",
    },
];

#[must_use]
pub fn chapter_live_links(slug: &str) -> &'static [LiveLink] {
    match slug {
        "sorting-algorithms" => SORTING_LIVE_LINKS,
        "routing-errors" => ROUTING_LIVE_LINKS,
        "sorting-ui" => SORTING_UI_LIVE_LINKS,
        "two-pointers-window" => TWO_POINTERS_LIVE_LINKS,
        "graphs-trees-traversal" => GRAPHS_LIVE_LINKS,
        "dynamic-programming-tables" => DP_LIVE_LINKS,
        "binary-search-answer" => BINARY_SEARCH_LIVE_LINKS,
        "heaps-priority-queues" => HEAPS_LIVE_LINKS,
        "monotonic-stack-patterns" => MONOTONIC_STACK_LIVE_LINKS,
        "backtracking-trees" => BACKTRACKING_LIVE_LINKS,
        "intervals-greedy" => INTERVALS_LIVE_LINKS,
        "linked-lists-lru" => LINKED_LISTS_LIVE_LINKS,
        "trie-prefix-tree" => TRIE_LIVE_LINKS,
        "prefix-sums-subarrays" => PREFIX_SUMS_LIVE_LINKS,
        _ => &[],
    }
}

#[must_use]
pub fn chapter_matches_query(chapter: &DocChapter, query: &str) -> bool {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return true;
    }

    trimmed.split_whitespace().all(|raw_term| {
        let term = raw_term.to_lowercase();
        contains_ci(chapter.title, &term)
            || contains_ci(chapter.short_title, &term)
            || contains_ci(chapter.subtitle, &term)
            || contains_ci(chapter.slug, &term)
            || contains_ci(chapter.number, &term)
            || chapter.files.iter().any(|f| contains_ci(f, &term))
            || chapter.cs_tags.iter().any(|t| contains_ci(t, &term))
            || chapter
                .rust_concepts
                .iter()
                .any(|c| contains_ci(c.term, &term) || contains_ci(c.meaning, &term))
            || chapter
                .sections
                .iter()
                .any(|s| contains_ci(s.heading, &term))
    })
}

fn contains_ci(haystack: &str, needle_lower: &str) -> bool {
    haystack.to_lowercase().contains(needle_lower)
}

#[must_use]
pub fn all_chapters() -> Vec<&'static DocChapter> {
    PARTS
        .iter()
        .flat_map(|group| group.chapters.iter())
        .collect()
}

#[must_use]
pub fn find_chapter(slug: &str) -> Option<&'static DocChapter> {
    PARTS
        .iter()
        .flat_map(|group| group.chapters.iter())
        .find(|ch| ch.slug == slug)
}

#[must_use]
pub fn chapter_neighbors(slug: &str) -> (Option<&'static DocChapter>, Option<&'static DocChapter>) {
    let list = all_chapters();
    let Some(idx) = list.iter().position(|ch| ch.slug == slug) else {
        return (None, None);
    };
    let prev = idx.checked_sub(1).and_then(|i| list.get(i).copied());
    let next = list.get(idx + 1).copied();
    (prev, next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::collections::HashSet;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        #[test]
        fn proptest_chapter_search_never_panics(query in ".*") {
            for chapter in all_chapters() {
                let _ = chapter_matches_query(chapter, &query);
            }
        }
    }

    #[test]
    fn chapter_search_matches_titles_files_and_concepts() {
        let chapters = all_chapters();
        assert_eq!(
            chapters
                .iter()
                .filter(|ch| chapter_matches_query(ch, ""))
                .count(),
            25
        );
        assert_eq!(
            chapters
                .iter()
                .filter(|ch| chapter_matches_query(ch, "   "))
                .count(),
            25
        );
        for query in ["Rc", "proptest", "CSP", "player.rs"] {
            assert!(
                chapters.iter().any(|ch| chapter_matches_query(ch, query)),
                "expected at least one chapter matching '{query}'"
            );
        }
        assert!(
            !chapters
                .iter()
                .any(|ch| chapter_matches_query(ch, "zzzz-no-such-term"))
        );
    }

    #[test]
    fn live_links_point_to_topic_routes() {
        for chapter in all_chapters() {
            for link in chapter_live_links(chapter.slug) {
                assert!(!link.label.is_empty());
                assert!(
                    link.href.starts_with("/topics/"),
                    "live link '{}' should start with /topics/",
                    link.href
                );
            }
        }
        assert!(!chapter_live_links("sorting-algorithms").is_empty());
        assert!(!chapter_live_links("routing-errors").is_empty());
        assert!(!chapter_live_links("sorting-ui").is_empty());
        assert!(!chapter_live_links("two-pointers-window").is_empty());
        assert!(!chapter_live_links("graphs-trees-traversal").is_empty());
        assert!(!chapter_live_links("dynamic-programming-tables").is_empty());
        assert!(!chapter_live_links("binary-search-answer").is_empty());
        assert!(!chapter_live_links("heaps-priority-queues").is_empty());
        assert!(!chapter_live_links("monotonic-stack-patterns").is_empty());
        assert!(!chapter_live_links("backtracking-trees").is_empty());
        assert!(!chapter_live_links("intervals-greedy").is_empty());
        assert!(!chapter_live_links("linked-lists-lru").is_empty());
        assert!(!chapter_live_links("trie-prefix-tree").is_empty());
        assert!(!chapter_live_links("prefix-sums-subarrays").is_empty());
    }

    #[test]
    fn glossary_terms_are_unique_and_anchored() {
        assert!(!TERMS.is_empty());
        let mut ids = HashSet::new();
        let mut labels = HashSet::new();
        let mut alias_labels = HashSet::new();
        for term in TERMS {
            assert!(ids.insert(term.id), "duplicate glossary id {}", term.id);
            assert!(
                labels.insert(term.term.to_lowercase()),
                "duplicate glossary label {}",
                term.term
            );
            assert!(!term.definition.trim().is_empty());
            assert!(
                find_chapter(term.chapter_slug).is_some(),
                "glossary {} has unknown chapter {}",
                term.id,
                term.chapter_slug
            );
            if let Some(chapter) = find_chapter(term.chapter_slug) {
                assert!(
                    chapter
                        .sections
                        .iter()
                        .any(|section| section.id == term.section_id),
                    "glossary {} points at missing section {}",
                    term.id,
                    term.section_id
                );
            }
            for prerequisite in term.prerequisites {
                assert!(
                    find_term(prerequisite).is_some(),
                    "glossary {} has unknown prerequisite {}",
                    term.id,
                    prerequisite
                );
            }
            for alias in term.aliases {
                assert_ne!(*alias, term.term);
                assert!(
                    alias_labels.insert(alias.to_lowercase()),
                    "duplicate glossary alias {alias}"
                );
            }
        }
        assert!(find_term_by_label("WASM").is_some());
        assert!(find_term_by_label("RwSignal").is_some());
    }

    #[test]
    fn study_guide_chapters_are_well_formed() {
        let chapters = all_chapters();
        assert_eq!(chapters.len(), 25);
        let mut slugs = HashSet::new();

        for (idx, chapter) in chapters.iter().enumerate() {
            assert!(
                slugs.insert(chapter.slug),
                "duplicate chapter slug: {}",
                chapter.slug
            );
            assert_eq!(chapter.number, format!("{:02}", idx + 1));
            assert!(!chapter.files.is_empty(), "{} missing files", chapter.slug);
            assert!(
                !chapter.sections.is_empty(),
                "{} missing sections",
                chapter.slug
            );

            let mut sec_ids = HashSet::new();
            for section in chapter.sections {
                assert!(
                    sec_ids.insert(section.id),
                    "duplicate section id '{}' in {}",
                    section.id,
                    chapter.slug
                );
                assert!(!section.heading.is_empty());
                assert!(!section.paragraphs.is_empty());
                for snippet in section.snippets {
                    let line_count = snippet.code.split('\n').count();
                    assert!(
                        !snippet.label.is_empty() && !snippet.code.is_empty(),
                        "empty snippet in {}",
                        chapter.slug
                    );
                    for &ln in snippet.focus_lines {
                        assert!(
                            ln >= 1 && ln <= line_count,
                            "focus line {ln} out of bounds (1..={line_count}) in {} / {}",
                            chapter.slug,
                            snippet.label
                        );
                    }
                }
            }
        }
    }
}
