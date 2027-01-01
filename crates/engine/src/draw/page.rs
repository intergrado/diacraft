//! A page: its size, setup, paper, grid and rulers, fit and scale, index and layers.

pub mod layers;
pub mod paper;
pub mod ruler_grid;
pub(crate) mod spaces;

pub(crate) mod auto_size;
pub(super) mod changed_shapes;
pub(crate) mod counted_ids;
pub(crate) mod drop_scale;
pub(super) mod fit_drawing;
pub(crate) mod handwriting;
pub(crate) mod off_page;
pub(crate) mod page_add;
pub(super) mod page_fit;
pub(crate) mod page_index;
pub(super) mod page_setup;
pub(crate) mod page_sized;
pub(super) mod pages;
pub(crate) mod subprocess;
pub(super) mod written;
