//! A thread with a small stack, for a test that a reader or a walk of a drawing holds little on each level of its groups.

/// The stack a test of the deepest nesting runs on, in bytes: half of the 1 MiB that a browser's page gives its thread, and a quarter of the 2 MiB of a thread that Rust starts. A debug build with no
/// incremental cache holds more on each level than one with it, so a level that grows is found on this stack and not by a person's file.
pub const SMALL_STACK: usize = 512 * 1024;

/// `f` run to its end on a thread of [`SMALL_STACK`] bytes ([`on_stack`]).
pub fn on_small_stack<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    on_stack(SMALL_STACK, f)
}

/// `f` run to its end on a thread of `bytes` of stack. Work that needs more ends the process, which is the failure of the test.
#[expect(clippy::expect_used, reason = "test support: a thread that will not start fails the test that asked for it")]
pub fn on_stack<T: Send>(bytes: usize, f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        let run = std::thread::Builder::new().stack_size(bytes).spawn_scoped(scope, f).expect("a thread starts");
        run.join().unwrap_or_else(|why| std::panic::resume_unwind(why))
    })
}
