//! The row that marks a connector's route, `User.DiaCraftRoute`: DiaCraft may route such a connector again. Its `Value` also says where the words of the connector stand,
//! which every crate that places or writes them asks here.

use crate::Sheet;

/// The name of the row.
pub const ROW: &str = "DiaCraftRoute";

/// The `Value` of the row of a connector whose words stand in the middle of the upright box round its line, where another program puts them, and not half way along it: a connector that a drawing
/// of another program held (`docs/commands/connectors.md`, the label). Every other connector's row holds 1.
pub const WORDS_IN_BOX: f64 = 2.0;

/// Whether the words of the connector of this sheet stand in the middle of the upright box round its line.
pub fn words_in_box(sheet: &Sheet) -> bool {
    let rows = sheet.sections.iter().filter(|s| s.name.as_str() == "User" && !s.del).flat_map(|s| s.rows.iter());
    rows.into_iter().any(|row| {
        !row.del && row.name.as_deref() == Some(ROW) && row.cells.get("Value").and_then(|c| c.value.as_ref()?.number()) == Some(WORDS_IN_BOX)
    })
}
