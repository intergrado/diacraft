//! Where the window makes the files of its saves in a test: in the frame that starts the save, so that the frame after a Save sees the file, and what a test arranged on its own thread (a folder that
//! is not confirmed, a count of the files made) is there. A test that holds a save gives the window a gate (`with_save_hold`), and has the program's threads.

/// Whether the frame that starts a save makes its file itself, in a window with no gate.
pub(crate) fn run_in_the_frame() -> bool {
    true
}
