//! The sizes of the Shapes window (`heights`, `Metrics::widest`, `Metrics::starting_width`).
use super::*;

/// `heights` for a band of **any** height, NaN and both infinities included: least <= first <= most, all finite, and the pane is no higher than half the band but for its least height.
#[kani::proof]
fn the_pane_above_or_below_the_drawing_opens_between_its_least_and_its_most() {
    let band: f32 = kani::any();
    let (first, least, most) = heights(band);
    assert!((least == LEAST_HEIGHT) & (least <= first) & (first <= most) & most.is_finite());
    assert!((first == STARTING_HEIGHT) | (first == most));
    assert!((most == least) | (most <= band * 0.5));
    kani::cover!(band.is_nan(), "a band of no height");
    kani::cover!((least < first) & (first < STARTING_HEIGHT), "a low band");
    kani::cover!(first == STARTING_HEIGHT, "a band with room");
}

/// `Metrics::starting_width` and `Metrics::widest` for a window of **any** finite width: the pane opens no narrower than its least and no wider than it may be made.
#[kani::proof]
fn the_pane_beside_the_drawing_opens_no_wider_than_it_may_be() {
    let screen: f32 = kani::any();
    kani::assume(screen.is_finite());
    let measures = if kani::any() { AT_100 } else { AT_125 };
    let (first, most) = (measures.starting_width(screen), Metrics::widest(screen));
    assert!((MIN_WIDTH <= first) & (first <= most) & (most <= MAX_WIDTH));
    kani::cover!(first == most, "a narrow window");
    kani::cover!((first == 258.0) & (most == MAX_WIDTH), "a wide window");
}
