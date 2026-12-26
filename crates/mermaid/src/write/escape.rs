//! The codes a text is written with, so that Mermaid and the reader take none of it for their own syntax.

/// The words after `direction` and blanks that make a whole line a statement.
const DIRECTIONS: [&str; 5] = ["TB", "TD", "BT", "RL", "LR"];

/// A text in quotes, or an accessible title: on one line, each line end a `<br>`.
pub(super) fn label(text: &str) -> String {
    escaped(text, "<br>", false)
}

/// An accessible description: its lines stay lines, and a `}` would close it.
pub(super) fn description(text: &str) -> String {
    escaped(text, "\n", true)
}

/// Steps 1 to 4 on each character of `text`, then steps 5 and 6 on the whole. `text` has LF for its line ends.
fn escaped(text: &str, line_end: &str, is_in_braces: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map(|(_, next)| *next);
        match c {
            '\n' => out.push_str(line_end),
            '"' => out.push_str("#34;"),
            '&' => out.push_str("#38;"),
            '<' => out.push_str("#60;"),
            '>' => out.push_str("#62;"),
            '\\' => out.push_str("#92;"),
            '`' => out.push_str("#96;"),
            '}' if is_in_braces => out.push_str("#125;"),
            // The `#` of what reads as a code would be taken for one.
            '#' if is_code(text.get(at.saturating_add(1)..).unwrap_or_default()) => out.push_str("#35;"),
            '%' if next == Some('%') => out.push_str("#37;"),
            '$' if next == Some('$') => out.push_str("#36;"),
            c => out.push(c),
        }
    }
    without_style(without_direction(out))
}

/// Whether `after` starts as a code does after its `#`: letters, digits or `_`, and then a `;`.
fn is_code(after: &str) -> bool {
    let body = after.bytes().take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'_').count();
    body > 0 && after.as_bytes().get(body) == Some(&b';')
}

/// Step 5: each `direction` that blanks and a direction follow has its `d` as a code.
fn without_direction(text: String) -> String {
    const WORD: &str = "direction";
    let is_blank = |c: char| c.is_whitespace() || c == '\u{feff}';
    let mut out = String::new();
    let mut taken = 0;
    for (at, _) in text.match_indices(WORD) {
        let after = text.get(at.saturating_add(WORD.len())..).unwrap_or_default();
        let rest = after.trim_start_matches(is_blank);
        if rest.len() < after.len() && DIRECTIONS.iter().any(|word| rest.starts_with(word)) {
            out.push_str(text.get(taken..at).unwrap_or_default());
            out.push_str("#100;irection");
            taken = at.saturating_add(WORD.len());
        }
    }
    if taken == 0 {
        return text;
    }
    out.push_str(text.get(taken..).unwrap_or_default());
    out
}

/// Step 6, once every other code is in: a text that holds a `;` holds no `style` and no `classDef`.
fn without_style(text: String) -> String {
    if text.contains(';') { text.replace("style", "#115;tyle").replace("classDef", "#99;lassDef") } else { text }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/write/escape/tests.rs"]
mod tests;
