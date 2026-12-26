//! How the tests of the figures read the rows of a section.

use crate::model::mapping_vectors::shapes_model::{G, R};

/// The formulas of the `X` and the `Y` of each row of a section, `-` for a constant.
pub(crate) fn formulas(g: &G) -> Vec<(String, String)> {
    let text = |r: &R, name: &str| r.formulas.get(name).cloned().unwrap_or_else(|| "-".to_owned());
    g.rows().iter().map(|r| (text(r, "X"), text(r, "Y"))).collect()
}
