pub mod chapters;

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
pub struct CodeSnippet {
    pub label: &'static str,
    pub code: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocSection {
    pub heading: &'static str,
    pub paragraphs: &'static [&'static str],
    pub callout: Option<DocCallout>,
    pub snippet: Option<CodeSnippet>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocChapter {
    pub slug: &'static str,
    pub number: &'static str,
    pub short_title: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub cs_tags: &'static [&'static str],
    pub sections: &'static [DocSection],
}

#[must_use]
pub fn find_chapter(slug: &str) -> Option<&'static DocChapter> {
    chapters::CHAPTERS.iter().find(|ch| ch.slug == slug)
}

#[must_use]
pub fn chapter_index(slug: &str) -> Option<usize> {
    chapters::CHAPTERS.iter().position(|ch| ch.slug == slug)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn chapters_are_well_formed() {
        let mut slugs = HashSet::new();
        assert!(!chapters::CHAPTERS.is_empty());
        for (idx, chapter) in chapters::CHAPTERS.iter().enumerate() {
            assert!(slugs.insert(chapter.slug), "duplicate chapter slug");
            assert_eq!(chapter.number, format!("{:02}", idx + 1));
            assert!(!chapter.sections.is_empty());
            for section in chapter.sections {
                assert!(!section.heading.is_empty());
                assert!(!section.paragraphs.is_empty());
            }
        }
    }
}
