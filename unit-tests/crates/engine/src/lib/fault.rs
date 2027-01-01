//! Faults a test asks for: a failure put into the next refit of a group, to show that a failure of a group's own refit is said and not swallowed,
//! and what a test does while an employee import runs, such as asking it to stop.

use std::cell::{Cell, RefCell};

thread_local! {
    /// Makes the next group's refit fail, for the test of what a failure comes to.
    static FAIL_NEXT: Cell<bool> = const { Cell::new(false) };
    /// What a test does each time an employee import has placed a position.
    static AT_POSITION: RefCell<Hook> = const { RefCell::new(None) };
    /// What a test does each time an employee import is about to lay a page out.
    static AT_LAYOUT: RefCell<Hook> = const { RefCell::new(None) };
}

type Hook = Option<Box<dyn FnMut()>>;

/// Makes the next group's refit fail, for the test of what a failure comes to.
pub(crate) fn arm_refit_fail() {
    FAIL_NEXT.with(|c| c.set(true));
}

/// Whether the next group's refit fails: the armed failure is taken away.
pub(crate) fn refit_fails() -> bool {
    FAIL_NEXT.with(|c| c.replace(false))
}

/// Runs `hook` each time an employee import on this thread has placed a position.
pub(crate) fn at_each_position(hook: Box<dyn FnMut()>) {
    AT_POSITION.with(|at| *at.borrow_mut() = Some(hook));
}

/// Runs `hook` each time an employee import on this thread is about to lay a page out.
pub(crate) fn at_each_layout(hook: Box<dyn FnMut()>) {
    AT_LAYOUT.with(|at| *at.borrow_mut() = Some(hook));
}

/// An employee import has placed a position.
pub(crate) fn position_placed() {
    run(&AT_POSITION);
}

/// An employee import is about to lay a page out.
pub(crate) fn page_laying_out() {
    run(&AT_LAYOUT);
}

fn run(hook: &'static std::thread::LocalKey<RefCell<Hook>>) {
    hook.with(|at| {
        if let Some(hook) = at.borrow_mut().as_mut() {
            hook();
        }
    });
}
