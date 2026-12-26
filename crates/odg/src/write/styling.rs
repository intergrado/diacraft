//! The automatic styles a save writes: the cells a restyle changes, shadows, gradients and hatches, dashes, the held graphic values of a new shape.

pub(super) mod dash;
pub(super) mod dash_back;
pub(crate) mod fx;
pub(super) mod gradient;
pub(super) mod held;
pub(super) mod left_out;
pub(super) mod line_before;
pub(super) mod line_ends;
pub(crate) mod shadow;
pub(crate) mod stylemap;
pub(super) mod styles;
pub(super) mod unseen;
