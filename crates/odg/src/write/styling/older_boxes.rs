//! The markers of DiaCraft's own that the file holds in the box an earlier DiaCraft wrote. A held marker draws
//! every line that names it, so the width of such a line goes by that box, not by the one a new marker has.

use std::collections::BTreeSet;

use super::stylemap::{GRAPHIC, Op, Val};
use crate::read::styling::props::{MARKER_PREFIX, MarkBox, older_spread, own_marker, spread};
use crate::read::values::names::Ns;
use crate::read::values::units;
use crate::write::markup::scan::MarkerDef;
use crate::write::splice::styles::markers;

/// The points of an inch.
const POINTS: f64 = 72.0;

/// The names of the held markers that are in an older box.
#[derive(Clone, Debug, Default)]
pub(crate) struct OlderBoxes(BTreeSet<String>);

impl OlderBoxes {
    /// Whether a part of these bytes can hold a marker of DiaCraft's own at all.
    pub(crate) fn may_be_in(part: &[u8]) -> bool {
        part.windows(MARKER_PREFIX.len()).any(|at| at == MARKER_PREFIX.as_bytes())
    }

    /// Takes note of the markers a part holds.
    pub(crate) fn note(&mut self, held: &[MarkerDef]) {
        for marker in held {
            if own_marker(&marker.name).is_some_and(|n| MarkBox::of(n, marker.view_box.as_deref()) == MarkBox::Older) {
                self.0.insert(marker.name.clone());
            }
        }
    }

    /// The box of the marker called `name` as the save will have it: an older one that the file holds, else the current one.
    pub(crate) fn of_name(&self, name: &str) -> MarkBox {
        if self.0.contains(name) { MarkBox::Older } else { MarkBox::Current }
    }

    /// The box of the marker of number `n` where it is not known which marker draws the line: the older one when the file holds such a marker of the number.
    pub(crate) fn of_number(&self, n: u32) -> MarkBox {
        if self.0.iter().any(|name| own_marker(name) == Some(n)) { MarkBox::Older } else { MarkBox::Current }
    }

    /// `width`, worked out by the current spread of its number, as the marker called `name` takes it.
    pub(crate) fn width(&self, name: &str, width: f64) -> f64 {
        let older = || {
            let n = own_marker(name).filter(|_| self.0.contains(name))?;
            Some(width * older_spread(n)? / spread(n)?)
        };
        older().unwrap_or(width)
    }

    /// Writes each width in `ops` of a marker in an older box by that box. The widths must be ones a save worked out, never ones held from the file.
    pub(crate) fn fit(&self, ops: &mut [Op]) {
        if self.0.is_empty() {
            return;
        }
        for (marker, width) in [("marker-start", "marker-start-width"), ("marker-end", "marker-end-width")] {
            let named = ops.iter().find(|op| op.prop == GRAPHIC && op.ns == Ns::Draw && op.local == marker);
            let name = match named.map(|op| &op.val) {
                Some(Val::Text(name)) if self.0.contains(name) => name.clone(),
                _ => continue,
            };
            for op in ops.iter_mut().filter(|op| op.prop == GRAPHIC && op.ns == Ns::Draw && op.local == width) {
                if let Val::Text(text) = &op.val
                    && let Some(wide) = units::length(text)
                {
                    op.val = Val::Text(markers::points_text(self.width(&name, wide.inches * POINTS)));
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/older_boxes/tests.rs"]
mod tests;
