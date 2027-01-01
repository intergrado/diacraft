use super::*;

fn grey(level: u8) -> Rgb {
    Rgb { r: level, g: level, b: level }
}

#[test]
fn what_is_seen_at_a_place_is_the_topmost_colour_with_what_shows_through_it() {
    let mut place = Place::new(Point::ORIGIN);
    assert_eq!(place.ground(), Some(grey(255)), "the paper");
    // Black that hides two fifths of what is behind it, and then a grey that hides all.
    place.lay(Rgba { r: 0, g: 0, b: 0, a: 102 });
    assert!(!place.settled());
    assert_eq!(place.ground(), Some(grey(153)));
    place.lay(Rgba::rgb(100, 100, 100));
    assert!(place.settled());
    assert_eq!(place.ground(), Some(grey(60)));
    // What lies behind it is not seen.
    place.lay(Rgba::rgb(255, 0, 0));
    assert_eq!(place.ground(), Some(grey(60)));
}

#[test]
fn a_place_that_is_not_known_has_no_colour() {
    let mut place = Place::new(Point::ORIGIN);
    place.unknown = true;
    assert!(place.settled());
    assert_eq!(place.ground(), None);
}
