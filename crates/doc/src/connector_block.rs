//! A connector that is drawn as an outline along its route: a wide arrow, or a pair of lines. Its first `Geometry` section is the route,
//! which is not drawn, and the next the outline, whose places are formulas of the route's rows. A `User` row marks it. The crate of draw.io files makes the outline; what is here is what every
//! crate that meets such a connector asks.

use std::sync::Arc;

use crate::{Section, Sheet};

/// The `User` row that names the kind of the outline. A connector that has it is drawn by one.
pub const KIND_ROW: &str = "DiaCraftBlock";

/// The `IX` of the `Geometry` section that is the outline.
pub const OUTLINE_IX: u32 = 1;

/// Whether the sheet is that of a connector drawn as an outline along its route.
pub fn has_outline(sheet: &Sheet) -> bool {
    let rows = sheet.sections.iter().filter(|s| s.name.as_str() == "User" && !s.del).flat_map(|s| s.rows.iter());
    rows.into_iter().any(|row| !row.del && row.name.as_deref() == Some(KIND_ROW))
}

/// The section that is the outline of such a connector; `None` for any other shape, and for one whose route has none.
pub fn outline_section(sheet: &Sheet) -> Option<&Arc<Section>> {
    let mut sections = sheet.sections.iter();
    sections.find(|s| s.name.as_str() == "Geometry" && s.ix == Some(OUTLINE_IX) && !s.del).filter(|_| has_outline(sheet))
}
