//! Connectors: their routes, their ends and glue, the connection points and perimeters they meet, ends on other connectors, line ends, the
//! places of their labels, the outlines along them and the numbers their file gives them.

pub mod block;

pub(super) mod arrows;
pub(super) mod diamond_fit;
pub(super) mod edges;
pub(super) mod ends;
pub(super) mod labels;
pub(super) mod onto;
pub(super) mod perimeter;
pub(super) mod points;
pub(super) mod route;

mod file_lines;
