//! The mark of a sentence a person reads that is chosen away from the call that refuses, for the list of translated words.

/// Marks a sentence a person reads and is that sentence: `said!("the drawing is too large")`. `cargo xtask i18n extract` makes a row of it in a file that `i18n/app/reasons.txt`
/// names. The format crates take it from here; the engine has its own.
#[macro_export]
macro_rules! said {
    ($text:literal) => {
        $text
    };
}
