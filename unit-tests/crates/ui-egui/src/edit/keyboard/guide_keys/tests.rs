//! The step of an arrow key for a guide that is neither level nor upright, by the zoom.

use super::*;

#[test]
fn a_slanted_guides_step_is_the_one_read_at_the_zoom_or_at_the_nearest_below() {
    for (percent, step) in [
        (5.0, 1.0 / 60.0),
        (50.0, 1.0 / 60.0),
        (74.0, 1.0 / 60.0),
        (75.0, 1.0 / 88.0),
        (100.0, 1.0 / 48.0),
        (149.0, 1.0 / 48.0),
        (150.0, 3.0 / 176.0),
        (200.0, 1.0 / 48.0),
        (300.0, 1.0 / 48.0),
        (400.0, 1.0 / 960.0),
        (999.0, 1.0 / 960.0),
    ] {
        assert_eq!(slanted_step(percent / 100.0), step, "{percent} %");
    }
}
