//! The sheets a text inherits from.

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Lookup, Resolver, Sheet, SheetRef, Source, cell_info};

/// The sheets a text inherits from, the nearest first.
pub(super) struct Layers<'a> {
    pub(super) sheets: Vec<&'a Sheet>,
    /// Which of them is no style sheet: the master's shape, where there is one. (It comes after the styles of a link of the shape's own.)
    pub(super) master: Option<usize>,
}

impl<'a> Layers<'a> {
    /// Those above the rows of `section` of the sheet at `at`, whose cell `cell` is one of them. The root stands for a shape that no other gives a value.
    pub(super) fn of(res: &Resolver<'a>, at: &SheetRef, (section, cell): (&str, &str)) -> Layers<'a> {
        let (mut sheets, mut master) = (Vec::new(), None);
        for (source, sheet) in res.lookup_layers(at, cell_info(Some(section), cell).class).unwrap_or_default() {
            match source {
                Source::Local => continue,
                Source::Master(_) => master = Some(sheets.len()),
                _ => {}
            }
            sheets.push(sheet);
        }
        sheets.extend(res.style(0).map(|root| &*root.sheet));
        Layers { sheets, master }
    }

    /// Whether the nearest of them that gives the cell at `addr` a value, the one at the place `skipped` left out, gives one that `is_another` says yes to. A step for each sheet looked at.
    pub(super) fn give(&self, res: &Resolver<'a>, addr: &CellAddr, skipped: Option<usize>, is_another: fn(&Cell) -> bool, steps: &mut u64) -> bool {
        for (_, sheet) in self.sheets.iter().enumerate().filter(|(place, _)| Some(*place) != skipped) {
            *steps = steps.saturating_add(1);
            match res.lookup(sheet, addr) {
                Lookup::Deleted => return false,
                Lookup::Found(cell) if cell.value.is_some() => return is_another(cell),
                // A formula that is not worked out may come to any value.
                Lookup::Found(cell) if matches!(cell.formula, FormulaSlot::Local(_)) => return true,
                Lookup::Found(_) | Lookup::Missing => {}
            }
        }
        false
    }
}
