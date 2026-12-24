//! Zero-copy lexical tokenizer for editor-style syntax highlighting in `/docs`.
//!
//! Every token borrows directly from the input `&'a str` (no per-token heap allocation).
//! A `proptest!` suite guarantees that concatenating all emitted tokens reproduces the
//! original source string byte-for-byte.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeLang {
    Rust,
    Java,
    Python,
    Toml,
    Bash,
    Js,
    Yaml,
    Css,
}

impl CodeLang {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Java => "Java",
            Self::Python => "Python",
            Self::Toml => "TOML",
            Self::Bash => "Bash",
            Self::Js => "JavaScript",
            Self::Yaml => "YAML",
            Self::Css => "CSS",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Keyword,
    Type,
    Function,
    Macro,
    String,
    Number,
    Comment,
    Lifetime,
    Punctuation,
    Plain,
}

impl TokenKind {
    #[must_use]
    pub const fn css_class(self) -> &'static str {
        match self {
            Self::Keyword => "tok-kw",
            Self::Type => "tok-ty",
            Self::Function => "tok-fn",
            Self::Macro => "tok-mac",
            Self::String => "tok-str",
            Self::Number => "tok-num",
            Self::Comment => "tok-cmt",
            Self::Lifetime => "tok-lt",
            Self::Punctuation => "tok-punct",
            Self::Plain => "tok-plain",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HighlightToken<'a> {
    pub kind: TokenKind,
    pub text: &'a str,
}

#[must_use]
pub fn highlight_lines<'a>(lang: CodeLang, source: &'a str) -> Vec<Vec<HighlightToken<'a>>> {
    source
        .split('\n')
        .map(|line| tokenize_line(lang, line))
        .collect()
}

fn tokenize_line<'a>(lang: CodeLang, line: &'a str) -> Vec<HighlightToken<'a>> {
    match lang {
        CodeLang::Rust => tokenize_rust(line),
        CodeLang::Toml | CodeLang::Yaml => tokenize_config(lang, line),
        CodeLang::Bash | CodeLang::Python => tokenize_bash(line),
        CodeLang::Js | CodeLang::Java => tokenize_js(line),
        CodeLang::Css => tokenize_css(line),
    }
}

fn push_tok<'a>(out: &mut Vec<HighlightToken<'a>>, kind: TokenKind, text: &'a str) {
    if text.is_empty() {
        return;
    }
    out.push(HighlightToken { kind, text });
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_cont(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn scan_quoted(bytes: &[u8], start: usize, quote: u8) -> usize {
    let mut i = start + 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if bytes[i] == quote {
            return i + 1;
        }
        i += 1;
    }
    bytes.len()
}

fn scan_number(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    if bytes[i] == b'0' && i + 1 < bytes.len() && (bytes[i + 1] == b'x' || bytes[i + 1] == b'b') {
        i += 2;
        while i < bytes.len() && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
            i += 1;
        }
        return i;
    }
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
        i += 1;
    }
    if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
        i += 1;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            i += 1;
        }
    }
    while i < bytes.len() && is_ident_cont(bytes[i]) {
        i += 1;
    }
    i
}

fn scan_rust_attr_end(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    let mut depth = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = scan_quoted(bytes, i, b'"');
            continue;
        }
        if bytes[i] == b'[' {
            depth += 1;
        } else if bytes[i] == b']' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return i + 1;
            }
        }
        i += 1;
    }
    bytes.len()
}

fn next_char_len(s: &str, idx: usize) -> usize {
    s.get(idx..)
        .and_then(|rest| rest.chars().next())
        .map_or(1, char::len_utf8)
}

fn tokenize_rust<'a>(line: &'a str) -> Vec<HighlightToken<'a>> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];

        // Line comment (`//` or `///` or `//!`)
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            push_tok(&mut out, TokenKind::Comment, &line[i..]);
            break;
        }

        // Outer/inner attributes (`#[...]` / `#![...]`)
        if b == b'#'
            && i + 1 < bytes.len()
            && (bytes[i + 1] == b'['
                || (bytes[i + 1] == b'!' && i + 2 < bytes.len() && bytes[i + 2] == b'['))
        {
            let end = scan_rust_attr_end(bytes, i);
            push_tok(&mut out, TokenKind::Macro, &line[i..end]);
            i = end;
            continue;
        }

        // Double-quoted string literal
        if b == b'"' {
            let end = scan_quoted(bytes, i, b'"');
            push_tok(&mut out, TokenKind::String, &line[i..end]);
            i = end;
            continue;
        }

        // Lifetime (`'static`, `'a`) vs char literal (`'/'`, `'\n'`)
        if b == b'\'' && i + 1 < bytes.len() {
            if bytes[i + 1] == b'\\' {
                let end = scan_quoted(bytes, i, b'\'');
                push_tok(&mut out, TokenKind::String, &line[i..end]);
                i = end;
                continue;
            }
            if i + 2 < bytes.len() && bytes[i + 2] == b'\'' {
                push_tok(&mut out, TokenKind::String, &line[i..i + 3]);
                i += 3;
                continue;
            }
            if is_ident_start(bytes[i + 1]) {
                let mut end = i + 2;
                while end < bytes.len() && is_ident_cont(bytes[end]) {
                    end += 1;
                }
                push_tok(&mut out, TokenKind::Lifetime, &line[i..end]);
                i = end;
                continue;
            }
        }

        // Numbers
        if b.is_ascii_digit() {
            let end = scan_number(bytes, i);
            push_tok(&mut out, TokenKind::Number, &line[i..end]);
            i = end;
            continue;
        }

        // Identifiers, keywords, types, macros, and function calls
        if is_ident_start(b) {
            let mut end = i + 1;
            while end < bytes.len() && is_ident_cont(bytes[end]) {
                end += 1;
            }
            let word = &line[i..end];
            if end < bytes.len() && bytes[end] == b'!' && word != "if" && word != "while" {
                push_tok(&mut out, TokenKind::Macro, &line[i..end + 1]);
                i = end + 1;
                continue;
            }
            let kind = if is_rust_keyword(word) {
                TokenKind::Keyword
            } else if is_rust_primitive_type(word) || word.as_bytes()[0].is_ascii_uppercase() {
                TokenKind::Type
            } else if end < bytes.len() && bytes[end] == b'(' {
                TokenKind::Function
            } else {
                TokenKind::Plain
            };
            push_tok(&mut out, kind, word);
            i = end;
            continue;
        }

        // Multi-byte UTF-8 or ASCII punctuation/whitespace
        let step = next_char_len(line, i);
        let slice = &line[i..i + step];
        let kind = if b.is_ascii_whitespace() {
            TokenKind::Plain
        } else if is_punct_byte(b) {
            TokenKind::Punctuation
        } else {
            TokenKind::Plain
        };
        push_tok(&mut out, kind, slice);
        i += step;
    }

    out
}

fn tokenize_config<'a>(lang: CodeLang, line: &'a str) -> Vec<HighlightToken<'a>> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let mut seen_eq_or_colon = false;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'#' {
            push_tok(&mut out, TokenKind::Comment, &line[i..]);
            break;
        }
        if b == b'"' || b == b'\'' {
            let end = scan_quoted(bytes, i, b);
            push_tok(&mut out, TokenKind::String, &line[i..end]);
            i = end;
            continue;
        }
        if matches!(lang, CodeLang::Toml) && b == b'[' && !seen_eq_or_colon {
            let mut end = i + 1;
            while end < bytes.len() && bytes[end] != b']' {
                end += 1;
            }
            if end < bytes.len() {
                end += 1;
            }
            push_tok(&mut out, TokenKind::Type, &line[i..end]);
            i = end;
            continue;
        }
        if b.is_ascii_digit() && seen_eq_or_colon {
            let end = scan_number(bytes, i);
            push_tok(&mut out, TokenKind::Number, &line[i..end]);
            i = end;
            continue;
        }
        if is_ident_start(b) || b == b'-' {
            let mut end = i + 1;
            while end < bytes.len() && (is_ident_cont(bytes[end]) || bytes[end] == b'-') {
                end += 1;
            }
            let word = &line[i..end];
            let kind = if word == "true" || word == "false" {
                TokenKind::Keyword
            } else if !seen_eq_or_colon {
                TokenKind::Function
            } else {
                TokenKind::Plain
            };
            push_tok(&mut out, kind, word);
            i = end;
            continue;
        }
        if b == b'=' || b == b':' {
            seen_eq_or_colon = true;
            push_tok(&mut out, TokenKind::Punctuation, &line[i..i + 1]);
            i += 1;
            continue;
        }
        let step = next_char_len(line, i);
        let kind = if b.is_ascii_whitespace() {
            TokenKind::Plain
        } else {
            TokenKind::Punctuation
        };
        push_tok(&mut out, kind, &line[i..i + step]);
        i += step;
    }

    out
}

fn tokenize_bash<'a>(line: &'a str) -> Vec<HighlightToken<'a>> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'#' {
            push_tok(&mut out, TokenKind::Comment, &line[i..]);
            break;
        }
        if b == b'"' || b == b'\'' {
            let end = scan_quoted(bytes, i, b);
            push_tok(&mut out, TokenKind::String, &line[i..end]);
            i = end;
            continue;
        }
        if b == b'$' {
            let mut end = i + 1;
            while end < bytes.len()
                && (is_ident_cont(bytes[end]) || bytes[end] == b'{' || bytes[end] == b'}')
            {
                end += 1;
            }
            push_tok(&mut out, TokenKind::Lifetime, &line[i..end]);
            i = end;
            continue;
        }
        if is_ident_start(b) {
            let mut end = i + 1;
            while end < bytes.len() && (is_ident_cont(bytes[end]) || bytes[end] == b'-') {
                end += 1;
            }
            let word = &line[i..end];
            let kind = match word {
                "if" | "then" | "else" | "fi" | "for" | "in" | "do" | "done" | "set" | "echo"
                | "exit" | "local" | "return" | "continue" => TokenKind::Keyword,
                _ => TokenKind::Plain,
            };
            push_tok(&mut out, kind, word);
            i = end;
            continue;
        }
        let step = next_char_len(line, i);
        let kind = if b.is_ascii_whitespace() {
            TokenKind::Plain
        } else if is_punct_byte(b) {
            TokenKind::Punctuation
        } else {
            TokenKind::Plain
        };
        push_tok(&mut out, kind, &line[i..i + step]);
        i += step;
    }

    out
}

fn tokenize_js<'a>(line: &'a str) -> Vec<HighlightToken<'a>> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            push_tok(&mut out, TokenKind::Comment, &line[i..]);
            break;
        }
        if b == b'"' || b == b'\'' || b == b'`' {
            let end = scan_quoted(bytes, i, b);
            push_tok(&mut out, TokenKind::String, &line[i..end]);
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let end = scan_number(bytes, i);
            push_tok(&mut out, TokenKind::Number, &line[i..end]);
            i = end;
            continue;
        }
        if is_ident_start(b) {
            let mut end = i + 1;
            while end < bytes.len() && is_ident_cont(bytes[end]) {
                end += 1;
            }
            let word = &line[i..end];
            let kind = match word {
                "const" | "let" | "var" | "function" | "return" | "if" | "else" | "for" | "of"
                | "import" | "from" | "export" | "default" | "async" | "await" | "new" | "try"
                | "catch" | "true" | "false" | "null" => TokenKind::Keyword,
                _ if end < bytes.len() && bytes[end] == b'(' => TokenKind::Function,
                _ if word.as_bytes()[0].is_ascii_uppercase() => TokenKind::Type,
                _ => TokenKind::Plain,
            };
            push_tok(&mut out, kind, word);
            i = end;
            continue;
        }
        let step = next_char_len(line, i);
        let kind = if b.is_ascii_whitespace() {
            TokenKind::Plain
        } else if is_punct_byte(b) {
            TokenKind::Punctuation
        } else {
            TokenKind::Plain
        };
        push_tok(&mut out, kind, &line[i..i + step]);
        i += step;
    }

    out
}

fn tokenize_css<'a>(line: &'a str) -> Vec<HighlightToken<'a>> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            let mut end = i + 2;
            while end + 1 < bytes.len() && !(bytes[end] == b'*' && bytes[end + 1] == b'/') {
                end += 1;
            }
            if end + 1 < bytes.len() {
                end += 2;
            } else {
                end = bytes.len();
            }
            push_tok(&mut out, TokenKind::Comment, &line[i..end]);
            i = end;
            continue;
        }
        if b == b'"' || b == b'\'' {
            let end = scan_quoted(bytes, i, b);
            push_tok(&mut out, TokenKind::String, &line[i..end]);
            i = end;
            continue;
        }
        if b == b'@' {
            let mut end = i + 1;
            while end < bytes.len() && (is_ident_cont(bytes[end]) || bytes[end] == b'-') {
                end += 1;
            }
            push_tok(&mut out, TokenKind::Keyword, &line[i..end]);
            i = end;
            continue;
        }
        if b == b'-' && i + 1 < bytes.len() && bytes[i + 1] == b'-' {
            let mut end = i + 2;
            while end < bytes.len() && (is_ident_cont(bytes[end]) || bytes[end] == b'-') {
                end += 1;
            }
            push_tok(&mut out, TokenKind::Type, &line[i..end]);
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let end = scan_number(bytes, i);
            push_tok(&mut out, TokenKind::Number, &line[i..end]);
            i = end;
            continue;
        }
        if is_ident_start(b) {
            let mut end = i + 1;
            while end < bytes.len() && (is_ident_cont(bytes[end]) || bytes[end] == b'-') {
                end += 1;
            }
            let word = &line[i..end];
            let kind = if end < bytes.len() && bytes[end] == b'(' {
                TokenKind::Function
            } else {
                TokenKind::Plain
            };
            push_tok(&mut out, kind, word);
            i = end;
            continue;
        }
        let step = next_char_len(line, i);
        let kind = if b.is_ascii_whitespace() {
            TokenKind::Plain
        } else if is_punct_byte(b) {
            TokenKind::Punctuation
        } else {
            TokenKind::Plain
        };
        push_tok(&mut out, kind, &line[i..i + step]);
        i += step;
    }

    out
}

fn is_punct_byte(b: u8) -> bool {
    matches!(
        b,
        b'(' | b')'
            | b'{'
            | b'}'
            | b'['
            | b']'
            | b'<'
            | b'>'
            | b';'
            | b':'
            | b','
            | b'.'
            | b'&'
            | b'*'
            | b'='
            | b'!'
            | b'?'
            | b'|'
            | b'+'
            | b'-'
            | b'/'
            | b'%'
    )
}

fn is_rust_keyword(word: &str) -> bool {
    matches!(
        word,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
    )
}

fn is_rust_primitive_type(word: &str) -> bool {
    matches!(
        word,
        "bool"
            | "char"
            | "f32"
            | "f64"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "isize"
            | "str"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "usize"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn reconstruct(lines: &[Vec<HighlightToken<'_>>]) -> String {
        lines
            .iter()
            .map(|tokens| tokens.iter().map(|t| t.text).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn rust_tokens_classify_core_syntax() {
        let sample = "#[must_use]\npub fn demo<'a>(x: usize) -> Option<&'a str> {\n    // ← note\n    let s = format!(\"ok\");\n    Some(s)\n}";
        let lines = highlight_lines(CodeLang::Rust, sample);
        assert_eq!(reconstruct(&lines), sample);
        assert_eq!(lines[0][0].kind, TokenKind::Macro);
        assert_eq!(lines[1][0].kind, TokenKind::Keyword);
        assert!(
            lines[1]
                .iter()
                .any(|t| t.text == "'a" && t.kind == TokenKind::Lifetime)
        );
        assert!(
            lines[1]
                .iter()
                .any(|t| t.text == "Option" && t.kind == TokenKind::Type)
        );
        assert!(
            lines[3]
                .iter()
                .any(|t| t.text == "format!" && t.kind == TokenKind::Macro)
        );
        assert!(
            lines[3]
                .iter()
                .any(|t| t.text == "\"ok\"" && t.kind == TokenKind::String)
        );
    }

    proptest! {
        #[test]
        fn proptest_highlight_is_lossless(source in ".{0,160}") {
            for lang in [
                CodeLang::Rust,
                CodeLang::Toml,
                CodeLang::Bash,
                CodeLang::Js,
                CodeLang::Yaml,
                CodeLang::Css,
            ] {
                let lines = highlight_lines(lang, &source);
                prop_assert_eq!(reconstruct(&lines), source.as_str());
            }
        }
    }
}
