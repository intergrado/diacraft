//! The words of the Found in line: a whole sentence for each place a match stands in, with or without the name of its page.

use diacraft_i18n::{filled, tl};

/// The words of the Found in line for a match in `place` of the shape `shape`, in the data or user-defined row `row`, on the page `page` when it has a name.
pub(super) fn found_sentence(place: &str, shape: &str, row: &str, page: Option<&str>) -> String {
    let form = match (place, page) {
        ("shape_name", None) => tl!("Found in: shape name of {shape}."),
        ("shape_name", Some(_)) => tl!("Found in: shape name of {shape} on page “{page}”."),
        ("shape_data", None) => tl!("Found in: data row “{row}” of {shape}."),
        ("shape_data", Some(_)) => tl!("Found in: data row “{row}” of {shape} on page “{page}”."),
        ("user_cell", None) => tl!("Found in: user-defined cell “{row}” of {shape}."),
        ("user_cell", Some(_)) => tl!("Found in: user-defined cell “{row}” of {shape} on page “{page}”."),
        (_, None) => tl!("Found in: text block of {shape}."),
        (_, Some(_)) => tl!("Found in: text block of {shape} on page “{page}”."),
    };
    filled(form, &[("shape", shape), ("row", row), ("page", page.unwrap_or_default())])
}
