//! How the words of a piece of a page are looked up.

use std::borrow::Cow;

/// The words of a piece the person reads, from its key and its English text: the English, or its translation when the caller has a catalog.
pub type Lookup = fn(&'static str, &'static str) -> Cow<'static, str>;

/// The [`Lookup`] of a page in English: every piece is its own words.
pub fn english(_key: &'static str, english: &'static str) -> Cow<'static, str> {
    Cow::Borrowed(english)
}
