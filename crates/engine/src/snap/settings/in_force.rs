//! The snap strengths the commands of a thread read: those of the session whose command runs, and the defaults outside one.

use std::cell::Cell;

use super::Strength;

thread_local! {
    static IN_FORCE: Cell<Strength> = const { Cell::new(Strength::DEFAULT) };
}

/// The strengths in force until it is dropped, which puts back those before it.
pub(crate) struct InForce(Strength);

impl InForce {
    /// Puts `strength` in force.
    pub(crate) fn enter(strength: Strength) -> InForce {
        InForce(IN_FORCE.replace(strength))
    }

    /// Changes what is in force to `strength`, for a command that sets the strengths of the session it runs in.
    pub(crate) fn change(strength: Strength) {
        IN_FORCE.set(strength);
    }

    /// The strengths in force.
    pub(crate) fn current() -> Strength {
        IN_FORCE.get()
    }
}

impl Drop for InForce {
    fn drop(&mut self) {
        IN_FORCE.set(self.0);
    }
}
