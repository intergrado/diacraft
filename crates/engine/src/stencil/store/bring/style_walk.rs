//! One walk over style sheets for the `USE()` names they hold, with the styles seen kept for every sheet a call adds.

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{Links, Master, Sheet};
use diacraft_vsdx::sheet_use_names;

use super::super::Refusal;
use super::super::meter::Meter;
use super::StyleSheets;

/// The style sheets a walk has seen, the places still to visit, and the `USE()` names found.
pub(crate) struct StyleWalk<'a> {
    styles: &'a StyleSheets,
    seen: HashSet<u32>,
    pending: Vec<u32>,
    found: BTreeSet<String>,
}

impl<'a> StyleWalk<'a> {
    /// A walk of the style sheets of `styles`, with none seen yet.
    pub(crate) fn of(styles: &'a StyleSheets) -> StyleWalk<'a> {
        StyleWalk { styles, seen: HashSet::new(), pending: Vec::new(), found: BTreeSet::new() }
    }

    /// Adds the names that the `USE()` calls of `sheet` and of the styles it names, and those above them, give.
    pub(crate) fn add_sheet(&mut self, sheet: &Sheet) {
        // No meter is charged, so the walk never refuses.
        let _ = self.add_sheet_with(sheet, None);
    }

    /// Adds the names that the `USE()` calls of `sheet` and of the styles it names, and those above them, give, charging `meter` one for each style it visits.
    pub(super) fn add_sheet_charged(&mut self, sheet: &Sheet, meter: &mut Meter) -> Result<(), Refusal> {
        self.add_sheet_with(sheet, Some(meter))
    }

    /// Adds the names that the `USE()` calls of `master` give: those of its page sheet, of its shapes, however deep, and of the style sheets they name.
    pub(crate) fn add_master(&mut self, master: &Master) {
        self.add_sheet(&master.sheet);
        for (shape, _) in master.shapes.walk() {
            self.add_sheet(&shape.sheet);
        }
    }

    /// Adds the names that the `USE()` calls of `master` give, charging `meter` one for each style it visits.
    pub(super) fn add_master_charged(&mut self, master: &Master, meter: &mut Meter) -> Result<(), Refusal> {
        self.add_sheet_charged(&master.sheet, meter)?;
        for (shape, _) in master.shapes.walk() {
            self.add_sheet_charged(&shape.sheet, meter)?;
        }
        Ok(())
    }

    /// The names found since the last call, leaving none.
    pub(crate) fn take_found(&mut self) -> BTreeSet<String> {
        std::mem::take(&mut self.found)
    }

    /// The names found.
    pub(crate) fn into_found(self) -> BTreeSet<String> {
        self.found
    }

    fn add_sheet_with(&mut self, sheet: &Sheet, mut meter: Option<&mut Meter>) -> Result<(), Refusal> {
        sheet_use_names(sheet, &mut self.found);
        push_links(sheet.links, &mut self.seen, &mut self.pending);
        while let Some(id) = self.pending.pop() {
            let Some(style) = self.styles.by_id.get(&id) else { continue };
            crate::tally::stencil::style_visited();
            if let Some(charge) = meter.as_deref_mut() {
                charge.charge(1)?;
            }
            sheet_use_names(&style.sheet, &mut self.found);
            push_links(style.sheet.links, &mut self.seen, &mut self.pending);
        }
        Ok(())
    }
}

/// Pushes the style links of a sheet that this walk has not seen yet.
fn push_links(links: Links, seen: &mut HashSet<u32>, pending: &mut Vec<u32>) {
    for id in [links.line, links.fill, links.text].into_iter().flatten() {
        if id != 0 && seen.insert(id) {
            pending.push(id);
        }
    }
}
