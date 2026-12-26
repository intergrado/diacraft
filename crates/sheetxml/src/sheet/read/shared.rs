//! The units a sharing reader has met, by the key of each: at most [`BUCKET_MAX`](crate::model::BUCKET_MAX) different units under one key.

use std::sync::Arc;

use diacraft_doc::{Section, Sheet};

use super::{SHARING_ENTRY_BYTES, SheetReader, SheetTally, Units};
use crate::model::cost::push_bytes;
use crate::model::one_copy::orders_alike;
use crate::model::{Twins, byvalue};
use crate::sheet::orders::Orders;
use crate::sheet::price::{self, POINTER_BYTES};

/// What a section that is gone was known by: no section is.
const GONE: usize = 0;

/// The units a sharing reader has met, by the key of each: at most [`BUCKET_MAX`](crate::model::BUCKET_MAX) different units under one key.
///
/// **The table keeps its entries out of the model's way**: every entry of it is in one of a few arrays that grow by doubling, and no entry is an
/// allocation of its own. A list of units under a key, and what a sheet's sections are known by, made as small allocations between the shapes' own, would leave holes between the model's
/// objects when the table is dropped at the end of the read, and a drawing of distinct shapes read with such a table is edited half again as slowly as the same read without it
/// (the model is the same size, and the work of the calculation is the same: the objects are farther apart).
///
/// **A unit keeps its key and its place whichever allocation stands in it** ([`SheetReader::hold_twins`]), so that what a unit is found by, and with it every charge of a read, is the same with
/// twins and without: a section of the table is known by its place there ([`known_by_place`]), and one that the table has no room for by its address.
pub(crate) struct Shared {
    sections: Units<Arc<Section>>,
    sheets: Units<SharedSheet>,
    /// What the key of a unit is held to: all of it, unless a test makes every key agree.
    key_mask: u64,
    /// What the sections of every sheet in the table are known by, one sheet after the other: a [`SharedSheet`] names its own.
    known: Vec<usize>,
}

/// A sheet a sharing reader has met, and where in [`Shared`]'s `known` its sections are.
struct SharedSheet {
    sheet: Arc<Sheet>,
    start: usize,
    len: usize,
}

/// How many units a sharing reader had met at a moment ([`SheetReader::units_met`]).
#[derive(Clone, Copy, Default)]
pub struct UnitsMet {
    sections: usize,
    sheets: usize,
}

impl Shared {
    /// A table whose keys are held to `key_mask`.
    pub(crate) fn with_key_mask(key_mask: u64) -> Shared {
        Shared { sections: Units::default(), sheets: Units::default(), key_mask, known: Vec::new() }
    }
}

impl SheetReader {
    /// The allocation a section just read is to be: the first equal one this reader has met, when it shares (`==` decides; a key only finds the candidates), and then what the
    /// section was charged is given back, but for its place in its sheet's list; or itself. `spent` is what the reader had charged before it began to read the section, and
    /// `before` the sections the sheet held before it. The second answer is what the section is known by ([`SheetTally::sections`]).
    pub(super) fn share_section(&mut self, section: Section, spent: u64, before: usize) -> (Arc<Section>, usize) {
        let Some(shared) = self.shared.as_ref() else { return (Arc::new(section), GONE) };
        let key = byvalue::section_key(&section) & shared.key_mask;
        let found = shared.sections.under(key).find(|(_, s)| ***s == section && orders_alike(&section, s));
        if let Some((section, known)) = found.map(|(place, s)| (Arc::clone(s), known_by_place(place))) {
            let cost = self.bytes_spent.saturating_sub(spent);
            // Its place in its sheet's list stays charged: that list is the sheet's.
            let slot = price::with_margin(push_bytes(before, POINTER_BYTES));
            self.give_bytes(cost.saturating_sub(slot));
            return (section, known);
        }
        let arc = Arc::new(section);
        let known = self.enter_section(key, &arc).unwrap_or_else(|| Arc::as_ptr(&arc).addr());
        (arc, known)
    }

    /// Enters a section that was not met, in the table of the units, when the table has room and the budget has the bytes of its entry (the table never refuses a read), and gives what it is known by.
    fn enter_section(&mut self, key: u64, section: &Arc<Section>) -> Option<usize> {
        if !self.shared.as_ref()?.sections.has_room(key) || self.take_bytes(SHARING_ENTRY_BYTES).is_err() {
            return None;
        }
        self.shared.as_mut()?.sections.enter(key, Arc::clone(section)).map(known_by_place)
    }

    /// The allocation a finished sheet is to be: the first equal one this reader has met, when it shares, and then what the sheet's children were charged is given back (`tally`
    /// holds it: the cells it holds and the places of its sections); or the sheet itself, which is then the one the later equal sheets are. A sheet is equal to another when
    /// its links, cells, attributes, kept nodes and slot are, and each of its sections is the very one the other holds in the same place (sections that are shared are
    /// compared by what they are known by, and a section that was not shared with its twin makes the sheets two). `tally` is the one every child of the sheet was read with.
    pub fn share_sheet(&mut self, sheet: Sheet, tally: &SheetTally) -> Arc<Sheet> {
        // A sheet with a section that no tally knows is not compared with any.
        let Some(shared) = self.shared.as_ref().filter(|_| tally.sections.len() == sheet.sections.len()) else { return Arc::new(sheet) };
        let key = byvalue::sheet_key(&sheet, &tally.sections) & shared.key_mask;
        let found = shared.sheets.under(key).map(|(_, other)| other).find(|other| {
            let theirs = other.start.checked_add(other.len).and_then(|end| shared.known.get(other.start..end)).unwrap_or(&[]);
            byvalue::sheets_written_alike(&other.sheet, theirs, &sheet, &tally.sections)
        });
        if let Some(found) = found.map(|other| Arc::clone(&other.sheet)) {
            self.give_bytes(tally.bytes);
            return found;
        }
        let room = shared.sheets.has_room(key);
        let arc = Arc::new(sheet);
        if room
            && self.take_bytes(SHARING_ENTRY_BYTES).is_ok()
            && let Some(shared) = self.shared.as_mut()
        {
            let (start, len) = (shared.known.len(), tally.sections.len());
            shared.known.extend_from_slice(&tally.sections);
            shared.sheets.enter(key, SharedSheet { sheet: Arc::clone(&arc), start, len });
        }
        arc
    }

    /// How many units the reader has met, for [`SheetReader::hold_twins`] to begin at.
    #[must_use]
    pub fn units_met(&self) -> UnitsMet {
        self.shared.as_ref().map(|shared| UnitsMet { sections: shared.sections.len(), sheets: shared.sheets.len() }).unwrap_or_default()
    }

    /// **Lets go of every unit and every order the reader has met**, for a caller that reads the parts of a document one at a time and keeps none: what it let go of is then held by no one, and a
    /// later unit that is equal to one of them is an allocation of its own. What they were charged is the caller's to give back ([`SheetReader::give_bytes`]).
    pub fn forget_units(&mut self) {
        if let Some(shared) = self.shared.as_mut() {
            *shared = Shared::with_key_mask(shared.key_mask);
        }
        self.orders = Orders::default();
    }

    /// **Holds each of `twins` in the place of the unit it stands for**, of the units met since `since`: what the caller let go of is then held by no one, and a later unit that is equal to one of
    /// them is the twin. No charge moves: what the units cost the budget is what they cost a read that has no twins, however often this is asked.
    pub fn hold_twins(&mut self, since: UnitsMet, twins: &Twins) {
        let Some(shared) = self.shared.as_mut() else { return };
        for section in shared.sections.since(since.sections) {
            if let Some(twin) = twins.sections.get(&Arc::as_ptr(section).addr()) {
                *section = Arc::clone(twin);
            }
        }
        for held in shared.sheets.since(since.sheets) {
            let Some(twin) = twins.sheets.get(&Arc::as_ptr(&held.sheet).addr()) else { continue };
            held.sheet = Arc::clone(twin);
            // A section that the table has no room for goes with the sheet that was read, and its address may be another's after it.
            let known = held.start.checked_add(held.len).and_then(|end| shared.known.get_mut(held.start..end)).unwrap_or_default();
            for known in known.iter_mut().filter(|known| known.is_multiple_of(2)) {
                *known = GONE;
            }
        }
    }
}

impl Default for Shared {
    fn default() -> Shared {
        Shared::with_key_mask(u64::MAX)
    }
}

/// What the section at `place` of the table is known by: an odd number, which the address of an allocation, by which a section that is not in the table is known, never is.
fn known_by_place(place: usize) -> usize {
    place.saturating_mul(2).saturating_add(1)
}
