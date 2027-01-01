//! **What a reader leaves out of a shape that shows it**. A value that the shape's own style says, and that the styles above it say in the file as well, is
//! read as no cell of the shape: what stands above gives it. In the drawing something else may stand between the two, which gives another value and is not in the markup: the style sheet of a theme is
//! an empty common style there, and a master is no style at all. DiaCraft's data holds the value then.

mod above;
mod default_says;
mod line_above;

use std::cell::OnceCell;
use std::sync::Arc;

use diacraft_doc::{Cell, Family, FormulaSlot, Resolver, Row, Section, Sheet, SheetRef, cell_info};

use crate::ext::fingerprint::{CELLS, GRID_CELLS, SHADOW_CELLS};
use crate::write::StyleLook;
use crate::write::markup::lengths;
use above::Above;
use default_says::DefaultSays;
pub(crate) use line_above::LineAbove;

/// The cells of a fill beside those that have a fingerprint.
const OF_A_FILL: [&str; 3] = ["FillBkgndTrans", "FillGradientDir", "FillGradientAngle"];

/// The section of the stops of a gradient, and the cells of its rows that a file says.
pub(crate) const STOPS: &str = "FillGradient";
const OF_A_STOP: [&str; 2] = ["GradientStopColor", "GradientStopPosition"];

/// The sections of a text whose rows a reader makes of its styles.
const ROWS: [&str; 2] = ["Character", "Paragraph"];

/// What a reader leaves out of the shapes of a drawing. What its default style names is found once for a save, when the first shape asks for it.
#[derive(Clone, Debug, Default)]
pub(crate) struct LeftOut {
    default: OnceCell<DefaultSays>,
}

impl LeftOut {
    /// The cells of the look of the shape at `at` that a reader leaves out of its own style and that something nearer than the style of the file gives another value. `sheet` is the shape's, and `look` is
    /// what it holds for the markup alone, which is none of its own.
    pub(crate) fn cells(
        &self,
        (res, at): (&Resolver<'_>, &SheetRef),
        (sheet, look): (&Sheet, Option<&StyleLook>),
        steps: &mut u64,
    ) -> Vec<&'static str> {
        let is_own =
            |name: &str| look.is_none_or(|look| !look.cells.iter().chain(look.themed.iter().map(|(cell, _)| cell)).any(|cell| cell.as_str() == name));
        let mut out = Vec::new();
        for family in [Family::Fill, Family::Line, Family::Text] {
            let names = CELLS.into_iter().chain(GRID_CELLS.map(|(name, _)| name)).chain(OF_A_FILL).chain(SHADOW_CELLS);
            let of_family = names.filter(|name| cell_info(None, name).class.family() == Some(family));
            // (No attribute of a fill says the second colour, so no style of the file does.)
            let own: Vec<(&'static str, &Cell)> = of_family
                .filter(|name| *name != "FillBkgnd" && is_own(name))
                .filter_map(|name| Some((name, sheet.cells.get(name).filter(|cell| is_plain(cell))?)))
                .collect();
            let Some((first, _)) = own.first() else { continue };
            let above = Above::of((res, at), sheet, (None, first), family, steps);
            out.extend(
                own.into_iter()
                    .filter(|(name, cell)| above.leaves_out(res, (None, name), cell, self.said_by_default(res, steps)))
                    .map(|(name, _)| name),
            );
        }
        out
    }

    /// Whether a reader leaves the stops of the gradient of the shape at `at` out: it does so where a style of the file has all of them, and none where it lacks one.
    pub(crate) fn stops(&self, (res, at): (&Resolver<'_>, &SheetRef), sheet: &Sheet, steps: &mut u64) -> bool {
        let Some(own) = stops_of(sheet) else { return false };
        let above = Above::of((res, at), sheet, (Some(STOPS), OF_A_STOP[0]), Family::Fill, steps);
        *steps = steps.saturating_add(above.len().saturating_mul(own.rows.len() as u64));
        if above.shown.iter().find_map(|sheet| stops_of(sheet)).is_none_or(|nearest| same_stops(nearest, own)) {
            return false;
        }
        let says = |sheet: &Sheet| stops_of(sheet).is_some_and(|said| same_stops(said, own));
        above.styles.iter().any(|style| says(&style.sheet))
            || above.root.is_some_and(says) && self.said_by_default(res, steps).names((None, "FillGradientDir"))
    }

    /// Whether a reader leaves such a cell out of a row of the text of the shape at `at`. It is asked of every row, since the reader numbers them anew and the first of them is the one it leaves cells out of.
    /// (A shape whose rows hold more for the markup alone has its own in the data as it is.)
    pub(crate) fn of_the_text(&self, (res, at): (&Resolver<'_>, &SheetRef), (sheet, look): (&Sheet, Option<&StyleLook>), steps: &mut u64) -> bool {
        if look.is_some_and(|look| look.text.is_some()) {
            return false;
        }
        ROWS.into_iter().any(|section| {
            let mut above = None;
            let rows = sheet.sections.iter().filter(|held| held.name.as_str() == section).flat_map(|held| held.rows.iter());
            rows.flat_map(|row| row.cells.iter()).filter(|(_, cell)| is_plain(cell)).any(|(name, cell)| {
                let cell_at = (Some(section), name.as_str());
                let above = above.get_or_insert_with(|| Above::of((res, at), sheet, cell_at, Family::Text, steps));
                *steps = steps.saturating_add(above.len());
                above.leaves_out(res, cell_at, cell, self.said_by_default(res, steps))
            })
        })
    }

    /// Whether a style of the file above the shape at `at` names the cap of its line, which a read then gives the shape in place of the flat one of a line that names none (4).
    pub(crate) fn has_a_cap_above((res, at): (&Resolver<'_>, &SheetRef), sheet: &Sheet, steps: &mut u64) -> bool {
        let above = Above::of((res, at), sheet, (None, "LineCap"), Family::Line, steps);
        above.styles.iter().any(|style| style.sheet.cells.contains_key("LineCap"))
    }

    /// What the default style of the drawing names.
    fn said_by_default(&self, res: &Resolver<'_>, steps: &mut u64) -> &DefaultSays {
        self.default.get_or_init(|| DefaultSays::of(res.document(), steps))
    }
}

/// The stops of a gradient that `sheet` holds, if it holds any.
fn stops_of(sheet: &Sheet) -> Option<&Section> {
    let is_theirs = |held: &&Arc<Section>| held.name.as_str() == STOPS && held.ix.is_none() && !held.del && !held.rows.is_empty();
    sheet.sections.iter().find(is_theirs).map(|held| &**held)
}

/// Whether two gradients have the same stops. (The rows past them that a read deletes hold no cell and are not looked at.)
fn same_stops(a: &Section, b: &Section) -> bool {
    let same_row = |(a, b): (&Row, &Row)| OF_A_STOP.iter().all(|name| a.cells.get(*name).zip(b.cells.get(*name)).is_some_and(|(a, b)| same(a, b)));
    let [a, b] = [a, b].map(|section| section.rows.iter().map(|row| &**row).filter(|row| !row.del));
    a.clone().count() == b.clone().count() && a.zip(b).all(same_row)
}

/// Whether `cell` is a value and no more, as a reader makes the cells of a style.
fn is_plain(cell: &Cell) -> bool {
    matches!(cell.formula, FormulaSlot::Absent) && cell.value.as_ref().is_some_and(|value| !value.is_themed())
}

/// Whether two cells give the same value.
fn same(a: &Cell, b: &Cell) -> bool {
    match (number(a), number(b)) {
        (Some(a), Some(b)) => lengths::same(a, b),
        _ => match (&a.value, &b.value) {
            (Some(a), Some(b)) => a.text().eq_ignore_ascii_case(b.text()),
            _ => false,
        },
    }
}

fn number(cell: &Cell) -> Option<f64> {
    cell.value.as_ref()?.number()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/left_out/tests.rs"]
mod tests;
