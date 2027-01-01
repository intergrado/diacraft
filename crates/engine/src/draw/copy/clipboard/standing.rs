//! Whether a copy came from a cut, whether its shapes still stand and whether they are patterns: what a paste asks before it says where the copies go (`Clipboard`).

use std::collections::HashSet;

use diacraft_doc::Document;

use super::paste_scale::paste_ratio;
use super::{Clipboard, Entry, each_shape};
use crate::draw::{Problem, back_on_page, read_setup, scan};
use crate::stencil::Pattern;

impl Clipboard {
    /// Whether it holds patterns alone, as `stencil.copy` and `master.cut` leave them: every shape stands for a master that is a fill pattern, a line pattern or a line end.
    pub fn holds_patterns(&self) -> bool {
        let is_pattern = |entry: &Entry| {
            let master = entry.shape.master.and_then(|id| self.contents.masters.iter().find(|master| master.id == id));
            master.and_then(|master| master.pattern_flags).and_then(Pattern::of_flags).is_some()
        };
        !self.is_empty() && self.contents.entries.iter().all(is_pattern)
    }

    /// The same copy, marked as one a Cut filled, with `size`, the width and height of the page before the Cut, in its drawing units.
    pub(crate) fn cut(mut self, size: (f64, f64)) -> Clipboard {
        self.from_cut = Some(size);
        self
    }

    /// Whether `selected` names exactly the shapes this copy was made of, in any order and with repeats: a copy read from another
    /// drawing has no originals here.
    pub(crate) fn stands_on(&self, selected: &[u32]) -> bool {
        if self.contents.foreign.is_some() || selected.is_empty() {
            return false;
        }
        let named = &self.contents.named;
        // More ids than the copy holds cannot be exactly them, and are not sorted.
        if selected.len() < named.len() {
            return false;
        }
        let mut sorted = selected.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        sorted == *named
    }

    /// Whether a paste of this copy with no place on page `page` of `doc` goes to the old place of its shapes. Any paste on a page other
    /// than the one of the last paste does, and before any paste: of shapes copied in another drawing, on another page than they were copied from, and on their
    /// own page after a Cut, while none of them stands there.
    pub(crate) fn goes_to_old_place(&self, doc: &Document, page: u32) -> Result<bool, Problem> {
        if let Some((last_page, _)) = self.last {
            return Ok(last_page != page);
        }
        if !self.is_of_page(page) {
            return Ok(true);
        }
        Ok(self.from_cut.is_some() && !self.still_stands(doc, page)?)
    }

    /// Whether the shapes were copied from page `page` of this drawing.
    fn is_of_page(&self, page: u32) -> bool {
        !self.is_foreign() && page == self.source_page()
    }

    /// The box round the copies where such a paste puts them, in the drawing units of the page: (left, bottom, right, top). That is where the shapes were, taken
    /// to a page of another scale as the paste takes them, or, where Auto Size took away their sheet of their own page, the same place of a
    /// sheet that is there. `None` for every other paste. A window asks before it pastes, since it alone knows what is in view.
    pub fn old_place(&self, doc: &Document, page: u32) -> Result<Option<(f64, f64, f64, f64)>, Problem> {
        if !self.goes_to_old_place(doc, page)? {
            return Ok(None);
        }
        let (left, bottom, right, top) = self.bounds();
        if !self.is_of_page(page) {
            let by = paste_ratio(doc, page, self);
            return Ok(Some((left * by, bottom * by, right * by, top * by)));
        }
        let (dx, dy) = back_on_page(doc, page, self, (0.0, 0.0));
        Ok(Some((left + dx, bottom + dy, right + dx, top + dy)))
    }

    /// Whether a Cut of this copy made the page bigger, and its first paste there goes to the middle of the view: only on the page the shapes
    /// were cut from, before a paste there, and while none of them stands there. A page is bigger when it is wider or higher than before the Cut by more than a
    /// millionth of an inch.
    pub fn cut_made_the_page_bigger(&self, doc: &Document, page: u32) -> bool {
        let Some((width, height)) = self.from_cut else { return false };
        if !self.is_of_page(page) || self.last_shift(page).is_some() {
            return false;
        }
        if !matches!(self.still_stands(doc, page), Ok(false)) {
            return false;
        }
        let Ok(setup) = read_setup(doc, page) else { return false };
        let grown = |now: f64, before: f64| now > before + 1.0e-6 * setup.units_per_inch;
        grown(setup.drawing_width, width) || grown(setup.drawing_height, height)
    }

    /// Whether any shape on the clipboard still stands on `page` of `doc`, members of groups included.
    fn still_stands(&self, doc: &Document, page: u32) -> Result<bool, Problem> {
        let mut wanted: HashSet<u32> = HashSet::new();
        for entry in &self.contents.entries {
            each_shape(&entry.shape, |shape| {
                if !shape.del {
                    wanted.insert(shape.id);
                }
                Ok(())
            })?;
        }
        if wanted.is_empty() {
            return Ok(false);
        }
        Ok(!scan::scan(doc, page, &wanted)?.found.is_empty())
    }
}
