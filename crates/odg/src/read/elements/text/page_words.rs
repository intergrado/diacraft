//! The words of a page field whose stored words are a placeholder.

/// What a page field (the element `kind`, `page-number` or `page-count`) shows whose stored words are a placeholder in angle brackets (`<number>`, `<count>`): the number of the page it is read on, or of the
/// pages of the drawing. LibreOffice works such a field out. `None` for any other field or words, and with no `page`: a field of a master page, which each page shows as its own.
///
/// The model writer asks it too ([`crate::with_page_fields_worked_out`]), so that a drawing is written with the words that a read of the file gives.
pub(crate) fn page_words(kind: &str, stored: &str, page: Option<(usize, usize)>) -> Option<String> {
    let (number, count) = page.filter(|_| is_placeholder(stored))?;
    match kind {
        "page-number" => Some(number.to_string()),
        "page-count" => Some(count.to_string()),
        _ => None,
    }
}

/// Whether `stored` is a name in angle brackets.
pub(crate) fn is_placeholder(stored: &str) -> bool {
    stored.trim().strip_prefix('<').and_then(|rest| rest.strip_suffix('>')).is_some_and(|name| !name.is_empty())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/text/page_words/tests.rs"]
mod tests;
