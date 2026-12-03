//! Rust source scanning for the xtask checks: identifiers with offsets, and `strip`, which blanks
//! comments and string, raw string and char literals so a word scan sees only code.

/// Whether `c` can be part of an identifier.
pub fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The identifier at the start of `s` and the rest.
pub fn split_word(s: &str) -> (&str, &str) {
    let end = s.find(|c: char| !is_ident(c)).unwrap_or(s.len());
    (&s[..end], &s[end..])
}

/// Every identifier in `code` with its byte offset.
pub fn words(code: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in code.char_indices() {
        match (is_ident(c), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                out.push((s, &code[s..i]));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push((s, &code[s..]));
    }
    out
}

/// The offset of every occurrence of the identifier `word`.
pub fn find_word(code: &str, word: &str) -> Vec<usize> {
    words(code)
        .into_iter()
        .filter(|(_, w)| *w == word)
        .map(|(i, _)| i)
        .collect()
}

/// `text` with comments and the contents of string and char literals blanked out. Newlines are
/// kept, so offsets map to the same lines.
pub fn strip(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
    while let Some(&c) = chars.get(i) {
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while let Some(&c) = chars.get(i) {
                if c == '\n' {
                    break;
                }
                out.push(' ');
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0_usize;
            while let Some(&c) = chars.get(i) {
                let next = chars.get(i + 1).copied();
                if c == '/' && next == Some('*') {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if c == '*' && next == Some('/') {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(blank(c));
                    i += 1;
                }
            }
        } else if let Some(hashes) = raw_string_start(&chars, i) {
            // `r"…"`, `r#"…"#`, `br#"…"#`: no escapes; ends at `"` followed by the same `#`s.
            while let Some(&c) = chars.get(i) {
                out.push(c);
                i += 1;
                if c == '"' {
                    break;
                }
            }
            while let Some(&c) = chars.get(i) {
                let closes =
                    c == '"' && (1..=hashes).all(|k| chars.get(i + k).copied() == Some('#'));
                if closes {
                    for _ in 0..=hashes {
                        out.push(chars.get(i).copied().unwrap_or('#'));
                        i += 1;
                    }
                    break;
                }
                out.push(blank(c));
                i += 1;
            }
        } else if c == '"' {
            out.push('"');
            i += 1;
            while let Some(&c) = chars.get(i) {
                i += 1;
                if c == '\\' {
                    out.push(' ');
                    if let Some(&e) = chars.get(i) {
                        out.push(blank(e));
                        i += 1;
                    }
                } else if c == '"' {
                    out.push('"');
                    break;
                } else {
                    out.push(blank(c));
                }
            }
        } else if c == '\'' && is_char_literal(&chars, i) {
            out.push('\'');
            i += 1;
            while let Some(&c) = chars.get(i) {
                i += 1;
                if c == '\\' {
                    out.push(' ');
                    i += 1;
                    out.push(' ');
                } else if c == '\'' {
                    out.push('\'');
                    break;
                } else {
                    out.push(' ');
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// If a raw string literal (`r"`, `r#"`, `br##"` …) starts at `i`, the number of its `#`s.
fn raw_string_start(chars: &[char], i: usize) -> Option<usize> {
    let after_ident = i > 0 && chars.get(i - 1).is_some_and(|c| is_ident(*c));
    if after_ident {
        return None;
    }
    let mut j = i;
    if chars.get(j) == Some(&'b') {
        j += 1;
    }
    if chars.get(j) != Some(&'r') {
        return None;
    }
    j += 1;
    let mut hashes = 0;
    while chars.get(j) == Some(&'#') {
        hashes += 1;
        j += 1;
    }
    (chars.get(j) == Some(&'"')).then_some(hashes)
}

/// Whether the `'` at `i` opens a char literal rather than a lifetime.
fn is_char_literal(chars: &[char], i: usize) -> bool {
    matches!(
        (chars.get(i + 1), chars.get(i + 2)),
        (Some('\\'), _) | (Some(_), Some('\''))
    )
}
