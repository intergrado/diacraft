//! The frame of a group that stands nowhere on the page, in its entry: no element of a `draw:g` with nothing in it says where the group is, so its entry holds the cells of its frame, each as the
//! group has it in the frame of the group round it.

use diacraft_doc::{Shape, Sheet};

use super::{GROUP_FRAME, GroupEntry};
use crate::write::elements::groups::is_more_than_a_number;
use crate::write::elements::own::stands_nowhere;

/// The cells that say where a group is and how large it is.
const PLACE: [&str; 4] = ["PinX", "PinY", "Width", "Height"];

impl GroupEntry {
    /// Whether the entry holds the frame of a group that stands nowhere on the page.
    pub(crate) fn holds_the_frame(&self) -> bool {
        PLACE.into_iter().all(|name| self.cells.contains_key(name))
    }

    /// Takes the numbers of the frame out of the entry of a group that its markup places, and says whether the entry held the frame of a group with nothing in it: another program put a shape in it since, so they are
    /// no longer where it is. A formula stays, which is held to what the markup says. **The entry of a group with members holds the formulas of its place and size, and none of their numbers**, so one that holds
    /// all four as formulas says nothing of an empty group, and is left as it is.
    pub(crate) fn drop_the_frame(&mut self) -> bool {
        let is_number = |entry: &GroupEntry, name: &str| entry.cells.get(name).is_some_and(|cell| !is_more_than_a_number(cell));
        if !self.holds_the_frame() || !PLACE.into_iter().any(|name| is_number(self, name)) {
            return false;
        }
        for name in GROUP_FRAME {
            if is_number(self, name) {
                self.cells.remove(name);
            }
        }
        true
    }
}

/// `native`, the sheet the reader makes of the group `shape` from its markup, without the cells of the frame when the group stands nowhere on the page.
pub(super) fn without_frame(shape: &Shape, mut native: Sheet) -> Sheet {
    if stands_nowhere(shape) {
        for name in GROUP_FRAME {
            native.cells.remove(name);
        }
    }
    native
}
