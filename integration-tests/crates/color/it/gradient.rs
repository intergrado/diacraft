//! The colour of a gradient at one place of it.

use diacraft_color::{Rgba, colour_between};

fn at(stops: &[(f64, Rgba)], t: f64) -> Rgba {
    colour_between(stops, |stop| *stop, t)
}

#[test]
fn a_stop_holds_its_colour_beyond_the_ends_and_two_at_one_place_make_a_hard_edge() {
    let (red, green, blue) = (Rgba::rgb(200, 0, 0), Rgba::rgb(0, 200, 0), Rgba::rgb(0, 0, 200));
    let stops = [(0.2, red), (0.6, green), (0.6, blue), (0.8, red)];
    assert_eq!((at(&stops, 0.0), at(&stops, 0.2), at(&stops, 1.0)), (red, red, red));
    assert_eq!(at(&stops, 0.4), Rgba::rgb(100, 100, 0));
    assert_eq!(at(&stops, 0.6), green);
    assert_eq!(at(&stops, 0.7), Rgba::rgb(100, 0, 100));
    assert_eq!(at(&[(0.5, red), (0.5, green)], 0.5), red);
    assert_eq!(at(&[(0.0, red), (0.5, green), (0.5, blue)], 0.5), blue, "the last stop's from its place on");
    assert_eq!((at(&[], 0.5), at(&[(0.9, green)], 0.1)), (Rgba::TRANSPARENT, green));
}
