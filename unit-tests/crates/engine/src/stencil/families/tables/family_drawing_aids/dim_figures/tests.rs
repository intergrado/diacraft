//! The figure of each kind of dimension (M8 and M18 of each): the lines, the arrowheads and the arcs a drop draws, and how they follow the ends and the handles.

mod drops;
mod extension_lines;
mod further_lines;
mod level_lines;
mod mirrored_lines;
mod ordinate_leaders;
mod straight_numbers;

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{BezPath, ParamCurve, ParamCurveArclen, PathEl, PathSeg, Point, Size};
use serde_json::json;

use super::super::dims::tests::shown;
use super::super::tests::{AT, cell, drawing, drop_at, held, run};
use crate::Session;
use crate::draw::worked::Worked;

const MM: f64 = 25.4;

/// How far an arrowhead's wing is from its point: 2 mm back and 0.6 mm aside.
const WING: f64 = 2.088_061;

/// The masters with a figure of their kind, and how many lines, bent lines, arrowheads and arcs each shows on a drop.
const KINDS: [(&str, [usize; 4]); 33] = [
    ("dimensioning-engineering.horizontal", [3, 0, 2, 0]),
    ("dimensioning-engineering.vertical", [3, 0, 2, 0]),
    ("dimensioning-engineering.aligned-even", [3, 0, 2, 0]),
    ("dimensioning-engineering.aligned-uneven", [3, 0, 2, 0]),
    ("dimensioning-engineering.horizontal-outside", [4, 0, 2, 0]),
    ("dimensioning-engineering.vertical-outside", [4, 0, 2, 0]),
    ("dimensioning-engineering.aligned-out-even", [4, 0, 2, 0]),
    ("dimensioning-engineering.aligned-out-uneven", [4, 0, 2, 0]),
    // The first dimension of a set alone: a further one shows when its handle is pulled past the end.
    ("dimensioning-engineering.horizontal-baseline", [3, 0, 2, 0]),
    ("dimensioning-engineering.vertical-baseline", [3, 0, 2, 0]),
    ("dimensioning-architectural.horizontal-baseline", [3, 0, 2, 0]),
    ("dimensioning-architectural.horizontal", [3, 0, 2, 0]),
    ("dimensioning-architectural.vertical", [3, 0, 2, 0]),
    ("dimensioning-architectural.aligned-even", [3, 0, 2, 0]),
    ("dimensioning-architectural.aligned-uneven", [3, 0, 2, 0]),
    ("dimensioning-architectural.horizontal-outside", [4, 0, 2, 0]),
    ("dimensioning-architectural.vertical-outside", [4, 0, 2, 0]),
    ("dimensioning-architectural.aligned-out-even", [4, 0, 2, 0]),
    ("dimensioning-architectural.aligned-out-uneven", [4, 0, 2, 0]),
    ("dimensioning-architectural.vertical-baseline", [3, 0, 2, 0]),
    ("dimensioning-engineering.ordinate-horizontal", [0, 1, 0, 0]),
    ("dimensioning-engineering.ordinate-vertical", [0, 1, 0, 0]),
    ("dimensioning-engineering.ordinate-multi-horizontal", [1, 0, 0, 0]),
    ("dimensioning-engineering.ordinate-multi-vertical", [1, 0, 0, 0]),
    // The line, the level piece to the number and the two arms of the cross at the center.
    ("dimensioning-engineering.radius", [4, 0, 1, 0]),
    ("dimensioning-engineering.radius-outside", [2, 1, 1, 0]),
    ("dimensioning-engineering.arc-radius", [1, 0, 1, 1]),
    ("dimensioning-engineering.diameter", [4, 0, 2, 0]),
    ("dimensioning-engineering.diameter-outside", [2, 0, 2, 0]),
    ("dimensioning-engineering.angle-center", [2, 0, 2, 1]),
    ("dimensioning-engineering.angle-even", [2, 0, 2, 1]),
    ("dimensioning-engineering.angle-uneven", [2, 0, 2, 1]),
    ("dimensioning-engineering.angle-outside", [2, 0, 2, 2]),
];

/// What a person sees in one path of a figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Line,
    /// Two lines that meet at a bend.
    Bent,
    Arrowhead,
    Arc,
}

/// One shown path of a shape: its places in millimetres of the shape's own frame.
#[derive(Clone, Debug)]
struct Mark {
    kind: Kind,
    points: Vec<P>,
}

type P = (f64, f64);

fn far(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn near(a: P, b: P) -> bool {
    far(a, b) < 0.01
}

/// Nine places along a curve, from its start to its end, each as far along it from the last. The places where its pieces meet say nothing of it: a curve is cut into more of them the larger it is
/// in drawing units.
fn along(curve: &BezPath) -> Vec<Point> {
    const ACCURACY: f64 = 1.0e-6;
    let pieces: Vec<(PathSeg, f64)> = curve.segments().map(|piece| (piece, piece.arclen(ACCURACY))).collect();
    let long: f64 = pieces.iter().map(|(_, long)| long).sum();
    let place = |step: u32| {
        let mut left = long * f64::from(step) / 8.0;
        for (piece, long) in &pieces {
            if left <= *long {
                return piece.eval(piece.inv_arclen(left, ACCURACY));
            }
            left -= long;
        }
        pieces.last().unwrap().0.end()
    };
    (0..=8).map(place).collect()
}

/// The paths shape `id` shows, a path of no length left out; an arc by the places [`along`] it. `scale` is the drawing units to one on paper.
fn marks_at(s: &Session, id: u32, scale: f64) -> Vec<Mark> {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let size = Size::new(cell(s, id, "Width"), cell(s, id, "Height"));
    let mut found = Vec::new();
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        if worked.number_at(&res, &sheet, &CellAddr::in_section("Geometry", key.ix, "NoShow")).unwrap() != 0.0 {
            continue;
        }
        let rows = res.effective_rows(&sheet, &key).unwrap_or_default();
        let (rows, _) = worked.geom_rows(&sheet, &key, &rows);
        let path = build_paths(&rows, size).unwrap().stroke;
        let mut curved = false;
        let mut points = Vec::new();
        for el in path.elements() {
            let p = match *el {
                PathEl::MoveTo(p) | PathEl::LineTo(p) => p,
                PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                    curved = true;
                    p
                }
                PathEl::ClosePath => continue,
            };
            assert!(p.x.is_finite() && p.y.is_finite(), "{key:?}: {p:?}");
            points.push((p.x * MM / scale, p.y * MM / scale));
        }
        if points.iter().all(|p| near(*p, points[0])) {
            continue;
        }
        if curved {
            points = along(&path).iter().map(|p| (p.x * MM / scale, p.y * MM / scale)).collect();
        }
        let kind = match points.as_slice() {
            _ if curved => Kind::Arc,
            [a, tip, b] if (far(*a, *tip) - WING).abs() < 0.01 && (far(*b, *tip) - WING).abs() < 0.01 => Kind::Arrowhead,
            [_, _] => Kind::Line,
            _ => Kind::Bent,
        };
        found.push(Mark { kind, points });
    }
    found
}

fn marks(s: &Session, id: u32) -> Vec<Mark> {
    marks_at(s, id, 1.0)
}

fn of(marks: &[Mark], kind: Kind) -> Vec<Vec<P>> {
    marks.iter().filter(|m| m.kind == kind).map(|m| m.points.clone()).collect()
}

fn counts(marks: &[Mark]) -> [usize; 4] {
    [Kind::Line, Kind::Bent, Kind::Arrowhead, Kind::Arc].map(|kind| of(marks, kind).len())
}

/// The points of the arrowheads and the middle of each one's back.
fn arrowheads(marks: &[Mark]) -> Vec<(P, P)> {
    of(marks, Kind::Arrowhead).iter().map(|p| (p[1], ((p[0].0 + p[2].0) / 2.0, (p[0].1 + p[2].1) / 2.0))).collect()
}

fn dropped(short: &str) -> (Session, u32) {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, &format!("dimensioning-engineering.{short}"), AT);
    (s, id)
}

/// Drags the handle `row` to the place (`x`, `y`) millimetres from the begin, on the page.
fn drag(s: &mut Session, id: u32, row: &str, (x, y): P) {
    let to = (cell(s, id, "BeginX") + x / MM, cell(s, id, "BeginY") + y / MM);
    run(s, "shape.move_control", json!({"id": id, "page": 1, "row": row, "x": to.0, "y": to.1}));
}

fn same(a: &[Mark], b: &[Mark]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| a.kind == b.kind && a.points.len() == b.points.len() && a.points.iter().zip(&b.points).all(|(p, q)| near(*p, *q)))
}

#[test]
fn each_kind_draws_its_own_lines_arrowheads_and_arcs() {
    let mut wrong = Vec::new();
    for (master, want) in KINDS {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, master, AT);
        let got = counts(&marks(&s, id));
        if got != want {
            wrong.push(format!("{master}: lines, bent lines, arrowheads and arcs {got:?}, expected {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), KINDS.len(), wrong.join("\n"));
}

#[test]
fn an_outside_dimension_points_in_from_both_sides_and_has_no_line_between() {
    let long = 10.0;
    for short in ["horizontal-outside", "vertical-outside", "aligned-out-even", "aligned-out-uneven"] {
        let (s, id) = dropped(short);
        let drawn = marks(&s, id);
        let mut heads = arrowheads(&drawn);
        heads.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
        let [(left, left_back), (right, right_back)] = heads.as_slice() else { panic!("{short}: {heads:?}") };
        assert!(near(*left, (0.0, 7.0)) && near(*left_back, (-2.0, 7.0)), "{short}: {heads:?}");
        assert!(near(*right, (long, 7.0)) && near(*right_back, (long + 2.0, 7.0)), "{short}: {heads:?}");
        let level: Vec<Vec<P>> = of(&drawn, Kind::Line).into_iter().filter(|p| (p[0].1 - p[1].1).abs() < 0.01).collect();
        assert_eq!(level.len(), 2, "{short}: a tail at each side: {level:?}");
        for tail in level {
            assert!((far(tail[0], tail[1]) - 4.0).abs() < 0.01, "{short}: 4 mm long: {tail:?}");
            assert!(tail.iter().all(|p| p.0 < 0.01 || p.0 > long - 0.01), "{short}: nothing between the extension lines: {tail:?}");
        }
    }
}

/// The dimension lines of a baseline set, by height: how long each is and how high it stands.
fn stack(drawn: &[Mark]) -> Vec<(f64, f64)> {
    let level = of(drawn, Kind::Line).into_iter().filter(|p| (p[0].1 - p[1].1).abs() < 0.01);
    let mut lines: Vec<(f64, f64)> = level.map(|p| ((p[1].0 - p[0].0).abs(), p[0].1)).collect();
    lines.sort_by(|a, b| a.1.total_cmp(&b.1));
    lines
}

fn is_stack(drawn: &[Mark], want: &[(f64, f64)]) -> bool {
    let got = stack(drawn);
    got.len() == want.len() && got.iter().zip(want).all(|(g, w)| near(*g, *w))
}

#[test]
fn a_baseline_set_has_one_line_of_the_whole_length_and_a_handle_past_the_end_takes_its_line_along() {
    for short in ["horizontal-baseline", "vertical-baseline"] {
        let (mut s, id) = dropped(short);
        let first = marks(&s, id);
        assert!(is_stack(&first, &[(25.0, 7.0)]), "{short}: {:?}", stack(&first));
        let begin = of(&first, Kind::Line).into_iter().find(|p| p.iter().all(|q| q.0.abs() < 0.01)).unwrap();
        assert!((far(begin[0], begin[1]) - 7.0).abs() < 0.01, "{short}: one extension line at the begin: {begin:?}");
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_1", "formula": "40 mm"}));
        let moved = marks(&s, id);
        assert!(is_stack(&moved, &[(25.0, 7.0), (40.0, 13.35)]), "{short}: {:?}", stack(&moved));
        assert!(arrowheads(&moved).iter().any(|(tip, back)| near(*tip, (40.0, 13.35)) && near(*back, (38.0, 13.35))), "{short}: its arrowhead");
        run(&mut s, "edit.undo", json!({}));
        assert!(same(&marks(&s, id), &first), "{short}: undo brings it back");
        // A handle on the other side of the begin shows nothing.
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_2", "formula": "-15 mm"}));
        assert!(same(&marks(&s, id), &first), "{short}: {:?}", marks(&s, id));
        run(&mut s, "edit.undo", json!({}));
        // The fourth handle lifts the whole stack, and the fifth, the height of the second line, opens it.
        for row in ["Row_1", "Row_2", "Row_3"] {
            run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": format!("Controls.{row}"), "formula": "40 mm"}));
        }
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_4.Y", "formula": "10 mm"}));
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_5.Y", "formula": "12 mm"}));
        let lifted = marks(&s, id);
        assert!(is_stack(&lifted, &[(25.0, 10.0), (40.0, 12.0), (40.0, 14.0), (40.0, 16.0)]), "{short}: {:?}", stack(&lifted));
    }
}

#[test]
fn a_dragged_handle_of_a_baseline_set_moves_its_line_in_one_step() {
    let (mut s, id) = dropped("horizontal-baseline");
    let first = marks(&s, id);
    let steps = s.history().map_or(0, |h| h.undo_len());
    // The begin and the handle stand at the foot of the box.
    drag(&mut s, id, "Row_1", (40.0, 0.0));
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1);
    assert!(is_stack(&marks(&s, id), &[(25.0, 7.0), (40.0, 13.35)]), "{:?}", stack(&marks(&s, id)));
    run(&mut s, "edit.undo", json!({}));
    assert!(same(&marks(&s, id), &first), "undo brings it back");
}

/// A radius drops 28.28 mm long with its handle 5 mm from its begin, and the handle says where the curve is.
#[test]
fn a_radius_points_at_the_curve_through_its_handle_from_its_center_and_from_outside() {
    let on_line = |out: f64| (out * std::f64::consts::FRAC_1_SQRT_2, out * std::f64::consts::FRAC_1_SQRT_2);
    for (short, back) in [("radius", -2.0), ("arc-radius", -2.0), ("radius-outside", 2.0)] {
        let (mut s, id) = dropped(short);
        for radius in [5.0, 13.0] {
            drag(&mut s, id, "Row_1", (0.0, radius));
            let heads = arrowheads(&marks(&s, id));
            let [(tip, middle)] = heads.as_slice() else { panic!("{short}: one arrowhead: {heads:?}") };
            assert!(near(*tip, on_line(radius)) && near(*middle, on_line(radius + back)), "{short}, {radius} mm: {heads:?}");
        }
    }
    // The line goes on from the center to the end, where the number is.
    let end = (20.0, 20.0);
    for short in ["radius", "arc-radius"] {
        let (s, id) = dropped(short);
        assert!(of(&marks(&s, id), Kind::Line).iter().any(|line| near(line[0], (0.0, 0.0)) && near(line[1], end)), "{short}: {:?}", marks(&s, id));
    }
    // The arc runs 15 degrees to each side of the arrowhead's point, about the center.
    let (s, id) = dropped("arc-radius");
    let arcs = of(&marks(&s, id), Kind::Arc);
    let [arc] = arcs.as_slice() else { panic!("one arc: {arcs:?}") };
    assert!(arc.iter().all(|p| (far(*p, (0.0, 0.0)) - 5.0).abs() < 0.01), "{arc:?}");
    let turned = |p: &P| p.1.atan2(p.0).to_degrees();
    let (from, to) = (turned(arc.first().unwrap()), turned(arc.last().unwrap()));
    assert!((from - 30.0).abs() < 0.01 && (to - 60.0).abs() < 0.01, "{from} to {to}");
    // The leader from outside goes out to the end, and there a level shoulder leads to the number.
    let (s, id) = dropped("radius-outside");
    let leaders = of(&marks(&s, id), Kind::Bent);
    let [leader] = leaders.as_slice() else { panic!("one leader: {leaders:?}") };
    assert!(near(leader[0], on_line(5.0)) && near(leader[1], end) && near(leader[2], (24.0, 20.0)), "{leader:?}");
    // The small cross at the center.
    for short in ["radius", "radius-outside", "diameter"] {
        let (s, id) = dropped(short);
        let arms: Vec<Vec<P>> =
            of(&marks(&s, id), Kind::Line).into_iter().filter(|p| near(((p[0].0 + p[1].0) / 2.0, (p[0].1 + p[1].1) / 2.0), (0.0, 0.0))).collect();
        assert_eq!(arms.len(), 2, "{short}: {arms:?}");
        assert!(arms.iter().all(|arm| (far(arm[0], arm[1]) - 3.0).abs() < 0.01), "{short}: {arms:?}");
    }
}

/// A diameter has an arrowhead on the curve on each side of its center: from inside, on one line, or from outside, each on a tail that does not reach the center.
#[test]
fn a_diameter_points_at_the_curve_on_both_sides_of_its_center() {
    let on_line = |out: f64| (out * std::f64::consts::FRAC_1_SQRT_2, out * std::f64::consts::FRAC_1_SQRT_2);
    for (short, back) in [("diameter", -2.0), ("diameter-outside", 2.0)] {
        let (mut s, id) = dropped(short);
        for radius in [5.0, 13.0] {
            drag(&mut s, id, "Row_1", (radius, 0.0));
            let mut heads = arrowheads(&marks(&s, id));
            heads.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
            let [(left, left_back), (right, right_back)] = heads.as_slice() else { panic!("{short}: {heads:?}") };
            assert!(near(*left, on_line(-radius)) && near(*left_back, on_line(-radius - back)), "{short}, {radius} mm: {heads:?}");
            assert!(near(*right, on_line(radius)) && near(*right_back, on_line(radius + back)), "{short}, {radius} mm: {heads:?}");
        }
    }
    let end = (20.0, 20.0);
    let (s, id) = dropped("diameter");
    let lines = of(&marks(&s, id), Kind::Line);
    assert!(
        lines.iter().any(|line| near(line[0], on_line(-5.0)) && near(line[1], end)),
        "from the arrowhead on the other side to the end: {lines:?}"
    );
    let (s, id) = dropped("diameter-outside");
    let lines = of(&marks(&s, id), Kind::Line);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().any(|line| near(line[0], on_line(-9.0)) && near(line[1], on_line(-5.0))), "a tail of 4 mm: {lines:?}");
    assert!(lines.iter().any(|line| near(line[0], end) && near(line[1], on_line(5.0))), "the line to the number: {lines:?}");
}

/// A level piece leads from the bend at the end of a radius and of a diameter to its number (read by hand, 2026-12-29): 5 mm long, 0.25 in on a US page, on the side that the line runs to.
#[test]
fn a_level_piece_leads_from_the_end_of_a_radius_and_a_diameter_to_the_number() {
    for (page, long) in [("metric", 5.0), ("us", 6.35)] {
        for short in ["radius", "diameter"] {
            let mut s = drawing(page);
            let id = drop_at(&mut s, &format!("dimensioning-engineering.{short}"), AT);
            let begin = (cell(&s, id, "BeginX"), cell(&s, id, "BeginY"));
            for side in [1.0, -1.0] {
                run(&mut s, "shape.set_end", json!({"id": id, "page": 1, "end": "end", "x": begin.0 + side * 30.0 / MM, "y": begin.1 + 20.0 / MM}));
                let (end, start) = ((side * 30.0, 20.0), (side * (30.0 + long), 20.0));
                let lines = of(&marks(&s, id), Kind::Line);
                assert!(lines.iter().any(|line| near(line[0], end) && near(line[1], start)), "{short} on a {page} page: {lines:?}");
                let number = further_lines::numbers(&s, id).remove(0);
                assert!(near((number.at.0 - side * number.wide / 2.0, number.at.1), start), "{short} on a {page} page: {number:?}");
            }
        }
    }
}

/// SV7 as it was read (ask 474): the arrowheads stand at the distance of the handle and stay there when the end goes 10 mm farther out on its line.
#[test]
fn sv7_the_arrowheads_of_a_radius_and_a_diameter_go_by_the_handle_alone() {
    for (short, handle, says, tips) in
        [("radius", 15.0, "R 15.00", vec![(10.61, 10.61)]), ("diameter", 7.42, "Ø14.84", vec![(-5.25, -5.25), (5.25, 5.25)])]
    {
        let (mut s, id) = dropped(short);
        drag(&mut s, id, "Row_1", (handle, 0.0));
        for long in [28.28, 38.28] {
            let out = long * std::f64::consts::FRAC_1_SQRT_2 / MM;
            let begin = (cell(&s, id, "BeginX"), cell(&s, id, "BeginY"));
            run(&mut s, "shape.set_end", json!({"id": id, "page": 1, "end": "end", "x": begin.0 + out, "y": begin.1 + out}));
            assert_eq!(shown(&s, id), says, "{short}, {long} mm long");
            let mut found: Vec<P> = arrowheads(&marks(&s, id)).into_iter().map(|(tip, _)| tip).collect();
            found.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert_eq!(found.len(), tips.len(), "{short}: {found:?}");
            assert!(found.iter().zip(&tips).all(|(a, b)| far(*a, *b) < 0.02), "{short}, {long} mm long: {found:?}");
        }
    }
}

/// SV7: the handle sets the value and the end does not, and a diameter says twice the way from its center.
#[test]
fn a_radius_and_a_diameter_say_how_far_their_handle_is_from_their_center() {
    for (page, short, dropped, dragged) in [
        ("metric", "radius", "R 5.00", "R 12.70"),
        ("metric", "radius-outside", "R 5.00", "R 12.70"),
        ("metric", "arc-radius", "R 5.00", "R 12.70"),
        ("metric", "diameter", "Ø10.00", "Ø25.40"),
        ("metric", "diameter-outside", "Ø10.00", "Ø25.40"),
        ("us", "radius", "R 0.25", "R 0.50"),
        ("us", "diameter", "Ø 0.50", "Ø 1.00"),
    ] {
        let mut s = drawing(page);
        let id = drop_at(&mut s, &format!("dimensioning-engineering.{short}"), AT);
        assert_eq!(shown(&s, id), dropped, "{short} on a {page} page");
        let ends = |s: &Session| ["BeginX", "BeginY", "EndX", "EndY"].map(|name| cell(s, id, name));
        let was = ends(&s);
        drag(&mut s, id, "Row_1", (12.7, 0.0));
        assert_eq!(shown(&s, id), dragged, "{short}: its handle 0.5 in from the center");
        assert_eq!(ends(&s), was, "{short}: the end stays");
        run(&mut s, "shape.set_end", json!({"id": id, "page": 1, "end": "end", "x": was[0] - 2.0, "y": was[1] + 1.0}));
        assert_eq!(shown(&s, id), dragged, "{short}: the end has no part in the value");
    }
}

/// The number of degrees an angle's value says.
fn degrees(s: &Session, id: u32) -> f64 {
    shown(s, id).trim_end_matches('°').parse().unwrap()
}

/// How far `p` is from the leg that leaves the origin in the direction `turn` (degrees) and is `long`.
fn from_leg(p: P, turn: f64, long: f64) -> f64 {
    let (sin, cos) = turn.to_radians().sin_cos();
    let along = (p.0 * cos + p.1 * sin).clamp(0.0, long);
    far(p, (along * cos, along * sin))
}

/// Holds the figure of an angle to `turn` degrees: the arc from the first leg to the second about the vertex, an arrowhead at each end, and the ends of the arc on the legs.
fn holds_angle(s: &Session, id: u32, turn: f64, radius: f64) {
    let drawn = marks(s, id);
    assert!((degrees(s, id) - turn).abs() < 0.06, "the value reads {}, not {turn}", shown(s, id));
    let legs = of(&drawn, Kind::Line);
    let [first, second] = legs.as_slice() else { panic!("two legs: {legs:?}") };
    assert!(near(first[0], (0.0, 0.0)) && near(second[0], (0.0, 0.0)), "both from the vertex: {legs:?}");
    let arcs = of(&drawn, Kind::Arc);
    let [arc] = arcs.as_slice() else { panic!("one arc: {arcs:?}") };
    assert!(arc.iter().all(|p| (far(*p, (0.0, 0.0)) - radius).abs() < 0.01), "{arc:?}");
    let (from, to) = (arc[0], arc[arc.len() - 1]);
    // 0.01 in.
    assert!(from_leg(from, 0.0, far(first[0], first[1])) < 0.254, "{from:?} is on the first leg {first:?}");
    assert!(from_leg(to, turn, far(second[0], second[1])) < 0.254, "{to:?} is on the second leg {second:?}");
    let heads = arrowheads(&drawn);
    assert_eq!(heads.len(), 2, "{heads:?}");
    for end in [from, to] {
        let (_, back) = heads.iter().find(|(tip, _)| near(*tip, end)).unwrap_or_else(|| panic!("an arrowhead at {end:?}: {heads:?}"));
        let (behind, middle) = (back.1.atan2(back.0).to_degrees(), turn / 2.0);
        assert!((behind.rem_euclid(360.0) - middle).abs() < middle, "its back is between the legs: {back:?}");
    }
}

#[test]
fn the_arc_of_an_angle_and_its_value_follow_the_handle() {
    for (short, radius) in [("angle-center", 25.0), ("angle-even", 25.0), ("angle-uneven", 22.82)] {
        let (mut s, id) = dropped(short);
        holds_angle(&s, id, 90.0, radius);
        drag(&mut s, id, "Row_1", (20.0 * 30.0_f64.to_radians().cos(), 10.0));
        holds_angle(&s, id, 30.0, radius);
        run(&mut s, "edit.undo", json!({}));
        holds_angle(&s, id, 90.0, radius);
        // Past the half turn, the arc goes the long way round, as the value says.
        drag(&mut s, id, "Row_1", (0.0, -15.0));
        holds_angle(&s, id, 270.0, radius);
        // The third handle sets the arc's radius.
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_3", "formula": "12 mm"}));
        holds_angle(&s, id, 270.0, 12.0);
    }
}

#[test]
fn the_legs_of_the_angles_are_as_long_as_their_kind_says() {
    let lengths = |s: &Session, id: u32| -> Vec<f64> { of(&marks(s, id), Kind::Line).iter().map(|p| far(p[0], p[1])).collect() };
    let are = |got: Vec<f64>, want: [f64; 2]| got.len() == 2 && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.02);
    for (short, want) in
        [("angle-center", [25.0, 25.0]), ("angle-even", [27.5, 27.5]), ("angle-uneven", [25.1, 34.23]), ("angle-outside", [27.5, 27.5])]
    {
        let (s, id) = dropped(short);
        assert!(are(lengths(&s, id), want), "{short}: {:?}", lengths(&s, id));
    }
    // The second leg goes on to a handle that stands farther out; the even form's stay equal.
    for (short, want) in [("angle-center", [25.0, 60.0]), ("angle-even", [27.5, 27.5]), ("angle-uneven", [25.1, 60.0])] {
        let (mut s, id) = dropped(short);
        drag(&mut s, id, "Row_1", (0.0, 60.0));
        assert!(are(lengths(&s, id), want), "{short}: {:?}", lengths(&s, id));
    }
}

#[test]
fn an_outside_angle_points_in_along_the_arc_from_outside_its_legs() {
    let (s, id) = dropped("angle-outside");
    let drawn = marks(&s, id);
    let arcs = of(&drawn, Kind::Arc);
    assert_eq!(arcs.len(), 2);
    assert!(arcs.iter().flatten().all(|p| (far(*p, (0.0, 0.0)) - 25.0).abs() < 0.01), "on the arc of the angle: {arcs:?}");
    assert!(arcs.iter().flatten().all(|p| p.0 < 0.01 || p.1 < 0.01), "outside the legs: {arcs:?}");
    let heads = arrowheads(&drawn);
    for (tip, back) in [((25.0, 0.0), (25.0, -2.0)), ((0.0, 25.0), (-2.0, 25.0))] {
        assert!(heads.iter().any(|(t, b)| near(*t, tip) && near(*b, back)), "an arrowhead at {tip:?} from {back:?}: {heads:?}");
    }
}

/// Below 5 degrees and at none the legs alone show. A handle on the vertex and an arc of no radius leave every place a number.
#[test]
fn an_angle_with_no_room_for_its_arc_shows_its_legs_alone() {
    for short in ["angle-center", "angle-even", "angle-uneven", "angle-outside"] {
        let (mut s, id) = dropped(short);
        let set = |s: &mut Session, name: &str, formula: &str| {
            run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": name, "formula": formula}));
        };
        for (x, y) in [("20 mm", "1 mm"), ("20 mm", "0 mm"), ("0 mm", "0 mm")] {
            set(&mut s, "Controls.Row_1", x);
            set(&mut s, "Controls.Row_1.Y", y);
            assert_eq!(counts(&marks(&s, id)), [2, 0, 0, 0], "{short} at ({x}, {y})");
        }
        set(&mut s, "Controls.Row_1", "0 mm");
        set(&mut s, "Controls.Row_1.Y", "20 mm");
        set(&mut s, "Controls.Row_3", "0 mm");
        // `marks` holds every place to be finite.
        assert!(!marks(&s, id).is_empty(), "{short}: with no radius");
        assert!((degrees(&s, id) - 90.0).abs() < 0.06, "{short}: the value stays");
    }
}

/// The ends of a dimension in one place: every place of its figure is still a number, and undo gives the figure back.
#[test]
fn a_dimension_of_no_length_keeps_its_places() {
    for (master, _) in KINDS {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, master, AT);
        let first = marks(&s, id);
        let begin = (cell(&s, id, "BeginX"), cell(&s, id, "BeginY"));
        run(&mut s, "shape.set_end", json!({"id": id, "end": "end", "x": begin.0, "y": begin.1}));
        marks(&s, id);
        run(&mut s, "edit.undo", json!({}));
        assert!(same(&marks(&s, id), &first), "{master}: undo brings the figure back");
    }
}

/// An arrowhead and a tail keep their size when an end moves, also to the other side of the begin, and a flip, which gives a dimension its ends the other way round, takes no mark away. A
/// dimension that does not turn is not flipped.
#[test]
fn each_kind_keeps_its_marks_through_a_resize_and_a_flip() {
    let mut wrong = Vec::new();
    for (master, want) in KINDS {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, master, AT);
        let (begin, end) = ((cell(&s, id, "BeginX"), cell(&s, id, "BeginY")), (cell(&s, id, "EndX"), cell(&s, id, "EndY")));
        let mut hold = |s: &Session, when: &str| {
            let got = counts(&marks(s, id));
            if got != want {
                wrong.push(format!("{master} {when}: {got:?}, expected {want:?}"));
            }
        };
        for (when, times) in [("twice as long", 2.0), ("on the other side", -1.5)] {
            let to = (begin.0 + (end.0 - begin.0) * times, begin.1 + (end.1 - begin.1) * times);
            run(&mut s, "shape.set_end", json!({"id": id, "end": "end", "x": to.0, "y": to.1}));
            hold(&s, when);
        }
        let turns = held(&s, id, &CellAddr::direct("LockRotate")).unwrap_or(0.0) == 0.0;
        for axis in ["horizontal", "vertical"] {
            let flipped = s.execute("shape.flip", &json!({"ids": [id], "axis": axis}));
            assert_eq!(flipped.is_ok(), turns, "{master} {axis}: {flipped:?}");
            hold(&s, axis);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The arrowheads, the tails and the whole drop are as large on paper on a page at 1:100 as on one at 1:1.
#[test]
fn each_kind_drops_at_its_paper_size_on_a_page_at_1_to_100() {
    let mut wrong = Vec::new();
    for (master, _) in KINDS {
        let mut one = drawing("metric");
        let id = drop_at(&mut one, master, AT);
        let want = marks(&one, id);
        let mut s = drawing("metric");
        run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
        let id = drop_at(&mut s, master, AT);
        let got = marks_at(&s, id, 100.0);
        if !same(&got, &want) {
            wrong.push(format!("{master}:\n  at 1:1 {want:?}\n  at 1:100 {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} masters:\n{}", wrong.len(), wrong.join("\n"));
}
