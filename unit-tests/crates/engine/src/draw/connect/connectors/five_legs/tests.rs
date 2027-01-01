use super::*;

/// The box `size` wide and tall whose middle is at `at`.
fn quad(at: P, size: P) -> Quad {
    let (w, h) = (size.0 / 2.0, size.1 / 2.0);
    [(at.0 - w, at.1 - h), (at.0 + w, at.1 - h), (at.0 + w, at.1 + h), (at.0 - w, at.1 + h)]
}

/// The lengths of a page of one drawing unit to an inch with 0.375 in between shapes.
fn lengths() -> Lengths {
    Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125))
}

fn near(points: &[P], want: &[P]) -> bool {
    points.len() == want.len() && points.iter().zip(want).all(|(p, q)| (p.0 - q.0).abs() < 1.0e-9 && (p.1 - q.1).abs() < 1.0e-9)
}

#[test]
fn the_middle_leg_stands_a_standoff_off_the_first_box_or_half_way() {
    // Two boxes of 1 by 0.6 beside each other, 1 in apart and 0.1 in higher: down out of the one, over between them, and up into the other's top.
    let boxes = [quad((0.0, 0.0), (1.0, 0.6)), quad((2.0, -0.1), (1.0, 0.6))];
    let (begin, end) = ((0.0, -0.3), (2.0, 0.2));
    let line = |is_half_way| five_legs([begin, end], Dir::Down, [&boxes[0], &boxes[1]], is_half_way, &lengths()).unwrap();
    assert!(near(&line(false), &[begin, (0.0, -0.4875), (0.6875, -0.4875), (0.6875, 0.3875), (2.0, 0.3875), end]), "{:?}", line(false));
    assert!(near(&line(true), &[begin, (0.0, -0.4875), (1.0, -0.4875), (1.0, 0.3875), (2.0, 0.3875), end]), "{:?}", line(true));
}

#[test]
fn a_line_to_the_other_side_or_the_other_way_is_the_mirror_image() {
    let mirrored = |p: P, by: P| (p.0 * by.0, p.1 * by.1);
    let want = five_legs([(0.0, -0.3), (2.0, 0.2)], Dir::Down, [&quad((0.0, 0.0), (1.0, 0.6)), &quad((2.0, -0.1), (1.0, 0.6))], false, &lengths());
    for (by, way) in [((-1.0, 1.0), Dir::Down), ((1.0, -1.0), Dir::Up), ((-1.0, -1.0), Dir::Up)] {
        let ends = [(0.0, -0.3), (2.0, 0.2)].map(|p| mirrored(p, by));
        let boxes = [quad((0.0, 0.0), (1.0, 0.6)), quad(mirrored((2.0, -0.1), by), (1.0, 0.6))];
        let line = five_legs(ends, way, [&boxes[0], &boxes[1]], false, &lengths()).unwrap();
        assert!(near(&line, &want.as_ref().unwrap().iter().map(|p| mirrored(*p, by)).collect::<Vec<P>>()), "{by:?}: {line:?}");
    }
    // A level flow is the upright one with the axes changed over.
    let over = |p: P| (p.1, p.0);
    let boxes = [quad((0.0, 0.0), (0.6, 1.0)), quad((-0.1, 2.0), (0.6, 1.0))];
    let line = five_legs([(-0.3, 0.0), (0.2, 2.0)], Dir::Left, [&boxes[0], &boxes[1]], false, &lengths()).unwrap();
    assert!(near(&line, &want.unwrap().into_iter().map(over).collect::<Vec<P>>()), "{line:?}");
}

#[test]
fn between_boxes_near_each_other_every_leg_is_halved_until_the_middle_one_has_room() {
    // 0.3 in between the boxes is less than two standoffs of 0.1875 in, and 0.1 in less than two of the half of that.
    for (room, out) in [(0.375, 0.1875), (0.3, 0.093_75), (0.1, 0.046_875)] {
        let boxes = [quad((0.0, 0.0), (1.0, 0.6)), quad((1.0 + room, 0.0), (1.0, 0.6))];
        let line = five_legs([(0.0, -0.3), (1.0 + room, 0.3)], Dir::Down, [&boxes[0], &boxes[1]], false, &lengths()).unwrap();
        assert!(near(&line[1..3], &[(0.0, -0.3 - out), (0.5 + out, -0.3 - out)]), "{room}: {line:?}");
    }
}

#[test]
fn boxes_with_no_room_between_them_have_no_such_line() {
    for at in [(1.0, 0.0), (0.5, 0.0), (f64::NAN, 0.0)] {
        let boxes = [quad((0.0, 0.0), (1.0, 0.6)), quad(at, (1.0, 0.6))];
        assert_eq!(five_legs([(0.0, -0.3), (at.0, 0.3)], Dir::Down, [&boxes[0], &boxes[1]], false, &lengths()), None, "{at:?}");
    }
}
