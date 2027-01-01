//! One step of the line that a stroke of the icon editor draws, by whole numbers.

/// One step of a line that goes `wide` points across and `-high` down, each a step of `way`: from the point `at`, with the `error` that says how far the line is from it. → the next point and its
/// error. The line begins with the error `wide + high`.
pub(super) fn line_step(at: (i32, i32), error: i32, (wide, high): (i32, i32), way: (i32, i32)) -> ((i32, i32), i32) {
    let ((mut x, mut y), mut left) = (at, error);
    let twice = 2 * error;
    if twice >= high {
        left += high;
        x += way.0;
    }
    if twice <= wide {
        left += wide;
        y += way.1;
    }
    ((x, y), left)
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/stencils/shapes_window/icon_editor/line_step/kani_proofs.rs"]
mod kani_proofs;
