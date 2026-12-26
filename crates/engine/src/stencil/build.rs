//! What every finisher of a built-in master shares.

mod cells;

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) use cells::put_shape_cell;
pub(in crate::stencil) use cells::{put, put_cell, put_row_cell};
