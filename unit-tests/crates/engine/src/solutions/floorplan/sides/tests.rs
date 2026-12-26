use super::{Across, Corner, Side};
use crate::draw::Pose;

/// A corner at `at`, in row `row` of the outside line (1) or the inside one (2).
fn corner(section: u32, row: u32, at: (f64, f64)) -> Corner {
    Corner { section, row, again: None, at }
}

/// The right side of a room 10 wide and 8 high whose walls are 1 thick: it runs up.
fn right_side() -> Side {
    let outside = [corner(1, 2, (10.0, 0.0)), corner(1, 3, (10.0, 8.0))];
    let inside = [corner(2, 2, (9.0, 1.0)), corner(2, 3, (9.0, 7.0))];
    Side::of(outside, inside).unwrap()
}

#[test]
fn a_side_begins_at_the_corner_where_both_lines_run_and_has_the_room_on_its_left() {
    let side = right_side();
    assert_eq!((side.length(), side.depth()), (6.0, 1.0));
    assert_eq!(side.stretches(), [(-1.0, 7.0), (0.0, 6.0)]);
    assert_eq!(side.to_room((0.0, 0.0)), (10.0, 1.0));
    assert_eq!(side.to_room((6.0, 1.0)), (9.0, 7.0));
}

#[test]
fn two_stretches_that_slant_run_apart_or_have_the_room_on_the_right_are_no_side() {
    let line = |section, a, b| [corner(section, 1, a), corner(section, 2, b)];
    assert!(Side::of(line(1, (0.0, 0.0), (10.0, 1.0)), line(2, (1.0, 1.0), (9.0, 2.0))).is_none(), "a slant");
    assert!(Side::of(line(1, (0.0, 0.0), (10.0, 0.0)), line(2, (9.0, 1.0), (1.0, 1.0))).is_none(), "one runs back");
    assert!(Side::of(line(1, (0.0, 0.0), (10.0, 0.0)), line(2, (1.0, -1.0), (9.0, -1.0))).is_none(), "the inside on the right");
    assert!(Side::of(line(1, (0.0, 0.0), (4.0, 0.0)), line(2, (5.0, 1.0), (9.0, 1.0))).is_none(), "no part side by side");
}

#[test]
fn a_door_is_held_within_the_side_and_one_wider_than_it_in_its_middle() {
    let side = right_side();
    let along = |x: f64, width: f64| side.pin("Sheet.5!", x, Some(width), Across::Between).1;
    assert_eq!(along(3.0, 2.0), (3.0, 0.5));
    assert_eq!(along(-1.0, 2.0), (1.0, 0.5), "over the begin");
    assert_eq!(along(7.0, 2.0), (5.0, 0.5), "over the end");
    assert_eq!(along(1.0, 9.0), (3.0, 0.5), "wider than the side");
}

#[test]
fn the_cells_of_a_held_door_name_the_corners_of_its_side() {
    let side = right_side();
    let ([x, y], _) = side.pin("Sheet.5!", 3.0, Some(2.0), Across::Between);
    let (dx, dy) = (
        "((Sheet.5!Geometry1.X2+Sheet.5!Geometry2.X2)*0.5-Sheet.5!LocPinX)*IF(Sheet.5!FlipX,-1,1)",
        "(MIN(MAX(Sheet.5!Geometry1.Y3-4,Sheet.5!Geometry2.Y2+Width*0.5),MAX(Sheet.5!Geometry2.Y3-Width*0.5,(Sheet.5!Geometry2.Y2+Sheet.5!Geometry2.Y3)*0.5))-Sheet.5!LocPinY)*IF(Sheet.5!FlipY,-1,1)",
    );
    assert_eq!(x, format!("Sheet.5!PinX+{dx}*COS(Sheet.5!Angle)-{dy}*SIN(Sheet.5!Angle)"));
    assert_eq!(y, format!("Sheet.5!PinY+{dx}*SIN(Sheet.5!Angle)+{dy}*COS(Sheet.5!Angle)"));
    // The room is on the left of a side that runs up: less x.
    assert_eq!(side.thickness("Sheet.5!"), "Sheet.5!Geometry1.X2-Sheet.5!Geometry2.X2");
}

/// A wall that begins at the inner corner of an "L" keeps its door as far from its other end.
#[test]
fn a_door_keeps_its_distance_from_the_begin_of_its_wall_or_from_its_end_at_an_inner_corner() {
    // The level side at the inner corner of an "L": it runs to the left, from the room's right side to the corner.
    let outside = [corner(1, 3, (10.0, 4.0)), corner(1, 4, (5.0, 4.0))];
    let inside = [corner(2, 3, (9.0, 3.0)), corner(2, 4, (4.0, 3.0))];
    let side = Side::of(outside, inside).unwrap();
    let ([x, _], place) = side.pin("", 2.0, None, Across::Against { inside: true, out: 0.0 });
    assert_eq!(place, (2.0, 1.0));
    assert!(x.contains("MIN(MAX(Geometry1.X3-3,Geometry1.X4),MAX(Geometry2.X3,(Geometry1.X4+Geometry2.X3)*0.5))"), "{x}");
    let ([_, y], _) = right_side().pin("", 2.0, None, Across::Against { inside: true, out: 0.0 });
    assert!(y.contains("MIN(MAX(Geometry1.Y3-5,Geometry2.Y2),MAX(Geometry2.Y3,(Geometry2.Y2+Geometry2.Y3)*0.5))"), "{y}");
}

/// The turn a door, a window or an opening takes from each side of a room that is not turned: the walls run clockwise, the upper one from left to right.
#[test]
fn an_opening_is_turned_as_the_wall_its_side_is_and_a_fixture_has_its_back_to_the_band() {
    let quarter = std::f64::consts::FRAC_PI_2;
    let half = std::f64::consts::PI;
    let room = Pose { pin: (5.0, 4.0), loc: (5.0, 4.0), angle: 0.25, flip_x: false, flip_y: false };
    let outside = [(0.0, 0.0), (10.0, 0.0), (10.0, 8.0), (0.0, 8.0)];
    let inside = [(1.0, 1.0), (9.0, 1.0), (9.0, 7.0), (1.0, 7.0)];
    let stretch = |section: u32, line: &[(f64, f64); 4], n: usize| [corner(section, 1, line[n]), corner(section, 2, line[(n + 1) % 4])];
    // The lower side, the right one, the upper one and the left one: an opening's turn, a fixture's inside the room and one's outside.
    let wanted = [(half, 0.0, half), (-quarter, quarter, -quarter), (0.0, half, 0.0), (quarter, -quarter, quarter)];
    let over = [true, true, false, false];
    for (n, wanted) in wanted.into_iter().enumerate() {
        let side = Side::of(stretch(1, &outside, n), stretch(2, &inside, n)).unwrap();
        assert_eq!(side.turns_over(), over[n], "side {n}");
        for (flip_x, flip_y) in [(false, false), (true, false), (false, true), (true, true)] {
            let room = Pose { flip_x, flip_y, ..room };
            let at = diacraft_doc::ShapeRef { owner: diacraft_doc::Owner::Page(1), path: vec![0] };
            let band = side.band(5, &at, &room).pose;
            let shapes = [
                (Across::Between, wanted.0),
                (Across::Against { inside: true, out: 0.5 }, wanted.1),
                (Across::Against { inside: false, out: 0.5 }, wanted.2),
            ];
            for (across, turn) in shapes {
                let (_, value) = side.angle("Sheet.5!", &band, across);
                // What the shape's own x and y show as in a mirrored room, but for a mirror along its width.
                let turned = if flip_x == flip_y { turn } else { -turn } + if flip_y { half } else { 0.0 } + 0.25;
                let off = (value - turned).rem_euclid(2.0 * half);
                assert!(off < 1e-9 || 2.0 * half - off < 1e-9, "side {n}, flipped {flip_x} {flip_y}, {across:?}: {value} and not {turned}");
            }
        }
    }
}

#[test]
fn the_turn_of_a_held_door_is_a_formula_of_the_rooms_turn_and_flips() {
    let side = right_side();
    let band = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x: false, flip_y: false };
    let (text, _) = side.angle("Sheet.5!", &band, Across::Between);
    assert_eq!(text, "Sheet.5!Angle+IF(Sheet.5!FlipX=Sheet.5!FlipY,-1.5707963267948966,1.5707963267948966)+IF(Sheet.5!FlipY,3.141592653589793,0)");
}
