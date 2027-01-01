//! The base of each size class of a line end: a mark's unit `S` is its class's base plus the line's weight.

/// The base of size classes 0 to 6, in points: the 0 to 5, and class 6 at the 18 points.
pub const BASES_PT: [f64; 7] = [1.44, 1.8, 2.52, 3.24, 3.96, 9.0, 18.0];
