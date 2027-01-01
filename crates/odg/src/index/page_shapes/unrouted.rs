//! The connectors of a page whose element holds no path, from the read of each to the end of the read.

use super::PageShapes;
use crate::report::Skew;

/// The `ID` of such a connector, and the skew its element says.
pub(super) type NoPath = (u32, Option<Box<Skew>>);

impl PageShapes {
    /// Notes the connector `id`, whose element holds no path and whose rows DiaCraft's data does not say, with the skew the element says.
    pub(crate) fn note_unrouted(&mut self, id: u32, skew: Option<Box<Skew>>) {
        self.unrouted.push((id, skew));
    }

    /// Takes out the connectors of [`note_unrouted`](Self::note_unrouted).
    pub(crate) fn take_unrouted(&mut self) -> Vec<NoPath> {
        std::mem::take(&mut self.unrouted)
    }
}
