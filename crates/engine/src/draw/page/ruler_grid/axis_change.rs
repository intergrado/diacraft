//! What a call changes on one axis; `None` leaves a field as it is.

use super::{AxisSettings, GridKind, Subdivisions, same};

/// What a call changes on one axis; `None` leaves a field as it is. Lengths are drawing inches.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisChange {
    pub grid: Option<GridKind>,
    pub min_spacing: Option<f64>,
    pub grid_origin: Option<f64>,
    pub subdivisions: Option<Subdivisions>,
    pub ruler_zero: Option<f64>,
}

impl AxisChange {
    pub fn is_empty(&self) -> bool {
        *self == AxisChange::default()
    }

    /// Whether a ruler's zero is all the change moves.
    pub(crate) fn moves_only_the_zero(&self) -> bool {
        self.ruler_zero.is_some() && AxisChange { ruler_zero: None, ..*self }.is_empty()
    }

    /// The change with the grid following the ruler: an axis that moves its zero and names no grid origin takes the new zero as its
    /// origin when the two were equal before. An origin that was typed apart stays.
    pub(crate) fn with_grid_following(mut self, held: &AxisSettings) -> AxisChange {
        if self.grid_origin.is_none() && same(held.grid_origin, held.ruler_zero) {
            self.grid_origin = self.ruler_zero;
        }
        self
    }
}
