//! **The scales a read or a save works with**, for the few places that hold a length on paper against one of the drawing: how far another program's rounding moves a place, and the paddings a
//! save works out from the size of a shape. A read and a save run on one thread.

use std::cell::Cell;

use super::scale::Scale;

/// The most steps a hundredth of a millimetre is cut into.
const MOST_STEPS: f64 = 1.0e6;

/// What a division of two whole numbers may be off by, and be a whole number.
const NOISE: f64 = 1.0e-6;

thread_local! {
    /// How many times longer the lengths of the drawing are than those of the file read, and than those of the file made.
    static FACTORS: Cell<(f64, f64)> = const { Cell::new((1.0, 1.0)) };
    /// The same against the paper that the file read is on, which is the first of [`FACTORS`] but for a save: a file with no scale is on paper as it is, whatever the drawing's scale is by then.
    static OF_OWN_PAPER: Cell<f64> = const { Cell::new(1.0) };
}

/// While it lives, the scales are the ones it was made with; the ones before it come back when it ends.
#[must_use]
pub(crate) struct InForce {
    before: (f64, f64),
    before_of_own_paper: f64,
}

impl InForce {
    /// The scale of the file read, and that of the file made.
    pub(crate) fn new(read: Option<Scale>, made: Option<Scale>) -> InForce {
        let factor = |scale: Option<Scale>| scale.map_or(1.0, Scale::factor);
        InForce { before: FACTORS.replace((factor(read), factor(made))), before_of_own_paper: OF_OWN_PAPER.replace(factor(read)) }
    }

    /// Says that the file read is on paper of the scale `own`, where that is not the one its lengths are read by.
    pub(crate) fn of_a_file_on(self, own: Option<Scale>) -> InForce {
        OF_OWN_PAPER.set(own.map_or(1.0, Scale::factor));
        self
    }
}

impl Drop for InForce {
    fn drop(&mut self) {
        FACTORS.set(self.before);
        OF_OWN_PAPER.set(self.before_of_own_paper);
    }
}

/// `length` of the paper of the file read, in the lengths of the drawing.
pub(crate) fn of_paper(length: f64) -> f64 {
    length * FACTORS.get().0
}

/// `length` of the drawing on the paper of the file read.
pub(crate) fn on_paper_read(length: f64) -> f64 {
    length / FACTORS.get().0
}

/// `length` of the drawing on the paper that the file read is on.
pub(crate) fn on_own_paper(length: f64) -> f64 {
    length / OF_OWN_PAPER.get()
}

/// `length` of the drawing on the paper of the file made.
pub(crate) fn on_paper(length: f64) -> f64 {
    length / FACTORS.get().1
}

/// `count` parts of a length on the paper of the file made, of which there are `parts`, in the lengths of the drawing. The whole numbers are multiplied before they are divided, so that the
/// change of the file to paper finds the fraction again and not one beside it.
pub(crate) fn of_paper_made(count: f64, parts: f64) -> f64 {
    let factor = FACTORS.get().1;
    if factor < 1.0 { count / (parts * (1.0 / factor)) } else { count * factor / parts }
}

/// Whether the settings of the file made say a scale.
pub(crate) fn made_has_a_scale() -> bool {
    FACTORS.get().1 != 1.0
}

/// How many steps a hundredth of a millimetre of the drawing is cut into, so that a point held in whole steps is as exact on the paper of the file made, and of the file read, as a hundredth of a
/// millimetre there: 20 in a drawing of 20 to 1, and one in a drawing that is no larger on paper than it is.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number of steps is held between one and the most")]
pub(crate) fn steps_in_a_hundredth() -> u32 {
    let (read, made) = FACTORS.get();
    // (Twenty is a shade more than one over a twentieth.)
    let steps = (1.0 / read.min(made) - NOISE).ceil();
    if steps.is_finite() { steps.clamp(1.0, MOST_STEPS) as u32 } else { 1 }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/paper/in_force/tests.rs"]
mod tests;
