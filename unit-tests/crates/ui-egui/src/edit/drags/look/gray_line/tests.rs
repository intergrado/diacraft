use super::*;

const FREE: [P; 2] = [(1.0, 0.0), (0.0, 1.0)];
const UP_ONLY: [P; 2] = [(0.0, 0.0), (0.0, 1.0)];

/// A line whose begin goes with a shape, from (0, 0) to (4, 2).
fn line(goes: [Option<[P; 2]>; 2]) -> GrayLine {
    GrayLine { id: 7, ends: [(0.0, 0.0), (4.0, 2.0)], goes }
}

fn path(points: &[P], style: PathStyle) -> ConnectorPath {
    ConnectorPath { points: points.to_vec(), standoff: (0.25, 0.25), style, hand_edited: false, editable: true }
}

#[test]
fn with_no_route_the_line_is_straight_from_the_end_that_stays() {
    assert_eq!(line([Some(FREE), None]).at((1.0, -2.0), None), [(1.0, -2.0), (4.0, 2.0)]);
    assert_eq!(line([None, Some(FREE)]).at((1.0, -2.0), None), [(0.0, 0.0), (5.0, 0.0)]);
    assert_eq!(line([Some(UP_ONLY), Some(FREE)]).at((1.0, 1.0), None), [(0.0, 1.0), (5.0, 3.0)], "each end goes as the locks of its shape let it");
}

#[test]
fn a_route_of_this_place_is_drawn_as_it_is_and_one_of_another_is_followed() {
    let corners = [(1.0, 0.0), (2.0, 0.0), (2.0, 2.0), (4.0, 2.0)];
    let laid = path(&corners, PathStyle::RightAngle);
    let line = line([Some(FREE), None]);
    assert_eq!(line.at((1.0, 0.0), Some(((1.0, 0.0), &laid))), corners);
    // Half an inch farther up: the begin goes, and the leg at it with the corner beside it.
    assert_eq!(line.at((1.0, 0.5), Some(((1.0, 0.0), &laid))), [(1.0, 0.5), (2.0, 0.5), (2.0, 2.0), (4.0, 2.0)]);
}

#[test]
fn a_curved_route_is_drawn_as_a_curve() {
    let laid = path(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (4.0, 2.0)], PathStyle::Curved);
    let drawn = line([Some(FREE), None]).at((0.0, 0.0), Some(((0.0, 0.0), &laid)));
    assert!(drawn.len() > 4, "{drawn:?}");
    assert_eq!((drawn.first(), drawn.last()), (Some(&(0.0, 0.0)), Some(&(4.0, 2.0))));
}
