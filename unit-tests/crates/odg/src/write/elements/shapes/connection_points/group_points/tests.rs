use super::*;

const BOX: (f64, f64, f64, f64) = (2.0, 1.0, 6.0, 3.0);

fn at(x: f64, y: f64) -> GluePoint {
    share_of(&GroupPoint { row: 0, place: (x, y), way: None }, BOX)
}

#[test]
fn a_place_is_a_share_of_the_box_from_its_lower_left_corner() {
    assert_eq!((at(2.0, 1.0).x, at(2.0, 1.0).y), (0.0, 0.0));
    assert_eq!((at(5.0, 3.0).x, at(5.0, 3.0).y), (0.75, 1.0));
    // A place outside of the box is a share outside of 0 to 1.
    assert_eq!((at(8.0, 0.0).x, at(8.0, 0.0).y), (1.5, -0.5));
}

#[test]
fn a_box_with_no_width_has_its_places_in_its_middle() {
    let point = share_of(&GroupPoint { row: 0, place: (2.0, 2.0), way: None }, (2.0, 1.0, 2.0, 3.0));
    assert_eq!((point.x, point.y), (0.5, 0.5));
}

#[test]
fn a_way_that_a_turn_leaves_beside_an_axis_is_along_it() {
    let way = |way| share_of(&GroupPoint { row: 0, place: (2.0, 2.0), way: Some(way) }, BOX).way;
    assert_eq!(way((1.0, 1e-17)), Some((1.0, 0.0)));
    assert_eq!(way((-1e-17, -2.0)), Some((0.0, -2.0)));
    assert_eq!(way((1.0, 1.0)), Some((1.0, 1.0)));
}

#[test]
fn a_row_lies_at_its_number_only_on_the_side_libreoffice_gives_the_number() {
    // The fixed map: row 0 the top, row 1 the left side, row 2 the bottom, row 3 the right side.
    let sides = [at(4.0, 3.0), at(2.0, 2.0), at(4.0, 1.0), at(6.0, 2.0)];
    for (row, point) in (0u32..).zip(&sides) {
        for asked in 0..6 {
            assert_eq!(lies_at_its_number(asked, point, None), asked == row, "row {asked} on the side of row {row}");
        }
    }
    // A group whose entry says the sides its rows are on.
    let glue = Some(GroupGlue::Sides([3, 1, 2, 0]));
    assert!(lies_at_its_number(0, &sides[1], glue) && lies_at_its_number(3, &sides[0], glue));
    assert!(!lies_at_its_number(0, &sides[0], glue));
    // A place beside the middle of a side is no standard point.
    assert!(!lies_at_its_number(0, &at(4.1, 3.0), None));
}
