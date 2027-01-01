//! Whether the text of an HTML label may be kept beside the shape and written into a diagram again (M-KEEP). The text is markup of an unknown
//! file that a browser will read, so it is kept only when it is written in a strict form that this check and a browser cannot read differently, and holds nothing that could run or
//! load something. Any other label is written anew.
//!
//! **Strict, not forgiving.** This crate's tokenizer reads a label as forgivingly as S-R25 asks, and a browser forgives in other ways, so the check does not use it: a tag is
//! `<name`, attributes apart by white space with a value in quotes that holds no `<` or `>`, then `>` or `/>`; an end tag is `</name>`. A comment, a declaration, an instruction,
//! a stray quote or `=`, an end tag with an attribute and a tag with no end are all refused.
//!
//! Also refused: a numeric reference that a browser reads and this crate's decoder does not, and a character the label reader drops (a control, or one that turns text round), so that
//! a browser never shows what DiaCraft does not.

use diacraft_container::entity::{WINDOW, unescape_html};
use diacraft_container::text::turns_text_round;

use crate::read::decode::keep_char;

/// The most attributes a tag may have: the label reader reads no more.
const MAX_ATTRS: usize = 16;

/// The elements a kept label never has: those S-R25 drops with what is inside them, the other names a browser reads as one of them or that let markup hide from a tokenizer (raw
/// text), and those that load or move a page.
const ELEMENTS: [&str; 30] = [
    "img",
    "image",
    "svg",
    "math",
    "iframe",
    "object",
    "embed",
    "video",
    "audio",
    "canvas",
    "input",
    "form",
    "button",
    "select",
    "textarea",
    "script",
    "style",
    "template",
    "noscript",
    "xmp",
    "noembed",
    "noframes",
    "plaintext",
    "title",
    "base",
    "meta",
    "link",
    "applet",
    "frame",
    "frameset",
];

/// The attributes that load or send something by themselves.
const LOADING: [&str; 11] = ["src", "srcset", "srcdoc", "background", "poster", "data", "action", "formaction", "ping", "lowsrc", "dynsrc"];

/// What a `style` that loads or runs something holds, read without its white space: a backslash can spell any of them with CSS escapes.
const LOADS_IN_STYLE: [&str; 7] = ["url(", "image-set(", "image(", "src(", "@import", "expression(", "\\"];

/// What a label is to a save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    /// No tag: bare words, which the writer writes to the same letters.
    Bare,
    /// It holds what is never kept, or is not in the strict form.
    Never,
    /// Markup that may be kept.
    Markup,
}

/// What `label`, the `value` of a cell as XML gives it, is to a save.
pub fn keep_of(label: &str) -> Keep {
    match scan(label) {
        Some((true, _)) => Keep::Markup,
        Some((false, _)) => Keep::Bare,
        None => Keep::Never,
    }
}

/// The `href` values of `label` as a browser reads them, references decoded and white space taken out; none for a label that [`keep_of`] never keeps.
pub fn addresses_of(label: &str) -> Vec<String> {
    scan(label).map_or_else(Vec::new, |(_, addresses)| addresses)
}

/// Whether draw.io's placeholders could write into a tag of `label`, or the label holds a `%date{` placeholder, whose format writes any letters. A tag ends at its first `>`, since
/// no value of a label that may be kept holds one.
pub fn placeholder_in_tag(label: &str) -> bool {
    let tags = label.split('<').skip(1).filter(|after| after.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/'));
    label.contains("%date{") || tags.into_iter().any(|after| after.split('>').next().is_some_and(|tag| tag.contains('%')))
}

/// Whether `label` has markup, and the addresses of its tags; `None` for one that is never kept. One pass over the label.
fn scan(label: &str) -> Option<(bool, Vec<String>)> {
    if open_number(label) || unescape_html(label).chars().any(|c| !keep_char(c) || turns_text_round(c)) {
        return None;
    }
    let mut rest = label;
    let (mut markup, mut addresses) = (false, Vec::new());
    while let Some((_, after)) = rest.split_once('<') {
        let tag = match after.bytes().next() {
            Some(b'/') => end_tag(after.get(1..).unwrap_or("")),
            Some(first) if first.is_ascii_alphabetic() => start_tag(after, &mut addresses),
            Some(b'!' | b'?') => None,
            // A `<` that starts nothing is a character.
            _ => {
                rest = after;
                continue;
            }
        };
        rest = tag?;
        markup = true;
    }
    Some((markup, addresses))
}

/// What follows the end tag whose name starts `text`, when it is `name>` with no attribute.
fn end_tag(text: &str) -> Option<&str> {
    let (_, rest) = name_of(text)?;
    rest.trim_start_matches(is_space).strip_prefix('>')
}

/// What follows the start tag whose name starts `text`, when the tag is in the strict form and holds nothing that is never kept.
fn start_tag<'a>(text: &'a str, addresses: &mut Vec<String>) -> Option<&'a str> {
    let (name, mut rest) = name_of(text)?;
    if ELEMENTS.iter().any(|refused| name.eq_ignore_ascii_case(refused)) {
        return None;
    }
    let mut attributes = 0usize;
    loop {
        let next = rest.trim_start_matches(is_space);
        if let Some(after) = next.strip_prefix('>').or_else(|| next.strip_prefix("/>")) {
            return Some(after);
        }
        // Another attribute has white space before it.
        if next.len() == rest.len() {
            return None;
        }
        let (attribute, value, after) = attribute_of(next)?;
        attributes = attributes.saturating_add(1);
        if attributes > MAX_ATTRS || refused_attribute(attribute, value) {
            return None;
        }
        if attribute.eq_ignore_ascii_case("href") {
            addresses.push(unescape_html(value).chars().filter(|c| *c > ' ').collect());
        }
        rest = after;
    }
}

/// The name of a tag at the start of `text` and what follows it: a letter first, ended by white space, `/` or `>`, and none of the signs a browser would take into it.
fn name_of(text: &str) -> Option<(&str, &str)> {
    let end = text.find(|c| is_space(c) || c == '/' || c == '>').unwrap_or(text.len());
    let (name, rest) = text.split_at(end);
    let plain = name.starts_with(|c: char| c.is_ascii_alphabetic()) && !name.contains(['<', '"', '\'', '=']);
    plain.then_some((name, rest))
}

/// The name, the value as written and what follows, of the attribute at the start of `text`.
fn attribute_of(text: &str) -> Option<(&str, &str, &str)> {
    let end = text.find(|c| is_space(c) || matches!(c, '/' | '>' | '=')).unwrap_or(text.len());
    let (name, rest) = text.split_at(end);
    if name.is_empty() || name.contains(['<', '"', '\'', '`']) {
        return None;
    }
    let Some(value) = rest.trim_start_matches(is_space).strip_prefix('=') else { return Some((name, "", rest)) };
    let value = value.trim_start_matches(is_space);
    let quote = value.chars().next()?;
    if quote == '"' || quote == '\'' {
        let (inside, after) = value.get(1..)?.split_once(quote)?;
        return (!inside.contains(['<', '>'])).then_some((name, inside, after));
    }
    let end = value.find(|c| is_space(c) || c == '>').unwrap_or(value.len());
    let (bare, after) = value.split_at(end);
    let plain = !bare.is_empty() && !bare.contains(['<', '"', '\'', '=', '`']);
    plain.then_some((name, bare, after))
}

/// HTML's white space: space, tab, line feed, form feed and carriage return.
fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{C}' | '\r')
}

/// Whether the attribute runs a script (`on…`, an address that begins `javascript:` or `vbscript:`), loads or sends something, or is a `style` that does.
fn refused_attribute(name: &str, value: &str) -> bool {
    let name = name.to_ascii_lowercase();
    if name.starts_with("on") || LOADING.contains(&name.as_str()) {
        return true;
    }
    // As S-R25 reads an address: references decoded, and the white space at its ends and inside taken out.
    let read: String = unescape_html(value).chars().filter(|c| *c > ' ').map(|c| c.to_ascii_lowercase()).collect();
    let runs = read.starts_with("javascript:") || read.starts_with("vbscript:");
    runs || (name == "style" && LOADS_IN_STYLE.iter().any(|loads| read.contains(loads)))
}

/// A numeric reference that does not end in `;` where this crate's decoder looks for it: a browser reads it, the decoder keeps it as text.
fn open_number(value: &str) -> bool {
    value.match_indices("&#").any(|(at, _)| {
        let after = value.get(at.saturating_add(2)..).unwrap_or("");
        let (digits, radix) = match after.strip_prefix(['x', 'X']) {
            Some(hex) => (hex, 16),
            None => (after, 10),
        };
        let end = digits.find(|c: char| !c.is_digit(radix)).unwrap_or(digits.len());
        // The `;` is looked for within `WINDOW` bytes past the `&`.
        let semi = value.len().saturating_sub(at).saturating_sub(digits.len()).saturating_add(end);
        digits.as_bytes().get(end) != Some(&b';') || semi > WINDOW
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mxfile/src/html/keep/tests.rs"]
mod tests;
