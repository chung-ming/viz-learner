pub mod highlight;
pub mod inline;
mod part1_foundations;
mod part2_core;
mod part3_app;
mod part4_engineering;

use highlight::CodeLang;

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
                "How the repository is organized, how Rust compiles to WebAssembly, and core Rust syntax for data modeling."
            }
            Self::Core => {
                "Generics, traits, lifetimes, geometry math, syntax highlighting, sorting algorithms, and property-based verification."
            }
            Self::App => {
                "Routing, error boundaries, fine-grained reactive signals, browser FFI, interior mutability, and interactive SVG stages."
            }
            Self::Engineering => {
                "Ayu theme tokens, responsive CSS grid, cache-first Service Worker, architectural lints, Playwright E2E, and CI/CD."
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
    use std::collections::HashSet;

    #[test]
    fn study_guide_chapters_are_well_formed() {
        let chapters = all_chapters();
        assert_eq!(chapters.len(), 14);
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
