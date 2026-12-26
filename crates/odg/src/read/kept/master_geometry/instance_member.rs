//! A member of an instance of a master whose frame inherits formulas.

use std::sync::Arc;

use super::master_frame::MasterFrame;
use crate::ext::frame_as_master::NamedCells;

/// A member of an instance of a master whose frame inherits formulas, which another member that lost its link to the master may leave without the shape that they name.
pub(in crate::read) struct InstanceMember {
    /// The `ID` of the member on the page.
    pub(in crate::read) id: u32,
    /// The shape of the master that the member stands for, or stood for.
    pub(in crate::read) frame: Arc<MasterFrame>,
    /// The cells that inherit.
    pub(in crate::read) cells: NamedCells,
    /// Whether the member is linked to the shape of the master still.
    pub(in crate::read) linked: bool,
}
