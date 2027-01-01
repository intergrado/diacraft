//! What draws one fitting: its measures, and how it is seen from the side and, for some, from above or from an end.

use super::path::{End, Step};
use super::sizes;

/// What draws one fitting.
pub(super) struct Figure {
    /// Its measures: the name of each `User` row and the formula of its length on the page.
    pub measures: Vec<(&'static str, String)>,
    /// As it is seen from the side, while `User.View` is 0.
    pub side: Look,
    /// As it is seen from above or from an end, in the order of `User.View` from 1.
    pub views: Vec<Look>,
}

/// A fitting seen one way, from `J`, the crossing of its axes.
pub(super) struct Look {
    /// How far its box goes from `J`: to the left, down, to the right and up.
    pub reach: [String; 4],
    pub outline: Vec<Step>,
    pub strokes: Vec<Step>,
    /// Its ends: the outlet, the inlet and the branches. Every look of a fitting has the same number of them, in the same order.
    pub ends: Vec<End>,
}

/// The outside of a socket at the size of the place `place`, on a pipe whose diameter the row `outside` holds.
pub(super) fn hub(outside: &str, place: &str) -> String {
    format!("User.{outside}+2*{}", sizes::read("W", place))
}

/// The measures of the run: the pipe's diameter, the outside of its sockets, as `hub` gives it, and their depth.
pub(super) fn run(hub: String) -> Vec<(&'static str, String)> {
    vec![("D", sizes::read("D", "N")), ("H", hub), ("S", sizes::read("S", "N"))]
}

/// The measures of a branch or a small end: those of its own size, and how much wider half of the run's pipe is than half of its own.
pub(super) fn branch(hub: String) -> Vec<(&'static str, String)> {
    vec![("DM", sizes::read("D", "M")), ("HM", hub), ("SM", sizes::read("S", "M")), ("Delta", "(User.D-User.DM)*0.5".to_owned())]
}
