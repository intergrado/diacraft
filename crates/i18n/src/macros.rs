//! The macros that look a text up in the current language, and the two that only mark one.
//!
//! Each takes string literals, so that a tool reading the source finds every text. A text with no row is the English one.

/// A plain text in the current language: `tl!("Page Setup")`.
#[macro_export]
macro_rules! tl {
    ($text:literal) => {
        $crate::text($text)
    };
}

/// A text with a context in the current language: `tc!("ribbon", "Paste")`. The context's row wins, then the plain row, then the English text.
#[macro_export]
macro_rules! tc {
    ($context:literal, $text:literal) => {
        $crate::context_text($context, $text)
    };
}

/// A count in the current language: `tn!(n, "{n} shape selected", "{n} shapes selected")`, the English forms for one and for other numbers.
#[macro_export]
macro_rules! tn {
    ($n:expr, $one:literal, $other:literal) => {
        $crate::count($n, $one, $other)
    };
}

/// Marks a text kept in a table and translated where it is drawn, and is that text: `n_!("Rotate Lane Label")`.
#[macro_export]
macro_rules! n_ {
    ($text:literal) => {
        $text
    };
}

/// [`n_!`] for a text with a context: `nc_!("ribbon", "Paste")` is `"Paste"`.
#[macro_export]
macro_rules! nc_ {
    ($context:literal, $text:literal) => {
        $text
    };
}
