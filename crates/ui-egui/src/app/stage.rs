//! The places of the window's work where a test's probe runs.

/// Where a [`Probe`](super::Probe) runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage<'a> {
    /// At the start of drawing a frame.
    Frame,
    /// At the start of handling a control request, with its method.
    Request(&'a str),
    /// Before a command of a control request runs in a drawing that is not in front, with the command's id: that drawing is in the window's fields.
    Behind(&'a str),
    /// Inside a panel's contents, in the middle of drawing the frame: `top_bar`, `status_bar` or `canvas`.
    Panel(&'a str),
}
