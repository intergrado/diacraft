//! Lengths of an outline: coordinates in inches that a formula of the box's `Width` and `Height` gives, for the outlines whose measures draw.io keeps in px whatever the size of the
//! box (a `folder`'s tab, a `module`'s jetties).
//!
//! **A length is held to the box by the formula**, `MIN(0.6,Width)`, as draw.io's code holds it each time it draws, so that the shape is the same in both programs after a resize.
//! The sums, the mirrors and the bounds of lengths are lengths again, each with its formula and the value it has in a box, both made from the same numbers of nine places. A length that
//! names neither side is a constant and no formula.

mod flat;
mod len;

use flat::Flat;
pub(in crate::model) use len::Len;
