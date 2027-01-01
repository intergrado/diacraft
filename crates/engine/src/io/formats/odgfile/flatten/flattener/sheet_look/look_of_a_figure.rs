//! The look of the figure that a group draws itself, beside its fill and its line: the figure has no link that gives it, so each cell is the value the group comes to.

use diacraft_doc::{Cell, Sheet, SheetRef, Value};

use super::super::shape::put;
use super::super::{Flattener, Work};

/// The cells of a shadow that a style has an attribute for, each with the cell of the page that a shadow of the page's default type takes in its place.
const SHADOW: [(&str, Option<&str>); 7] = [
    ("ShdwPattern", None),
    ("ShdwForegnd", None),
    ("ShdwForegndTrans", None),
    ("ShapeShdwType", Some("ShdwType")),
    ("ShapeShdwOffsetX", Some("ShdwOffsetX")),
    ("ShapeShdwOffsetY", Some("ShdwOffsetY")),
    ("ShapeShdwBlur", None),
];

impl Flattener<'_, '_, '_> {
    /// What the figure of the group at `at` has beside the cells of its fill and its line, put into `sheet`: the second color of its pattern and its shadow.
    pub(in super::super) fn rest_of_a_figure(&self, at: &SheetRef, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        self.second_color(at, sheet, work)?;
        self.shadow_of_a_figure(at, sheet, work)
    }

    /// The second color of the figure, and how far it is seen through, for a pattern that is drawn in two colors.
    pub(in super::super) fn second_color(&self, at: &SheetRef, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        let pattern = sheet.cells.get("FillPattern").and_then(|cell| cell.value.as_ref()).and_then(Value::number);
        if pattern.is_none_or(|pattern| pattern == 0.0 || pattern == 1.0) {
            return Ok(());
        }
        put(sheet, "FillBkgnd", self.colour(at, "FillBkgnd", work)?);
        put(sheet, "FillBkgndTrans", self.number(at, "FillBkgndTrans", work)?);
        Ok(())
    }

    /// **The shadow the group shows**, wherever it has it from: its own cells, its master's or a style sheet's, and for a shadow of the page's default type the type and the offsets of the page. The type
    /// is the one that is drawn, so the writer tells an inner shadow of the figure as it tells a shape's. A group that shows no shadow gives none.
    fn shadow_of_a_figure(&self, at: &SheetRef, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        if self.num(at, "ShdwPattern", work)? == 0.0 {
            return Ok(());
        }
        let page = SheetRef::Page(self.page);
        let of_the_page = self.num(at, "ShapeShdwType", work)?.round() == 0.0;
        for (name, default) in SHADOW {
            let cell = match default.filter(|_| of_the_page) {
                // A page that holds no such cell draws the shadow by 0.
                Some(default) => Some(self.number(&page, default, work)?.unwrap_or_else(|| Cell::constant(Value::from_text("0")))),
                None if name == "ShdwForegnd" => self.colour(at, name, work)?,
                None => self.number(at, name, work)?,
            };
            put(sheet, name, cell);
        }
        Ok(())
    }
}
