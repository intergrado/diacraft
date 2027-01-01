//! Which stored words of a page field are a placeholder, and what stands for them.

use super::*;

/// The third of seven pages.
const PAGE: Option<(usize, usize)> = Some((3, 7));

#[test]
fn a_placeholder_is_the_number_of_the_page_or_of_the_pages() {
    for (kind, stored, shown) in
        [("page-number", "<number>", "3"), ("page-number", " <#> ", "3"), ("page-count", "<count>", "7"), ("page-count", "<number>", "7")]
    {
        assert_eq!(page_words(kind, stored, PAGE).as_deref(), Some(shown), "{kind} {stored}");
    }
}

#[test]
fn other_words_other_fields_and_a_master_page_have_none() {
    for (kind, stored, page) in [
        ("page-number", "3", PAGE),
        ("page-number", "", PAGE),
        ("page-number", "<>", PAGE),
        ("page-number", "<number", PAGE),
        ("page-number", "number>", PAGE),
        ("page-number", "page <number>", PAGE),
        ("file-name", "<file>", PAGE),
        ("date", "<date>", PAGE),
        ("page-number", "<number>", None),
        ("page-count", "<count>", None),
    ] {
        assert_eq!(page_words(kind, stored, page), None, "{kind} {stored} {page:?}");
    }
}
