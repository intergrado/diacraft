//! The marks of the texts that a person reads in their own language: `said!` and `counted!`.
//!
//! The engine says its reasons and notes in English, to programs as to people. The window finds the row of such a text in the catalog of its language by the English words
//! (`diacraft_i18n::reason`), so each text needs a row, and `cargo xtask i18n extract` makes one from each literal inside a reason call (`Problem::bad`, `Err`, `ok_or`).
//! A text that stands in a table or a note, outside such a call, is marked with [`said!`](crate::said). A text with a count is two whole sentences in
//! [`counted!`](crate::counted), since a language may have more forms of a word than two.

/// Marks a text that a person reads and is that text: `said!("the shadows of the shapes are left out")`. Its places are written as those of a format string: `{name}`.
#[macro_export]
macro_rules! said {
    ($text:literal) => {
        $text
    };
}

/// Marks the name of an undo step that is chosen away from its edit, for the list of translated words (`cargo xtask i18n extract`): `step!("Rename Data Set")`. It is that text.
#[macro_export]
macro_rules! step {
    ($name:literal) => {
        $name
    };
}

/// The sentence for a count, the first for one and the second for any other number: `counted!(left, "{n} shape of {page} was left out", "{n} shapes of {page} were left out",
/// page = name)`. `{n}` is the count. Both sentences are whole and hold the same places.
///
/// With the two sentences alone it is the pair itself, for a table whose count is known later: `counted!("{n} picture is not shown", "{n} pictures are not shown")`.
#[macro_export]
macro_rules! counted {
    ($one:literal, $other:literal $(,)?) => {
        ($one, $other)
    };
    ($n:expr, $one:literal, $other:literal $(, $name:ident = $value:expr)* $(,)?) => {{
        let n = $n;
        if n == 1 { ::std::format!($one, n = n $(, $name = $value)*) } else { ::std::format!($other, n = n $(, $name = $value)*) }
    }};
}

/// A sentence that no count changes, as the two forms a table holds for a count: `uncounted!(said!("The macros were not saved."))`.
#[macro_export]
macro_rules! uncounted {
    ($said:expr) => {
        ($said, $said)
    };
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/text/said/tests.rs"]
mod tests;
