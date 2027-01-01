//! Where a fill cell (`FillPattern`, `FillGradientEnabled`) of a shape that holds none of its own is found: the drawing's style sheets by `ID`, indexed the first time one is asked for (a restyle of a colour on a shape whose styles state no fill), with each sheet looked at counted in the steps the comparison is held to.

use super::Pair;
use diacraft_doc::{CellAddr, Document, SheetRef, Source, Style, Value};
use std::collections::HashMap;

use crate::write::paragraphs::runs::ColouredStyles;

/// The most style sheets a fill cell is looked for through for one shape.
const MOST_STYLE_STEPS: usize = 64;

/// Where a fill cell (`FillPattern`, `FillGradientEnabled`) of a shape that holds none of its own is found: the drawing's style sheets by `ID`, indexed the first
/// time one is asked for (a restyle of a colour on a shape whose styles state no fill), with each sheet looked at counted in the steps the comparison is held to.
/// Beside them, which styles of the file give letters a colour, found the first time letters of the automatic colour are written.
pub(crate) struct Fills<'a> {
    pub(super) document: &'a Document,
    by_id: std::cell::OnceCell<HashMap<u32, usize>>,
    coloured: std::cell::OnceCell<ColouredStyles>,
}

impl<'a> Fills<'a> {
    pub(crate) fn new(document: &'a Document) -> Fills<'a> {
        Fills { document, by_id: std::cell::OnceCell::new(), coloured: std::cell::OnceCell::new() }
    }

    /// The colour an index of the fixed palette or of the document's table names, as `#rrggbb`.
    pub(crate) fn palette(&self, index: i64) -> Option<String> {
        self.document.color(index).map(|c| format!("#{}", c.hex().to_ascii_lowercase()))
    }

    /// The styles of the file that give the letters under them a colour, a step for each style the first time.
    pub(crate) fn coloured_styles(&self, steps: &mut u64) -> &ColouredStyles {
        self.coloured.get_or_init(|| ColouredStyles::of(self.document, steps))
    }

    /// The number the model draws a shape with in the fill cell `cell` when its own sheet holds none: the first of its fill style sheet, that sheet's parent and
    /// so on that holds one, ending at the root (style 0). `None` when no sheet in the chain does, or the chain is longer than [`MOST_STYLE_STEPS`] (a cycle).
    /// The index costs one step for each style sheet, once, and each sheet looked at one.
    pub(crate) fn number(&self, sheet: &diacraft_doc::Sheet, cell: &str, steps: &mut u64) -> Option<f64> {
        self.chain_number(sheet, cell, steps, |links| links.fill)
    }

    /// [`Fills::number`] for a cell of the line family (a line end's, the weight): found through the `LineStyle` link and the sheets above it.
    pub(crate) fn line_number(&self, sheet: &diacraft_doc::Sheet, cell: &str, steps: &mut u64) -> Option<f64> {
        self.chain_number(sheet, cell, steps, |links| links.line)
    }

    /// What the graphic style of the file nearest above `sheet` says of the attribute `name`, among the values its cells only approximate (another program's line end, the width of one).
    pub(super) fn line_said(&self, sheet: &diacraft_doc::Sheet, name: &str, steps: &mut u64) -> Option<(&'a str, &'a diacraft_doc::Sheet)> {
        let said = |style: &'a Style| style.ext.get()?.odf.held.iter().find_map(|held| held.attrs.get(name));
        self.chain_find(sheet, steps, |links| links.line, |style| said(style).map(|value| (value, &*style.sheet)))
    }

    /// Gives `take` the values of each style sheet above `sheet`, by its fill link, until it answers that it has what it asks.
    pub(super) fn walk_above<'h>(&self, sheet: &diacraft_doc::Sheet, mut take: impl FnMut(&'h [diacraft_doc::Held]) -> bool, steps: &mut u64)
    where
        'a: 'h,
    {
        self.chain_find(
            sheet,
            steps,
            |links| links.fill,
            |style| take(style.ext.get().map_or(&[][..], |slot| slot.odf.held.as_slice())).then_some(()),
        );
    }

    fn chain_number(
        &self,
        sheet: &diacraft_doc::Sheet,
        cell: &str,
        steps: &mut u64,
        link_of: fn(&diacraft_doc::Links) -> Option<u32>,
    ) -> Option<f64> {
        self.chain_find(sheet, steps, link_of, |style| number_in(&style.sheet, cell))
    }

    /// What `find` gives of the first style sheet above `sheet`, by the links `link_of`, that it gives something of.
    fn chain_find<T>(
        &self,
        sheet: &diacraft_doc::Sheet,
        steps: &mut u64,
        link_of: fn(&diacraft_doc::Links) -> Option<u32>,
        find: impl FnMut(&'a Style) -> Option<T>,
    ) -> Option<T> {
        let index = self.by_id.get_or_init(|| {
            *steps = steps.saturating_add(self.document.styles.len() as u64);
            self.document.styles.iter().enumerate().map(|(at, style)| (style.id, at)).collect()
        });
        let at = |id: u32| index.get(&id).and_then(|at| self.document.styles.get(*at)).map(|style| &**style);
        first_of_the_chain(link_of(&sheet.links), at, |style| link_of(&style.sheet.links), find, steps)
    }
}

impl Pair<'_> {
    /// The number the shape is drawn with in the fill cell `cell` when its own sheet holds none: its master's, and else its style sheets' ([`Fills::number`]).
    pub(super) fn fill_number(&self, cell: &str, steps: &mut u64) -> Option<f64> {
        self.number_of_the_master(cell, steps).or_else(|| self.fills.number(&self.doc.shape.sheet, cell, steps))
    }

    /// [`Pair::fill_number`] for a cell of the line family. **The weight is the style sheets' alone**: a shape that holds none has none in the markup, and the marker of its end is as wide as the line
    /// that the markup draws, by which the read judges it.
    pub(super) fn line_number(&self, cell: &str, steps: &mut u64) -> Option<f64> {
        let of_the_master = if cell == "LineWeight" { None } else { self.number_of_the_master(cell, steps) };
        of_the_master.or_else(|| self.fills.line_number(&self.doc.shape.sheet, cell, steps))
    }

    /// Whether the line end the shape shows is another program's marker that a common style above the shape's own style names by the attribute `name`: `arrow` is the cell of its number, and
    /// `shown` the number the shape is drawn with. A line end of DiaCraft's own nearer the shape has a number of its own.
    pub(super) fn line_end_above(&self, name: &str, (arrow, shown): (&str, f64), steps: &mut u64) -> bool {
        let above = self.fills.line_said(&self.doc.shape.sheet, name, steps);
        above.and_then(|(_, sheet)| number_in(sheet, arrow)).is_some_and(|number| (number - shown).abs() < 0.5)
    }

    fn number_of_the_master(&self, cell: &str, steps: &mut u64) -> Option<f64> {
        let shape = self.doc.shape;
        if shape.master.is_none() && shape.master_shape.is_none() {
            return None;
        }
        *steps = steps.saturating_add(1);
        let at = SheetRef::Shape(self.places.at(self.page, shape.id)?);
        let found = self.resolver.resolve(&at, &CellAddr::direct(cell))?.value;
        found.cell.filter(|_| matches!(found.source, Source::Master(_)))?.value.as_ref().and_then(Value::number)
    }
}

/// What `find` gives of the first style that it gives something of, in the chain from the style that `link` names: `at` gives a style by its `ID` and `above` the link of one. A style with no link stands under the root (0), where the
/// chain ends. Each style looked at is a step.
fn first_of_the_chain<S: Copy, T>(
    link: Option<u32>,
    at: impl Fn(u32) -> Option<S>,
    above: impl Fn(S) -> Option<u32>,
    mut find: impl FnMut(S) -> Option<T>,
    steps: &mut u64,
) -> Option<T> {
    let mut link = link.unwrap_or(0);
    for _ in 0..MOST_STYLE_STEPS {
        *steps = steps.saturating_add(1);
        let style = at(link)?;
        if let Some(found) = find(style) {
            return Some(found);
        }
        if link == 0 {
            return None;
        }
        link = above(style).unwrap_or(0);
    }
    None
}

/// The number of the cell `cell` that `sheet` holds of its own.
fn number_in(sheet: &diacraft_doc::Sheet, cell: &str) -> Option<f64> {
    sheet.cell(cell)?.value.as_ref()?.number()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/changes/compare/fills/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/write/changes/compare/fills/kani_proofs.rs"]
mod kani_proofs;
