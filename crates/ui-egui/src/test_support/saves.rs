//! Where the window makes the files of its saves. In the program each has a thread.

/// Whether the frame that starts a save makes its file itself: the program never does.
pub(crate) fn run_in_the_frame() -> bool {
    false
}
