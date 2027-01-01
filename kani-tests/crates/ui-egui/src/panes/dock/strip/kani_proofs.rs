//! The part of a strip that stands for a folded pane (`part_of`).
//!
//! That the parts of a strip lie in it and follow one another, with no gap and none over another, is held by `the_parts_of_a_strip_follow_one_another` of the unit tests, which goes over every
//! strip to 4,000 points and every number of panes there are. A part is a product of a quotient of two numbers, which had no answer here in 300 seconds.
use super::*;

/// A strip that is shared among no panes is that of one: nothing is divided by 0.
#[kani::proof]
fn a_strip_of_no_panes_is_whole() {
    let area = Rect::from_min_size(pos2(200.0, 100.0), vec2(f32::from(kani::any::<u16>()), 34.0));
    assert!(part_of(area, Side::Top, 0, 0) == area);
}
