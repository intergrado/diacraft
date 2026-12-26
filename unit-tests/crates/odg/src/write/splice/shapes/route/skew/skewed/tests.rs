use super::*;
use crate::write::caller_answers::{GluedEnd, RouteWay};

const WAYS: [RouteWay; 4] = [RouteWay::Up, RouteWay::Right, RouteWay::Down, RouteWay::Left];

/// The height of the page, in centimetres.
const HEIGHT: f64 = 29.7;

const A: [f64; 4] = [3.0, 4.0, 4.0, 2.0];
const B: [f64; 4] = [12.0, 9.0, 4.0, 2.0];

/// A skew, the two boxes, the glue points of the ends and the corners of the route.
type Case<'a> = (&'a str, [f64; 4], [f64; 4], (usize, usize), &'a [Place]);

/// A place of the page in centimetres from its top left, in inches from its lower left.
fn at((x, y): Place) -> Place {
    (x / 2.54, (HEIGHT - y) / 2.54)
}

/// The place of the standard point `point` of a box, in centimetres: 0 up, 1 right, 2 down, 3 left.
fn side([x, y, w, h]: [f64; 4], point: usize) -> Place {
    [(x + w / 2.0, y), (x + w, y + h / 2.0), (x + w / 2.0, y + h), (x, y + h / 2.0)][point]
}

/// The end at the standard point `point` of the box, on a drawing of 1 to 1.
fn glued(of: [f64; 4], point: usize) -> RouteEnd {
    let [x, y, w, h] = of;
    let ((left, top), (right, bottom)) = (at((x, y)), at((x + w, y + h)));
    let way = Some(WAYS[point]);
    let room = (0.5 / 2.54, 0.5 / 2.54);
    RouteEnd::Glued(GluedEnd { at: at(side(of, point)), standard_way: way, own_way: way, painted: [left, bottom, right, top], room })
}

/// The corners, in centimetres from the top left to 0.001, of the connector with the skew `said` between the points `points` of the boxes `a` and `b`.
fn route(said: &str, (a, b): ([f64; 4], [f64; 4]), points: (usize, usize)) -> Option<Vec<Place>> {
    let between = [at(side(a, points.0)), at(side(b, points.1))];
    skewed_route(said, (HEIGHT / 2.54, 1.0), between, &[glued(a, points.0), glued(b, points.1)], [Some(0), Some(0)]).map(in_centimetres)
}

fn in_centimetres(route: Vec<Place>) -> Vec<Place> {
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    route.into_iter().map(|(x, y)| (round(x * 2.54), round(HEIGHT - y * 2.54))).collect()
}

/// Read the other way: what the skew draws.
#[test]
fn each_length_moves_its_leg_from_the_place_of_libreoffice() {
    let level = [12.0, 4.0, 4.0, 2.0];
    let cases: [Case<'_>; 7] = [
        ("-1cm", A, B, (1, 3), &[(7.0, 5.0), (8.5, 5.0), (8.5, 10.0), (12.0, 10.0)]),
        ("0.135cm", A, B, (1, 1), &[(7.0, 5.0), (16.635, 5.0), (16.635, 10.0), (16.0, 10.0)]),
        ("0.3cm", A, level, (0, 0), &[(5.0, 4.0), (5.0, 3.8), (14.0, 3.8), (14.0, 4.0)]),
        ("0.5cm", A, B, (2, 0), &[(5.0, 6.0), (5.0, 8.0), (14.0, 8.0), (14.0, 9.0)]),
        ("-0.5cm 0.135cm", A, B, (1, 2), &[(7.0, 5.0), (9.0, 5.0), (9.0, 11.635), (14.0, 11.635), (14.0, 11.0)]),
        ("-0.135cm 0.5cm 0.135cm", A, B, (0, 2), &[(5.0, 4.0), (5.0, 3.365), (10.0, 3.365), (10.0, 11.635), (14.0, 11.635), (14.0, 11.0)]),
        // Three legs on one line draw as one.
        ("-0.1cm 0cm 0.1cm", A, [7.8, 8.0, 4.0, 2.0], (1, 3), &[(7.0, 5.0), (7.4, 5.0), (7.4, 9.0), (7.8, 9.0)]),
    ];
    for (said, a, b, points, expected) in cases {
        assert_eq!(route(said, (a, b), points).as_deref(), Some(expected), "{said}");
    }
}

#[test]
fn a_length_is_read_in_each_unit_and_one_too_many_moves_nothing() {
    let moved = route("-1cm", (A, B), (1, 3));
    assert!(moved.is_some());
    for said in ["-10mm", "-1000", "-1cm 3cm 2cm 7cm", "-1cm 0cm"] {
        assert_eq!(route(said, (A, B), (1, 3)), moved, "{said}");
    }
    assert_eq!(route("-0.5in", (A, B), (1, 3)).unwrap()[1], (8.23, 5.0));
    assert_eq!(route("0cm", (A, B), (1, 3)).unwrap()[1], (9.5, 5.0), "the place of LibreOffice itself");
}

#[test]
fn a_skew_that_does_not_read_draws_no_route() {
    for said in ["left", "1cm left", "NaN", "1e300cm", "99999999cm"] {
        assert_eq!(route(said, (A, B), (1, 3)), None, "{said}");
    }
}

#[test]
fn a_leg_goes_where_it_is_told_and_the_line_turns_back() {
    // 8 cm to the right: past the end, and back to it.
    let expected = [(7.0, 5.0), (17.5, 5.0), (17.5, 10.0), (12.0, 10.0)];
    assert_eq!(route("8cm", (A, B), (1, 3)).as_deref(), Some(&expected[..]));
}

#[test]
fn two_free_ends_have_one_free_leg() {
    let between = [at((2.0, 5.0)), at((8.0, 2.0))];
    let ends = [RouteEnd::Free, RouteEnd::Free];
    let route = |said: &str, between| skewed_route(said, (HEIGHT / 2.54, 1.0), between, &ends, [None, None]).map(in_centimetres);
    assert_eq!(route("1cm", between).as_deref(), Some(&[(2.0, 5.0), (6.0, 5.0), (6.0, 2.0), (8.0, 2.0)][..]));
    // Ends on one height, or at one place, have no leg to move.
    assert_eq!(route("1cm", [at((2.0, 5.0)), at((8.0, 5.0))]).as_deref(), Some(&[(2.0, 5.0), (8.0, 5.0)][..]));
    assert!(route("1cm", [at((2.0, 5.0)); 2]).is_some_and(|route| route.len() < 3));
}

#[test]
fn the_route_ends_where_the_connector_does_to_the_last_digit() {
    let (from, to) = ((1.000_000_3, 9.0), (4.0, 7.123_456_7));
    let ends = [RouteEnd::Free, RouteEnd::Free];
    let route = skewed_route("0.1cm", (11.0, 1.0), [from, to], &ends, [None, None]).unwrap();
    assert_eq!((route[0], route[route.len() - 1]), (from, to));
    assert!(route.windows(2).all(|leg| leg[0].0 == leg[1].0 || leg[0].1 == leg[1].1), "upright and level: {route:?}");
}

/// A drawing of 1 to 50: the file is read in the lengths of the drawing, and the rules are of the paper.
#[test]
fn a_drawing_with_a_scale_is_measured_on_its_paper() {
    let large = |at: Place| (at.0 * 50.0, at.1 * 50.0);
    let between = [large(at(side(A, 1))), large(at(side(B, 3)))];
    let route = skewed_route("-50cm", (HEIGHT / 2.54 * 50.0, 50.0), between, &[glued(A, 1), glued(B, 3)], [Some(1), Some(3)]).unwrap();
    let on_paper = in_centimetres(route.into_iter().map(|at| (at.0 / 50.0, at.1 / 50.0)).collect());
    assert_eq!(on_paper, [(7.0, 5.0), (8.5, 5.0), (8.5, 10.0), (12.0, 10.0)]);
    for per_inch in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(skewed_route("1cm", (11.0, per_inch), between, &[RouteEnd::Free; 2], [None, None]), None);
    }
}

#[test]
fn an_end_that_is_not_at_its_point_draws_no_route() {
    let between = [at((6.0, 5.0)), at(side(B, 3))];
    assert_eq!(skewed_route("1cm", (HEIGHT / 2.54, 1.0), between, &[glued(A, 1), glued(B, 3)], [Some(1), Some(3)]), None);
    let far = [(1.0e9, 0.0), (0.0, 0.0)];
    assert_eq!(skewed_route("1cm", (11.0, 1.0), far, &[RouteEnd::Free; 2], [None, None]), None);
}
