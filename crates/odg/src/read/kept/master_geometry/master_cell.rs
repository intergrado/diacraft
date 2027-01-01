//! A cell of the frame of a master's shape that holds a formula.

use std::sync::Arc;

use diacraft_formula::Formula;

use crate::ext::frame_as_master::FrameCell;

/// A cell of the frame of a master's shape that holds a formula, which its instances inherit.
pub(in crate::read) struct MasterCell {
    pub(super) cell: FrameCell,
    pub(in crate::read) formula: Arc<Formula>,
    pub(in crate::read) unit: Option<Arc<str>>,
    /// The shapes of the master that the formula names by `Sheet.<id>!`.
    pub(in crate::read) names: Vec<u32>,
    /// The number that the formula gives on the master's shape.
    pub(in crate::read) value: Option<f64>,
}
