//! The step of an arrow key for a guide that is neither level nor upright (`slanted_step`).
use super::*;

/// `slanted_step` for **any** zoom, NaN and both infinities included: one of the six steps read, that of the last zoom of the six that is not above it, and of the first under that. So a key never
/// moves a guide by nothing, or by no number.
#[kani::proof]
#[kani::unwind(8)]
fn an_arrow_key_moves_a_slanted_guide_by_the_step_of_the_zoom_below() {
    let zoom: f64 = kani::any();
    let step = slanted_step(zoom);
    assert!(step.is_finite() & (step > 0.0));
    let mut wanted = SLANTED_STEPS[0].1;
    for (from, step) in SLANTED_STEPS {
        if zoom >= from - SAME_ZOOM {
            wanted = step;
        }
    }
    assert!(step == wanted);
    kani::cover!(zoom.is_nan(), "no zoom");
    kani::cover!((zoom < 4.0) & (step == 1.0 / 960.0), "a hair under 400 %");
    kani::cover!(step == 3.0 / 176.0, "150 %");
}
