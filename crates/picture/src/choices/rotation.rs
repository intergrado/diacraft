//! The turns of a picture.

/// How a picture is turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rotation {
    /// Not turned.
    None,
    /// A quarter turn counterclockwise.
    Left,
    /// A quarter turn clockwise.
    Right,
}
