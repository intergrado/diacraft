//! The name the page made for a shape takes from the text the shape shows.

use diacraft_doc::{Document, MAX_NAME_CHARS, is_page_and_digits};

/// The most characters of a shape's text read for a name.
const MAX_TEXT_READ: usize = 4_096;

/// The name of the page made for a shape that shows `shown`: the whole text on one line, every `/` as `_`, made fit to name a page and numbered when another page has it. `None`
/// when the page takes the name an added page takes.
pub(crate) fn page_name(doc: &Document, shown: &str) -> Option<String> {
    let read: String = shown.chars().take(MAX_TEXT_READ).map(|c| if c == '/' { '_' } else { c }).collect();
    let line = tidy(&read);
    let name = fitted(&line, "");
    if name.is_empty() || is_page_and_digits(&name) {
        return None;
    }
    if doc.page_named(&name, None).is_none() {
        return Some(name);
    }
    // One more number than there are pages: one of them is free.
    let last = doc.pages.len().saturating_add(2);
    (2..=last).map(|n| fitted(&line, &format!("-{n}"))).find(|name| doc.page_named(name, None).is_none())
}

/// The text with its control characters and invisible marks dropped, each run of blanks and line ends one blank, and no blank at its ends.
fn tidy(text: &str) -> String {
    let seen: String = text.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| !crate::draw::links::is_hidden(*c)).collect();
    seen.split(' ').filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ")
}

/// `name` cut so that it and `suffix` are at most [`MAX_NAME_CHARS`] characters, the longest name the model holds, with no blank at its end, and `suffix` after it. A name a person
/// or a program gives is held to fewer, and a name taken from a text is not.
fn fitted(name: &str, suffix: &str) -> String {
    let room = MAX_NAME_CHARS.saturating_sub(suffix.chars().count());
    format!("{}{suffix}", diacraft_text::cut_to(name, room).trim_end())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/subprocess/page_name/tests.rs"]
mod tests;
