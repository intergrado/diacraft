//! Text made safe for where it stands in a web page, and the page's content policy.

/// The content policy of a web page: nothing is fetched, a picture may be a `data:` address, and the page's own style applies.
pub const CONTENT_POLICY: &str = "default-src 'none'; img-src data:; style-src 'unsafe-inline'";

/// `text` for element content or an attribute value: `&<>"'` as entities, and a control character or `U+FFFE`, `U+FFFF` as a space; tab and line ends stay.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match replacement(c) {
            Some(with) => out.push_str(with),
            None => out.push(c),
        }
    }
    out
}

/// What stands for `c` in a web page, when `c` cannot stand as it is.
pub(super) fn replacement(c: char) -> Option<&'static str> {
    match c {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '"' => Some("&quot;"),
        '\'' => Some("&apos;"),
        '\t' | '\n' | '\r' => None,
        '\u{fffe}' | '\u{ffff}' => Some(" "),
        c if c.is_control() => Some(" "),
        _ => None,
    }
}

/// A language tag as the `lang` attribute takes it: letters, digits and hyphens, at most 35 characters, starting with a letter.
pub fn lang_attr(lang: Option<&str>) -> Option<&str> {
    let tag = lang?.trim();
    let is_tag = tag.len() <= 35 && tag.starts_with(|c: char| c.is_ascii_alphabetic()) && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    is_tag.then_some(tag)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/report/src/html/escape/tests.rs"]
mod tests;
