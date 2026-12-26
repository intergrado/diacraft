//! The heading of a part that an earlier version left open, drawn again with a bar that takes the fill of a theme.

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Shape};

use super::super::super::page::Page;
use super::super::super::settings::{Settings, text_cell};
use super::super::{draw_heading, is_text_block, turn_quarter, words_are_turned};
use crate::draw::{Problem, shape_mut};
use crate::stencil::container::{OPEN, STYLE_ROW, Side, StyleSpec, find_style, look, pattern_of_the_heading};
use crate::stencil::theme_call::{self, Asks};

/// A heading to draw: its look, the side it is on, whether its words are turned, the size of the part and the depth of the strip.
pub(super) struct Heading {
    style: &'static StyleSpec,
    side: Side,
    turned: bool,
    size: (f64, f64),
    band: f64,
}

impl Heading {
    /// The heading of the part `shape`, which is the shape `id` of `page`, in the look `style`. `None` where a person moved its words, for they would be put back.
    pub(super) fn of(page: &Page<'_>, shape: &Shape, style: &'static StyleSpec) -> Result<Option<Heading>, Problem> {
        let settings = Settings::read(page, shape.id)?;
        let (Some(sheet), Some(was)) = (page.sheet(shape.id), settings.style.as_deref().and_then(find_style)) else { return Ok(None) };
        let size = (page.reader.number(&sheet, "Width"), page.reader.number(&sheet, "Height"));
        let turned = words_are_turned(&shape.sheet);
        let mut drawn = look(was, settings.heading, size, settings.band).cells;
        if turned {
            turn_quarter(&mut drawn, settings.heading);
        }
        let stands = |(name, cell): &(&'static str, Cell)| {
            let held = shape.sheet.cell(name);
            held.is_some_and(|held| held.formula.text().map(str::trim) == cell.formula.text().map(str::trim))
        };
        let in_place = drawn.iter().filter(|(name, _)| is_text_block(name)).all(stands);
        Ok(in_place.then_some(Heading { style, side: settings.heading, turned, size, band: settings.band }))
    }

    pub(super) fn put(&self, doc: &mut Document, page: u32, path: &[u32]) -> Result<(), Problem> {
        // The outline comes last: whether the body is filled goes by the colour that the part holds.
        self.colour(doc, page, path)?;
        draw_heading(doc, (page, path), self.style, (self.side, self.turned), self.size, self.band)
    }

    /// Gives the part the call for the fill of its heading, and the name of the look that draws it.
    fn colour(&self, doc: &mut Document, page: u32, path: &[u32]) -> Result<(), Problem> {
        let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("a shape went away"))?;
        let mut counted = shape.counted_sheet();
        let pattern = (CellAddr::direct("FillPattern"), pattern_of_the_heading(self.style));
        let fill = (CellAddr::direct("FillForegnd"), theme_call::call(Asks::Fill, OPEN));
        let row = (CellAddr::in_row("User", None, RowKey::name(STYLE_ROW), "Value"), text_cell(self.style.id));
        for (addr, cell) in [pattern, fill, row] {
            counted.set_cell(&addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
        Ok(())
    }
}
