//! The size of a 2-D shape whose drawing states none. Some programs leave the width and the height out, and such a
//! shape is 1 by 1 inch with its pin at its lower left corner. A side is stated by the shape, by the master's shape it stands for, or by a style
//! that either takes, with the styles that one is based on.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Links, ShapeType, Sheet, Style};
use diacraft_sheetxml::Cx;

use crate::error::Error;
use crate::page_size::is_written;
use crate::reader::Reader;

/// The cells that size a shape and place its pin, each with the number in inches that a shape with no size gets. The first two are its sides.
const CELLS: [(&str, &str); 4] = [("Width", "1"), ("Height", "1"), ("LocPinX", "0"), ("LocPinY", "0")];

/// What a shape says of its size, for itself and for the shapes that stand for it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Sizing {
    stated: Stated,
    /// Whether it is 1-D: it has a begin or an end.
    line: bool,
    /// The styles it takes.
    links: Links,
}

/// Which of `CELLS` are stated.
pub(crate) type Stated = [bool; CELLS.len()];

impl Sizing {
    pub(crate) fn of(sheet: &Sheet) -> Sizing {
        Sizing { stated: stated(sheet), line: sheet.cells.has_end("BeginX") || sheet.cells.has_end("EndX"), links: sheet.links }
    }
}

impl Reader<'_> {
    /// Gives `sheet`, a shape's, the cells of `CELLS` that nothing states, if nothing states a side. `master` is what the master's shape it stands
    /// for says, the default where it stands for none. A guide and a 1-D shape get nothing, and nothing is counted in the report.
    pub(crate) fn fill_size(&mut self, sheet: &mut Sheet, kind: &ShapeType, master: Sizing) -> Result<(), Error> {
        let own = Sizing::of(sheet);
        if *kind == ShapeType::Guide || own.line || master.line {
            return Ok(());
        }
        let mut stated = own.stated;
        join(&mut stated, master.stated);
        for style in [own.links, master.links].into_iter().flat_map(bases) {
            if let Some(more) = self.style_sizes.get(&style) {
                join(&mut stated, *more);
            }
        }
        let [width, height, ..] = stated;
        if width || height {
            return Ok(());
        }
        for ((name, number), stated) in CELLS.into_iter().zip(stated) {
            if stated {
                continue;
            }
            // An element with no value is a cell all the same, and a second cell of its name is not taken.
            sheet.remove_cell(&CellAddr::direct(name));
            let written = [("V", number), ("U", "IN")];
            self.sheets.put_cell_attrs(&mut Cx::new(&mut self.quiet, ""), &mut sheet.cells, name, &written)?;
        }
        Ok(())
    }
}

/// What each of `styles` states, itself or by a style it is based on. A cell spreads from a style to those that are based on it, and a style takes
/// each cell once, so styles that are based on each other in a circle end, and the work grows with the number of styles alone.
pub(crate) fn style_sizes(styles: &[Arc<Style>]) -> HashMap<u32, Stated> {
    let mut sizes: HashMap<u32, Stated> = styles.iter().map(|style| (style.id, stated(&style.sheet))).collect();
    let mut heirs: HashMap<u32, Vec<u32>> = HashMap::new();
    for style in styles {
        for base in bases(style.sheet.links) {
            heirs.entry(base).or_default().push(style.id);
        }
    }
    let mut waiting: Vec<u32> = styles.iter().map(|style| style.id).collect();
    while let Some(base) = waiting.pop() {
        let Some(more) = sizes.get(&base).copied() else { continue };
        for heir in heirs.get(&base).into_iter().flatten() {
            if sizes.get_mut(heir).is_some_and(|held| join(held, more)) {
                waiting.push(*heir);
            }
        }
    }
    sizes
}

/// Which of `CELLS` a sheet states itself, by a value or a formula of its own.
fn stated(sheet: &Sheet) -> Stated {
    CELLS.map(|(name, _)| sheet.cell(name).is_some_and(is_written))
}

/// Adds what `more` states to `into`: whether that added anything.
fn join(into: &mut Stated, more: Stated) -> bool {
    let before = *into;
    for (held, more) in into.iter_mut().zip(more) {
        *held |= more;
    }
    *into != before
}

/// The styles that `links` name.
fn bases(links: Links) -> impl Iterator<Item = u32> {
    [links.line, links.fill, links.text].into_iter().flatten()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/shape_size/tests.rs"]
mod tests;
