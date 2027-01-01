//! Where the row goes that is added for an end at a place with no connection point.

use crate::draw::route::P;

/// Where the row goes that is added for an end at a place with no connection point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::draw::connect::connectors) enum NewRow {
    /// On the path of a connector or a line, at this place of its frame.
    OnPath(P),
    /// On the edge of any other shape or at the middle handle of a side of a box: a point that goes with its last end.
    OnBox,
}
