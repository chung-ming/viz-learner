//! Lightweight parser for inline `` `code` `` and `**bold**` spans inside
//! documentation prose, keeping zero raw markdown characters in rendered UI.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineSpan<'a> {
    Plain(&'a str),
    Code(&'a str),
    Strong(&'a str),
}

/// Splits prose into plain text, inline code (`` `...` ``), and bold (`**...**`) spans.
///
/// Unclosed delimiters are preserved as plain text without panicking.
#[must_use]
pub fn parse_inline_spans(input: &str) -> Vec<InlineSpan<'_>> {
    let mut out = Vec::new();
    let mut plain_start = 0usize;
    let mut idx = 0usize;
    let bytes = input.as_bytes();

    while idx < bytes.len() {
        if bytes[idx] == b'`'
            && let Some(rel_end) = input.get(idx + 1..).and_then(|rest| rest.find('`'))
        {
            if plain_start < idx
                && let Some(slice) = input.get(plain_start..idx)
            {
                out.push(InlineSpan::Plain(slice));
            }
            let code_start = idx + 1;
            let code_end = code_start + rel_end;
            if let Some(code) = input.get(code_start..code_end) {
                out.push(InlineSpan::Code(code));
            }
            idx = code_end + 1;
            plain_start = idx;
            continue;
        }

        if bytes[idx] == b'*'
            && idx + 1 < bytes.len()
            && bytes[idx + 1] == b'*'
            && let Some(rel_end) = input.get(idx + 2..).and_then(|rest| rest.find("**"))
        {
            if plain_start < idx
                && let Some(slice) = input.get(plain_start..idx)
            {
                out.push(InlineSpan::Plain(slice));
            }
            let strong_start = idx + 2;
            let strong_end = strong_start + rel_end;
            if let Some(strong) = input.get(strong_start..strong_end) {
                out.push(InlineSpan::Strong(strong));
            }
            idx = strong_end + 2;
            plain_start = idx;
            continue;
        }

        let step = input
            .get(idx..)
            .and_then(|rest| rest.chars().next())
            .map_or(1, char::len_utf8);
        idx += step;
    }

    if plain_start < input.len()
        && let Some(slice) = input.get(plain_start..)
    {
        out.push(InlineSpan::Plain(slice));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::docs::all_chapters;
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        #[test]
        fn proptest_parse_inline_spans_never_panics(input in ".*") {
            let spans = parse_inline_spans(&input);
            if !input.is_empty() {
                prop_assert!(!spans.is_empty());
            }
        }
    }

    #[test]
    fn parses_inline_code_and_strong_spans() {
        let sample = "Use `unsafe` and **network-first** with `.get()`.";
        let spans = parse_inline_spans(sample);
        assert_eq!(
            spans,
            vec![
                InlineSpan::Plain("Use "),
                InlineSpan::Code("unsafe"),
                InlineSpan::Plain(" and "),
                InlineSpan::Strong("network-first"),
                InlineSpan::Plain(" with "),
                InlineSpan::Code(".get()"),
                InlineSpan::Plain("."),
            ]
        );
    }

    #[test]
    fn preserves_unclosed_delimiters_as_plain() {
        assert_eq!(
            parse_inline_spans("single ` tick"),
            vec![InlineSpan::Plain("single ` tick")]
        );
        assert_eq!(
            parse_inline_spans("unclosed **bold"),
            vec![InlineSpan::Plain("unclosed **bold")]
        );
    }

    #[test]
    fn all_chapters_have_no_stray_backticks_in_plain_spans() {
        for ch in all_chapters() {
            for field in [ch.title, ch.subtitle] {
                for span in parse_inline_spans(field) {
                    if let InlineSpan::Plain(s) = span {
                        assert!(
                            !s.contains('`'),
                            "stray backtick in chapter '{}' header: {s}",
                            ch.slug
                        );
                    }
                }
            }
            for concept in ch.rust_concepts {
                for span in parse_inline_spans(concept.meaning) {
                    if let InlineSpan::Plain(s) = span {
                        assert!(
                            !s.contains('`'),
                            "stray backtick in concept '{}' of {}: {s}",
                            concept.term,
                            ch.slug
                        );
                    }
                }
            }
            for sec in ch.sections {
                for span in parse_inline_spans(sec.heading) {
                    if let InlineSpan::Plain(s) = span {
                        assert!(
                            !s.contains('`'),
                            "stray backtick in heading '{}' of {}: {s}",
                            sec.heading,
                            ch.slug
                        );
                    }
                }
                for p in sec.paragraphs {
                    for span in parse_inline_spans(p) {
                        if let InlineSpan::Plain(s) = span {
                            assert!(
                                !s.contains('`'),
                                "stray backtick in paragraph of {}/{}: {s}",
                                ch.slug,
                                sec.id
                            );
                        }
                    }
                }
                if let Some(callout) = sec.callout {
                    for field in [callout.title, callout.body] {
                        for span in parse_inline_spans(field) {
                            if let InlineSpan::Plain(s) = span {
                                assert!(
                                    !s.contains('`'),
                                    "stray backtick in callout of {}/{}: {s}",
                                    ch.slug,
                                    sec.id
                                );
                            }
                        }
                    }
                }
                for snippet in sec.snippets {
                    for note in snippet.annotations {
                        for span in parse_inline_spans(note.note) {
                            if let InlineSpan::Plain(s) = span {
                                assert!(
                                    !s.contains('`'),
                                    "stray backtick in line note {} of {}: {s}",
                                    note.lines,
                                    ch.slug
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
