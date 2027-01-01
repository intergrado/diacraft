use super::*;

/// A frame of 2 by 1 inches.
const SIZE: (f64, f64) = (2.0, 1.0);

/// A place in the view box, from inches across and down.
fn at(x: f64, y: f64) -> Pt {
    (x / SIZE.0 * VIEW, y / SIZE.1 * VIEW)
}

fn near(a: Pt, b: Pt) -> bool {
    (a.0 - b.0).abs() < 1.0e-3 && (a.1 - b.1).abs() < 1.0e-3
}

/// A box 1 inch high whose right side is an arc of this radius round (1.5, 0.5): one of half an inch runs on from both long sides, and a longer one meets them in corners.
fn box_with_an_arc(radius: f64) -> Run {
    let bx = [at(1.5 - radius, 0.5 - radius).0, at(0.0, 0.5 - radius).1, at(1.5 + radius, 0.0).0, at(0.0, 0.5 + radius).1];
    let x = 1.5 + (radius * radius - 0.25).sqrt();
    let arc = Piece::Arc { ccw: false, bx, from: at(x, 0.0), to: at(x, 1.0) };
    Run { start: at(0.0, 0.0), pieces: vec![Piece::Line(at(x, 0.0)), arc, Piece::Line(at(0.0, 1.0)), Piece::Line(at(0.0, 0.0))] }
}

#[test]
fn a_rectangle_has_four_quarter_arcs_and_starts_where_its_first_corner_ends() {
    let corners = [at(2.0, 0.0), at(2.0, 1.0), at(0.0, 1.0), at(0.0, 0.0)];
    let run = Run { start: at(0.0, 0.0), pieces: corners.map(Piece::Line).to_vec() };
    let rounded = rounded_run(&run, 0.1, SIZE).expect("corners");
    assert!(near(rounded.start, at(0.1, 0.0)) && rounded.closed());
    assert_eq!(rounded.pieces.len(), 8);
    for (i, middle) in [(1.9, 0.1), (1.9, 0.9), (0.1, 0.9), (0.1, 0.1)].into_iter().enumerate() {
        let Piece::Arc { ccw, bx, .. } = rounded.pieces[2 * i + 1] else { panic!("{:?}", rounded.pieces) };
        assert!(
            !ccw && near((bx[0], bx[1]), at(middle.0 - 0.1, middle.1 - 0.1)) && near((bx[2], bx[3]), at(middle.0 + 0.1, middle.1 + 0.1)),
            "{bx:?}"
        );
    }
}

#[test]
fn a_corner_that_is_no_right_angle_is_cut_where_the_page_cuts_it() {
    // The tip of a triangle turns by 90 degrees, its feet by 135: a circle of 0.1 inch touches the sides there 0.2414 inch from the corner.
    let run = Run { start: at(0.0, 1.0), pieces: vec![Piece::Line(at(2.0, 1.0)), Piece::Line(at(1.0, 0.0)), Piece::Line(at(0.0, 1.0))] };
    let rounded = rounded_run(&run, 0.1, SIZE).expect("corners");
    let far = 0.1 / (std::f64::consts::PI / 8.0).tan();
    assert!(near(rounded.start, at(far, 1.0)), "{:?}", rounded.start);
    assert!(near(rounded.pieces[0].end(), at(2.0 - far, 1.0)));
}

#[test]
fn an_arc_that_runs_on_stays_as_it_is_between_round_corners() {
    let run = box_with_an_arc(0.5);
    let rounded = rounded_run(&run, 0.1, SIZE).expect("the corners at the left");
    assert_eq!(rounded.pieces.len(), 6, "{:?}", rounded.pieces);
    assert_eq!(rounded.pieces[1], run.pieces[1]);
    assert!(rounded.closed());
}

#[test]
fn a_corner_beside_an_arc_shortens_the_arc_on_its_own_ellipse() {
    let run = box_with_an_arc(0.625);
    let rounded = rounded_run(&run, 0.1, SIZE).expect("four corners");
    let (Piece::Arc { bx: was, .. }, Some(Piece::Arc { bx, from, to, ccw: false })) =
        (run.pieces[1], rounded.pieces.iter().find(|p| matches!(p, Piece::Arc { bx, .. } if bx[2] - bx[0] > VIEW / 2.0)))
    else {
        panic!("{:?}", rounded.pieces)
    };
    assert_eq!(*bx, was);
    // The circle within the arc touches it 0.4 inch above and below the middle, and stands 0.1 inch from the side.
    let up = 0.4 / 0.525 * 0.625;
    assert!((from.1 - at(0.0, 0.5 - up).1).abs() < 1.0e-3 && (to.1 - at(0.0, 0.5 + up).1).abs() < 1.0e-3, "{from:?} {to:?}");
    assert!(rounded.closed());
}

#[test]
fn a_run_with_no_corner_is_left_as_it_is() {
    let run = Run { start: at(0.0, 0.5), pieces: vec![Piece::Cubic { c1: at(0.5, 0.0), c2: at(1.0, 0.0), to: at(1.5, 0.5) }] };
    assert_eq!(rounded_run(&run, 0.1, SIZE), None);
    assert_eq!(rounded_run(&box_with_an_arc(0.625), 0.0, SIZE), None);
}
