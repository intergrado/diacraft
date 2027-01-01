//! The thread that opens, saves, exports or prints a drawing, with a stack that holds the deepest drawing that is read.

use std::io;

/// The stack of such a thread, as the first thread of the Windows programs has (`.cargo/config.toml`), where Rust's own 2 MiB would be the least of any thread of the program. Only address space is
/// kept for it: a page of it takes memory when it is first used, and the thread ends with its work.
const STACK: usize = 8 * 1024 * 1024;

/// Runs `body` on a thread of its own, named `name`, for work that reads or writes a drawing. A thread that will not start is the `Err`.
pub(crate) fn spawn(name: &str, body: impl FnOnce() + Send + 'static) -> io::Result<()> {
    std::thread::Builder::new().name(name.to_owned()).stack_size(STACK).spawn(body).map(|_| ())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/host/file_thread/tests.rs"]
mod tests;
