//! A shape a move named that its locks held on an axis the move asked for.

use super::MoveLock;

/// A shape a move named that its locks held on an axis the move asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub id: u32,
    /// The name the shape is shown by (its name, else `Sheet.<ID>`).
    pub name: String,
    /// The axes its locks held.
    pub axes: MoveLock,
    /// Whether it did not move at all.
    pub stayed: bool,
    /// Whether it is a phase named without its flowchart, which keeps its place whatever its locks say.
    pub phase: bool,
}

impl Held {
    /// The words for one shape held: "Sheet.4 is locked against moving left and right, so it moved up or down only".
    pub(super) fn words(&self) -> String {
        let (name, words) = (&self.name, self.axes.words());
        match (self.stayed, self.axes.x, self.axes.y) {
            (true, ..) | (false, true, true) => {
                // i18n: words = left and right | up and down | in any direction
                format!(crate::said!("{name} is locked against moving {words}, so it was left where it was"), name = name, words = words)
            }
            (false, true, false) => {
                // i18n: words = left and right
                format!(crate::said!("{name} is locked against moving {words}, so it moved up or down only"), name = name, words = words)
            }
            (false, false, _) => {
                // i18n: words = up and down
                format!(crate::said!("{name} is locked against moving {words}, so it moved left or right only"), name = name, words = words)
            }
        }
    }
}
