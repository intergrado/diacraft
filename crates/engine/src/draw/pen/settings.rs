//! How a tool reads a stroke.

/// The farthest a stroke may tremble off its segment, or stand from its curve, when the caller gives no tolerance: a thirtieth of an inch, three screen points at the
/// default zoom.
pub(crate) const DEFAULT_TOLERANCE: f64 = 1.0 / 32.0;

/// How much a Freeform stroke is smoothed when the caller gives none, from 0 (the curve fitted as it is) to 1.
pub const DEFAULT_SMOOTHING: f64 = 0.5;

/// How a tool reads a stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Shift is held: a square or a circle, or a straight segment at a step of 45 degrees.
    pub shift: bool,
    /// How far the Pencil's stroke may tremble to the other side of its arc, and the curve of the Freeform stand from the stroke, in inches.
    pub tolerance: f64,
    /// How much the Freeform stroke is smoothed, 0 to 1.
    pub smoothing: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { shift: false, tolerance: DEFAULT_TOLERANCE, smoothing: DEFAULT_SMOOTHING }
    }
}
