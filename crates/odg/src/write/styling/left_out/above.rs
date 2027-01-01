//! What stands above a shape in the drawing, and what the styles of the file say there.

use diacraft_doc::{Cell, CellAddr, Family, FormulaSlot, Links, Lookup, Resolver, RowKey, Sheet, SheetRef, Source, Style, cell_info};

use super::default_says::DefaultSays;
use super::{number, same};
use crate::write::styling::gradient::SWITCH;

/// The most style sheets of one chain that are looked at.
const MOST_SHEETS: usize = 64;

/// What stands above a shape for the cells of one family.
pub(super) struct Above<'a> {
    /// The sheets that the shape takes such a cell from in the drawing, the nearest first.
    pub shown: Vec<&'a Sheet>,
    /// The styles of the file that its own style names, and those above them.
    pub styles: Vec<&'a Style>,
    pub root: Option<&'a Sheet>,
}

impl<'a> Above<'a> {
    /// Finds the sheets, each a step. (The cells of a look that are then asked are a few, whatever the shape holds.)
    pub(super) fn of(
        (res, at): (&Resolver<'a>, &SheetRef),
        sheet: &Sheet,
        (section, cell): (Option<&str>, &str),
        family: Family,
        steps: &mut u64,
    ) -> Above<'a> {
        let layers = res.lookup_layers(at, cell_info(section, cell).class).unwrap_or_default();
        let shown = layers.into_iter().filter(|(source, _)| !matches!(source, Source::Local)).map(|(_, sheet)| sheet).collect();
        let link_of = |links: &Links| match family {
            Family::Fill => links.fill,
            Family::Line => links.line,
            Family::Text => links.text,
        };
        let (mut styles, mut link) = (Vec::new(), link_of(&sheet.links));
        while let Some(style) = link.filter(|id| *id != 0 && styles.len() < MOST_SHEETS).and_then(|id| res.style(id)) {
            styles.push(&**style);
            link = link_of(&style.sheet.links);
        }
        let mut above = Above { shown, styles, root: res.style(0).map(|style| &*style.sheet) };
        *steps = steps.saturating_add(above.len());
        // (One that no file gave is an empty common style in the file it is saved into, and says nothing.)
        above.styles.retain(|style| style.ext.get().is_some());
        above
    }

    /// How many sheets are looked at for a cell, with the root.
    pub(super) fn len(&self) -> u64 {
        (self.shown.len() as u64).saturating_add(self.styles.len() as u64).saturating_add(1)
    }

    /// Whether a style of the file says `cell`, the shape's own at `at`, while the shape shows another value without it.
    pub(super) fn leaves_out(&self, res: &Resolver<'a>, at: (Option<&str>, &str), cell: &Cell, default: &DefaultSays) -> bool {
        let addr = match at.0 {
            Some(section) => CellAddr::in_row(section, None, RowKey::Ix(0), at.1),
            None => CellAddr::direct(at.1),
        };
        let mut nearest = self.shown.iter().filter_map(|sheet| value_at(res, sheet, &addr));
        if nearest.next().is_none_or(|held| same(held, cell)) {
            return false;
        }
        self.styles.iter().any(|style| says(res, &style.sheet, &addr, cell))
            || default.names(at) && self.root.is_some_and(|root| says(res, root, &addr, cell))
    }
}

/// The cell of `sheet` at `addr`, where it gives a value or a formula.
fn value_at<'a>(res: &Resolver<'a>, sheet: &'a Sheet, addr: &CellAddr) -> Option<&'a Cell> {
    match res.lookup(sheet, addr) {
        Lookup::Found(cell) if cell.value.is_some() || matches!(cell.formula, FormulaSlot::Local(_)) => Some(cell),
        _ => None,
    }
}

/// Whether the style sheet `sheet` says the value of `cell`. A solid fill says that there is no gradient, too, and the sheet need not hold that.
fn says<'a>(res: &Resolver<'a>, sheet: &'a Sheet, addr: &CellAddr, cell: &Cell) -> bool {
    match value_at(res, sheet, addr) {
        Some(held) => same(held, cell),
        None => *addr == CellAddr::direct(SWITCH) && number(cell) == Some(0.0) && value_at(res, sheet, &CellAddr::direct("FillPattern")).is_some(),
    }
}
