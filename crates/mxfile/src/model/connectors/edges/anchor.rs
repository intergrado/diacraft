//! The `User` rows that keep where a connector's label stands, so that the engine puts it there again when it routes the connector (of

use diacraft_doc::{CellAddr, Lookup, RowKey, Sheet};

use crate::model::passes;
use crate::report::Anchor;

impl Anchor {
    /// The `User` rows that hold the inputs, in the order `t`, `d`, the offset across and up. The two text pins hold the result for the current route.
    pub const ROWS: [&str; 4] = ["DiaCraftLabelFraction", "DiaCraftLabelLeft", "DiaCraftLabelOffsetX", "DiaCraftLabelOffsetY"];

    /// Writes the rows, the default place (half along, no distance, no offset) too: the label of a connector with no rows is put at the middle of its middle leg at the next
    /// route, which is not where the file has its label on an uneven route.
    pub(super) fn store(&self, sheet: &mut Sheet) {
        for (row, value) in Self::ROWS.into_iter().zip([self.t, self.d, self.offset.0, self.offset.1]) {
            passes::kit::user_row(sheet, row, &value.to_string());
        }
    }

    /// The authored position for the next reroute. All four cells must be present and valid together.
    /// A connector whose text a draw.io file did not give has none of them and uses.
    pub fn from_sheet(sheet: &Sheet) -> Option<Self> {
        let read = |row| {
            let Lookup::Found(cell) = sheet.lookup(&CellAddr::in_row("User", None, RowKey::name(row), "Value")) else { return None };
            cell.value.as_ref()?.number().filter(|_| cell.error.is_none())
        };
        let [fraction, left, x, y] = Self::ROWS;
        Self::from_components(read(fraction)?, read(left)?, (read(x)?, read(y)?))
    }

    /// Admit a saved anchor as a whole. A bad cell must never feed a partial anchor into a reroute.
    pub(super) fn from_components(t: f64, d: f64, offset: (f64, f64)) -> Option<Self> {
        ((0.0..=1.0).contains(&t) && d.is_finite() && offset.0.is_finite() && offset.1.is_finite()).then_some(Self { t, d, offset })
    }
}
