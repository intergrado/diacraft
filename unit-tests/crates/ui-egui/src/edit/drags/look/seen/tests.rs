use egui::{Rect as Area, pos2, vec2};

use super::*;

const FREE: [P; 2] = [(1.0, 0.0), (0.0, 1.0)];

/// A drawing area of 800 by 400 points that shows the page from its lower left corner on, at 100 points to the inch.
fn want() -> Want {
    let area = Area::from_min_size(pos2(0.0, 0.0), vec2(800.0, 400.0));
    Want { page: 1, page_rect: Area::from_min_size(pos2(0.0, -400.0), vec2(1_000.0, 800.0)), scale: 100.0, area, ppp: 1.0, max_side: 8_192.0 }
}

fn way(goes: [P; 2]) -> Way {
    Way { group: None, shapes: vec![1], goes }
}

fn on(covers: Coverage) -> Option<PartImage> {
    Some(PartImage { uv: Area::from_min_size(pos2(0.0, 0.0), vec2(1.0, 1.0)), covers })
}

#[test]
fn a_quarter_of_the_view_more_is_asked_for_round_the_places_that_the_shapes_come_from() {
    let ways = [way(FREE), way([(0.0, 0.0), (0.0, 1.0)])];
    let seen = Seen::round(&want(), &ways, (3.0, 1.0));
    assert_eq!(seen.reach, [Coverage { x0: -5.0, y0: -2.0, x1: 7.0, y1: 4.0 }, Coverage { x0: -2.0, y0: -2.0, x1: 10.0, y1: 4.0 }]);
    let parts = seen.parts(&View { to_px: kurbo::Affine::new([100.0, 0.0, 0.0, -100.0, 0.0, 400.0]), width: 800, height: 400 }, &ways);
    assert_eq!(parts[0].within, Rect::new(-500.0, 0.0, 700.0, 600.0));
}

#[test]
fn another_picture_is_needed_at_another_zoom_and_where_a_cut_shape_comes_in() {
    let (want, ways) = (want(), [way(FREE)]);
    let seen = Seen::round(&want, &ways, (0.0, 0.0));
    assert!(seen.is_at_the_zoom_of(&want));
    assert!(!seen.is_at_the_zoom_of(&Want { scale: 150.0, ..want }) && !seen.is_at_the_zoom_of(&Want { ppp: 2.0, ..want }));
    let (whole, cut) = ([on(Coverage { x0: 1.0, y0: 1.0, x1: 2.0, y1: 2.0 })], [on(seen.reach[0])]);
    for (what, parts, by, lacks) in [
        ("a whole shape goes anywhere", &whole, (90.0, 90.0), false),
        ("a cut shape within the margin", &cut, (1.9, -0.9), false),
        ("a cut shape past it", &cut, (2.1, 0.0), true),
        ("a cut shape past it upwards", &cut, (0.0, 1.1), true),
    ] {
        assert_eq!(seen.lacks(&want, &ways, parts, by), lacks, "{what}");
    }
    assert!(seen.lacks(&want, &ways, &[None], (30.0, 0.0)), "a shape that was not to be seen at all may come in");
}
