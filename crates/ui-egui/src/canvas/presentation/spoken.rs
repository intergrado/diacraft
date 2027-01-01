//! What a screen reader is told of Presentation Mode.

use diacraft_i18n::{filled, tl};

/// The words a screen reader says of the mode (a proposal): "Presentation Mode, {page name}, page {n} of {m}".
pub(super) fn spoken(name: &str, number: usize, count: usize) -> String {
    // i18n: {name}: the page's name; {number}: its place in the mode; {count}: the number of pages.
    let form = tl!("Presentation Mode, {name}, page {number} of {count}");
    filled(form, &[("name", name), ("number", &number.to_string()), ("count", &count.to_string())])
}
