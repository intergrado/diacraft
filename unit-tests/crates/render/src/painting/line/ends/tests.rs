use kurbo::{ParamCurveArclen as _, ParamCurveNearest as _};

use super::*;

// ---- The boxes of the marks. ----

/// The base of each size class in points, typed from the table, with class 6 at the 18 (twice class 5's 9).
const POINTS: [f64; 7] = [1.44, 1.8, 2.52, 3.24, 3.96, 9.0, 18.0];

/// Number, then from the vertex back along the line, in `S`: where the mark starts (negative past the vertex), its reach, its spread, how far
/// the shaft stops, and whether the rearmost closed part is solid (an opaque line then overlaps it by the tenth; a stop of 0 runs under
/// the mark to the vertex). Typed from the measured table.
#[rustfmt::skip]
const BOXES: [(i64, f64, f64, f64, f64, bool); 45] = [
    (1, 0.0, 1.0, 2.00, 0.0, false), (2, 0.0, 1.0, 2.00, 0.8, true), (3, 0.0, 2.0, 2.00, 0.0, false), (4, 0.0, 2.0, 2.00, 1.75, true),
    (5, 0.0, 2.0, 2.00, 1.514, true), (6, 0.0, 2.236, 2.00, 1.986, true), (7, 0.0, 2.0, 2.00, 0.0, false), (8, 0.0, 2.0, 2.00, 1.55, true),
    (9, -1.0, 1.0, 2.00, 0.0, false), (10, -0.75, 0.75, 1.5, 0.0, true), (11, -0.75, 0.75, 1.5, 0.0, true), (12, 0.0, 3.0, 2.00, 0.0, false),
    (13, 0.0, 3.0, 2.00, 2.75, true), (14, 0.0, 3.0, 2.00, 3.0, false), (15, 0.0, 1.0, 2.00, 1.0, false), (16, 0.0, 2.0, 2.00, 2.0, false),
    (17, 0.0, 2.0, 2.00, 1.764, false), (18, 0.0, 2.236, 2.00, 2.236, false), (19, 0.0, 2.0, 2.00, 1.8, false), (20, -0.75, 0.75, 1.5, 0.75, false),
    (21, -0.75, 0.75, 1.5, 0.75, false), (22, 0.0, 4.5, 2.24, 4.35, false), (23, 1.0, 3.0, 2.00, 0.0, false), (24, 1.5, 1.5, 1.5, 0.0, false),
    (25, 1.5, 2.25, 1.5, 0.0, false), (26, 1.5, 3.0, 1.5, 0.0, false), (27, 0.0, 1.5, 1.5, 0.0, false), (28, 0.0, 2.25, 1.5, 0.0, false),
    (29, 0.0, 3.0, 1.5, 3.0, false), (30, 0.0, 3.0, 1.5, 3.0, false), (31, 0.0, 2.25, 1.5, 1.5, false), (32, 0.0, 3.0, 1.5, 1.5, false),
    (33, 0.0, 3.75, 1.5, 1.5, false), (34, 0.0, 6.0, 2.24, 5.85, false), (35, -0.075, 2.25, 1.65, 1.5, true), (36, -0.075, 3.0, 1.65, 1.5, true),
    (37, -0.075, 3.75, 1.65, 1.5, true), (38, 0.0, 6.0, 2.24, 5.85, false), (39, 0.0, 4.0, 2.00, 3.75, true), (40, 0.0, 4.0, 2.00, 4.0, false),
    (41, 0.0, 1.5, 1.5, 1.5, false), (42, 0.0, 1.5, 1.5, 0.75, true), (43, 0.0, 4.0, 2.00, 0.0, false), (44, 0.0, 3.0, 2.00, 0.0, false),
    (45, 0.0, 5.0, 2.00, 0.0, false),
];

fn path(build: impl FnOnce(&mut BezPath)) -> BezPath {
    let mut p = BezPath::new();
    build(&mut p);
    p
}

fn open(p: &BezPath) -> OpenEnds {
    match classify(&subpaths(p).remove(0)) {
        Course::Open(open) => open,
        Course::Closed => panic!("closed"),
        Course::Directionless => panic!("directionless"),
    }
}

fn near(v: Vec2, x: f64, y: f64) -> bool {
    (v.x - x).abs() < 1.0e-9 && (v.y - y).abs() < 1.0e-9
}

#[test]
fn the_walk_in_from_each_end_skips_segments_with_no_length() {
    // (0, 0) to (3, 0), the last vertex repeated twice and the first once: the tips stay on the vertices, and the directions are the real
    // segment's, pointing back along the path from each tip.
    let p = path(|p| {
        p.move_to((0.0, 0.0));
        p.line_to((0.0, 0.0));
        p.line_to((3.0, 0.0));
        p.line_to((3.0, 0.0));
        p.line_to((3.0, 0.0));
    });
    let ends = open(&p);
    assert_eq!((ends.begin, ends.end), (Point::new(0.0, 0.0), Point::new(3.0, 0.0)));
    assert!(near(ends.begin_back, 1.0, 0.0) && near(ends.end_back, -1.0, 0.0), "{:?} {:?}", ends.begin_back, ends.end_back);
}

#[test]
fn a_curve_before_a_repeated_vertex_gives_its_own_end_tangent() {
    // A cubic arriving at (3, 1) travelling along +x, then a LineTo onto (3, 1): the direction at the end is the cubic's.
    let p = path(|p| {
        p.move_to((0.0, 0.0));
        p.curve_to((0.0, 1.0), (2.0, 1.0), (3.0, 1.0));
        p.line_to((3.0, 1.0));
    });
    let ends = open(&p);
    assert!(near(ends.end_back, -1.0, 0.0) && near(ends.begin_back, 0.0, 1.0), "{:?} {:?}", ends.begin_back, ends.end_back);
}

#[test]
fn a_path_of_segments_with_no_length_has_no_direction_and_a_closed_one_is_closed_whatever_repeats() {
    let dot = path(|p| {
        p.move_to((1.0, 1.0));
        p.line_to((1.0, 1.0));
        p.line_to((1.0, 1.0));
    });
    assert!(matches!(classify(&subpaths(&dot).remove(0)), Course::Directionless));
    let square = path(|p| {
        p.move_to((0.0, 0.0));
        p.line_to((1.0, 0.0));
        p.line_to((1.0, 0.0));
        p.line_to((1.0, 1.0));
        p.line_to((0.0, 0.0));
        p.line_to((0.0, 0.0));
    });
    assert!(matches!(classify(&subpaths(&square).remove(0)), Course::Closed));
}

#[test]
fn the_walk_over_a_million_segments_with_no_length_is_linear_and_finds_the_real_one() {
    // Hostile: a path of a million repeated vertices with one real segment in the middle. The walk is linear and allocates nothing.
    let p = path(|p| {
        p.move_to((0.0, 0.0));
        for _ in 0..500_000 {
            p.line_to((0.0, 0.0));
        }
        p.line_to((2.0, 0.0));
        for _ in 0..500_000 {
            p.line_to((2.0, 0.0));
        }
    });
    // Counted, not timed: the walk asks about each segment at most once in all (from the start until a real segment, from the end until
    // one), 1,000,002 asks for the 1,000,001 segments. A walk that began again at each step would be the square of that.
    let segments = subpaths(&p).remove(0).len();
    crate::tally::reset_tangents();
    let ends = open(&p);
    assert!(near(ends.begin_back, 1.0, 0.0) && near(ends.end_back, -1.0, 0.0));
    let asked = crate::tally::tangents();
    assert!((segments..=segments + 2).contains(&asked), "{asked} segments asked about, of {segments}");
}

/// The line of the tests: 10 inches along x. Its two vertices are (0, 0), where a mark's back runs toward +x, and (10, 0), toward -x.
fn straight() -> BezPath {
    path(|p| {
        p.move_to((0.0, 0.0));
        p.line_to((10.0, 0.0));
    })
}

/// The marks of `number` on one end of the straight line, in paper inches.
fn marked(number: i64, at_begin: bool, size: i64, weight: f64, see_through: bool) -> Ends {
    let (begin, end) = if at_begin { (number, 0) } else { (0, number) };
    let request = Request { begin, end, begin_size: size, end_size: size, weight, see_through, begin_custom: None, end_custom: None, tips: None };
    plan(&straight(), &request, false).ends.expect("a mark is drawn")
}

/// A point of a mark as (distance back from its vertex, across), in `S`.
fn in_s(p: Point, at_begin: bool, s: f64) -> (f64, f64) {
    let back = if at_begin { p.x } else { 10.0 - p.x };
    (back / s, (if at_begin { p.y } else { -p.y }) / s)
}

fn drawn_box(ends: &Ends) -> kurbo::Rect {
    [&ends.fill, &ends.strokes].iter().filter(|p| !p.elements().is_empty()).map(|p| p.bounding_box()).reduce(|a, b| a.union(b)).expect("ink")
}

/// The outline of a mark at the end passes through these points of the table, (back, across) in `S`.
fn passes(path: &BezPath, s: f64, points: &[(f64, f64)]) {
    for &(back, across) in points {
        let off = distance_to(path, Point::new(10.0 - back * s, across * s)) / s;
        assert!(off < 2.0e-3, "({back}, {across}) is {off} S off");
    }
}

/// Where a mark lies, from the geometry the renderer made: (start, reach, spread, how far the shaft stops), in `S`.
fn measure(ends: &Ends, at_begin: bool, s: f64) -> (f64, f64, f64, f64) {
    let (ink, shaft) = (drawn_box(ends), ends.shaft.bounding_box());
    let (start, reach, stop) =
        if at_begin { (ink.x0 / s, ink.x1 / s, shaft.x0 / s) } else { ((10.0 - ink.x1) / s, (10.0 - ink.x0) / s, (10.0 - shaft.x1) / s) };
    (start, reach, (ink.y1 - ink.y0) / s, stop)
}

fn close(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    [(a.0, b.0), (a.1, b.1), (a.2, b.2), (a.3, b.3)].iter().all(|(x, y)| (x - y).abs() < 2.0e-3)
}

/// Every vertex of a path as (back, across) in `S`, sorted, so that two polygons compare whatever vertex they start at.
fn vertices(path: &BezPath, at_begin: bool, s: f64) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = path
        .elements()
        .iter()
        .filter_map(|el| match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => Some(in_s(p, at_begin, s)),
            _ => None,
        })
        .map(|(a, b)| ((a * 1.0e6).round() / 1.0e6, (b * 1.0e6).round() / 1.0e6))
        .collect();
    out.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    out
}

/// Where the crossbars of a mark lie, in `S` back from the vertex: the strokes of two points across the line, as long as 1.5.
fn crossbars(ends: &Ends, s: f64) -> Vec<f64> {
    let mut found = Vec::new();
    let mut pen = None;
    let mut start = None;
    for el in ends.strokes.elements() {
        match *el {
            PathEl::MoveTo(p) => (pen, start) = (Some(p), Some(p)),
            PathEl::LineTo(q) => {
                if let (Some(p), Some(first)) = (pen, start) {
                    // A bar is a subpath of exactly these two points.
                    if p == first && (p.x - q.x).abs() < 1.0e-12 && ((p.y - q.y).abs() / s - 1.5).abs() < 1.0e-9 {
                        found.push(((10.0 - p.x) / s * 1.0e6).round() / 1.0e6);
                    }
                }
                pen = Some(q);
                start = None;
            }
            _ => (pen, start) = (None, None),
        }
    }
    found.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    found
}

#[test]
fn every_line_end_fills_its_box_and_stops_the_shaft_where_the_rules_say_at_two_classes_and_two_weights() {
    // Both ends, classes 2 and 6 (6 at the 18 points), weights 0.01 and 0.05 inch, an opaque line and a
    // see-through one: the box is measured on what `plan` drew, against numbers typed from the spec.
    let mut wrong = Vec::new();
    for (number, front, reach, spread, stop, solid_back) in BOXES {
        for at_begin in [false, true] {
            for size in [2_i64, 6] {
                for weight in [0.01, 0.05] {
                    for see_through in [false, true] {
                        let s = POINTS[usize::try_from(size).expect("a small class")] / 72.0 + weight;
                        let got = measure(&marked(number, at_begin, size, weight, see_through), at_begin, s);
                        let overlap = if solid_back && !see_through && stop > 0.0 { 0.1 } else { 0.0 };
                        let want = (front, reach, spread, stop - overlap);
                        if !close(got, want) {
                            wrong.push(format!(
                                "{number} at_begin {at_begin} size {size} weight {weight} see_through {see_through}: got {got:?}, want {want:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} cases wrong, the first:\n{}", wrong.len(), wrong.iter().take(10).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn number_8_is_a_solid_head_with_its_back_hollowed_to_1_764_in_the_box_of_number_4() {
    // 8 is the solid `head(full, hollowed)`: the tip, the two back corners at 2 back and 1 across, the middle of each side and the apex.
    // The box is 4's (2 back, 2 across), and the shaft stops at 1.55.
    let s = 0.035 + 0.02;
    let ends = marked(8, false, 2, 0.02, false);
    assert!(ends.strokes.elements().is_empty(), "solid: nothing is stroked");
    passes(&ends.fill, s, &[(0.0, 0.0), (1.764, 0.0), (2.0, -1.0), (2.0, 1.0), (1.103, 0.294), (1.103, -0.294)]);
    let four = marked(4, false, 2, 0.02, false);
    let (a, b) = (drawn_box(&ends), drawn_box(&four));
    assert!(
        (a.x0 - b.x0).abs() < 1.0e-9 && (a.x1 - b.x1).abs() < 1.0e-9 && (a.y0 - b.y0).abs() < 1.0e-9 && (a.y1 - b.y1).abs() < 1.0e-9,
        "{a:?} {b:?}"
    );
    // Opaque and solid: the shaft stops 0.1 S inside the stop.
    assert!((10.0 - ends.shaft.bounding_box().x1 - 1.45 * s).abs() < 1.0e-9);
}

#[test]
fn number_19_is_the_same_head_hollow_and_its_shaft_stops_at_1_8() {
    // `ring(head(slim, hollowed))`, in 8's box, which is 4's. Hollow: the outline is stroked and nothing is filled, and the shaft stops
    // exactly at 1.8 whatever the line (nothing is overlapped, so nothing shows inside the ring).
    let s = 0.035 + 0.02;
    for see_through in [false, true] {
        let ends = marked(19, false, 2, 0.02, see_through);
        assert!(ends.fill.elements().is_empty(), "hollow: nothing is filled");
        passes(&ends.strokes, s, &[(0.0, 0.0), (1.764, 0.0), (2.0, -1.0), (2.0, 1.0), (1.118, 0.264), (1.118, -0.264)]);
        assert!((10.0 - ends.shaft.bounding_box().x1 - 1.8 * s).abs() < 1.0e-9, "see_through {see_through}");
    }
    let (a, b) = (drawn_box(&marked(19, false, 2, 0.02, false)), drawn_box(&marked(8, false, 2, 0.02, false)));
    assert!((a.x0 - b.x0).abs() < 1.0e-9 && (a.x1 - b.x1).abs() < 1.0e-9 && (a.y0 - b.y0).abs() < 1.0e-9 && (a.y1 - b.y1).abs() < 1.0e-9);
}

#[test]
fn number_18_takes_6s_box_and_40_takes_39s_in_one_paint() {
    let s = 0.035 + 0.02;
    // 18 is 6's head hollow: the bulging back at 2.236 in the middle and the corners at 2 back and 1 across.
    let eighteen = marked(18, false, 2, 0.02, false);
    assert!(eighteen.fill.elements().is_empty());
    passes(&eighteen.strokes, s, &[(0.0, 0.0), (2.0, -1.0), (2.0, 1.0), (2.236, 0.0), (1.0, 0.5), (1.0, -0.5)]);
    // 40 is 39's two triangles, hollow: both outlined, none filled.
    let forty = marked(40, false, 2, 0.02, false);
    assert!(forty.fill.elements().is_empty());
    assert_eq!(forty.strokes.elements().iter().filter(|e| matches!(e, PathEl::ClosePath)).count(), 2);
}

#[test]
fn a_disc_with_a_hollow_long_diamond_is_a_solid_disc_and_an_outlined_diamond_and_the_shaft_stops_at_5_85() {
    // 38 is a solid `disc(0.75, 0.75)` and `ring(diamond(1.5, 6, 1.12))`. The rearmost part is hollow, so even an opaque line stops at its
    // stop, not 0.1 S inside it.
    let s = 0.035 + 0.02;
    let ends = marked(38, false, 2, 0.02, false);
    assert!(!ends.fill.elements().is_empty() && !ends.strokes.elements().is_empty());
    let filled = ends.fill.bounding_box();
    assert!(((10.0 - filled.x1) / s).abs() < 1.0e-3 && ((10.0 - filled.x0) / s - 1.5).abs() < 1.0e-3, "the disc, 0 to 1.5: {filled:?}");
    assert!((10.0 - ends.shaft.bounding_box().x1 - 5.85 * s).abs() < 1.0e-9);
    // 34 is the same mark with a hollow disc: nothing filled.
    assert!(marked(34, false, 2, 0.02, false).fill.elements().is_empty());
}

#[test]
fn the_solid_disc_with_bars_is_a_tenth_larger_than_the_hollow_one() {
    // 35 to 37: 1.65 across, from 0.075 past the vertex to 1.575 behind it. 31 to 33 keep 1.5 across, from the vertex.
    let s = 0.035 + 0.02;
    for number in [35, 36, 37] {
        let disc = marked(number, false, 2, 0.02, false).fill.bounding_box();
        let (from, to) = ((10.0 - disc.x1) / s, (10.0 - disc.x0) / s);
        assert!((from + 0.075).abs() < 1.0e-3 && (to - 1.575).abs() < 1.0e-3 && (disc.height() / s - 1.65).abs() < 1.0e-3, "{number}: {from} {to}");
    }
    let ring = marked(31, false, 2, 0.02, false).hollow.remove(0).bounding_box();
    assert!((ring.height() / s - 1.5).abs() < 1.0e-3);
}

#[test]
fn the_slanted_strokes_lean_as_measured() {
    // With the line leaving the vertex to the right: 9 goes from lower left to upper right, 23 from upper left to lower right and crosses
    // the line between 1 and 3 behind the vertex.
    let s = 0.035 + 0.02;
    let line = |number: i64| {
        let ends = marked(number, true, 2, 0.02, false);
        let points: Vec<(f64, f64)> = ends
            .strokes
            .elements()
            .iter()
            .filter_map(|el| match *el {
                PathEl::MoveTo(p) | PathEl::LineTo(p) => Some(in_s(p, true, s)),
                _ => None,
            })
            .collect();
        let mut points: Vec<(f64, f64)> = points.iter().map(|(a, b)| ((a * 1.0e6).round() / 1.0e6, (b * 1.0e6).round() / 1.0e6)).collect();
        points.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
        points
    };
    assert_eq!(line(9), vec![(-1.0, -1.0), (1.0, 1.0)]);
    assert_eq!(line(23), vec![(1.0, 1.0), (3.0, -1.0)]);
}

#[test]
fn the_fork_and_disc_has_a_middle_stroke_from_the_vertex_to_the_disc() {
    // 29: the two strokes of the fork meet 1.5 behind the vertex, and a third stroke runs along the line from the vertex to the disc there.
    let s = 0.035 + 0.02;
    let ends = marked(29, false, 2, 0.02, false);
    let mut strokes: Vec<Vec<(f64, f64)>> = Vec::new();
    for el in ends.strokes.elements() {
        match *el {
            PathEl::MoveTo(p) => strokes.push(vec![in_s(p, false, s)]),
            PathEl::LineTo(p) => strokes.last_mut().expect("a stroke").push(in_s(p, false, s)),
            _ => {}
        }
    }
    let round = |v: f64| (v * 1.0e6).round() / 1.0e6;
    let has = |from: (f64, f64), to: (f64, f64)| {
        strokes.iter().any(|stroke| {
            let ends = [stroke.first(), stroke.last()].map(|p| p.map(|p| (round(p.0), round(p.1))));
            ends == [Some(from), Some(to)] || ends == [Some(to), Some(from)]
        })
    };
    assert!(has((0.0, 0.0), (1.5, 0.0)), "{strokes:?}");
}

#[test]
fn the_crossbars_sit_where_the_rule_puts_them() {
    // A bar leading a mark lies at 1.5 (24, 25's first, 26's first), one behind it 0.75 further back (25 at 2.25, 26 at 2.25 and 3, a disc
    // and bars at 2.25, 3 and 3.75). 28's bar lies at 2.25, an open head's at 3, two open heads' at 5, and 30's at 0.75, as measured.
    let want: [(i64, &[f64]); 15] = [
        (24, &[1.5]),
        (25, &[1.5, 2.25]),
        (26, &[1.5, 2.25, 3.0]),
        (28, &[2.25]),
        (30, &[0.75]),
        (31, &[2.25]),
        (32, &[2.25, 3.0]),
        (33, &[2.25, 3.0, 3.75]),
        (35, &[2.25]),
        (36, &[2.25, 3.0]),
        (37, &[2.25, 3.0, 3.75]),
        (44, &[3.0]),
        (45, &[5.0]),
        (27, &[]),
        (43, &[]),
    ];
    let s = 0.035 + 0.02;
    for (number, bars) in want {
        assert_eq!(crossbars(&marked(number, false, 2, 0.02, false), s), bars.to_vec(), "number {number}");
    }
}

#[test]
fn number_7_bends_its_strokes_and_5_and_6_take_their_measured_backs() {
    let s = 0.035 + 0.02;
    let seven = marked(7, false, 2, 0.02, false);
    passes(&seven.strokes, s, &[(0.0, 0.0), (1.118, 0.264), (1.118, -0.264), (2.0, -1.0), (2.0, 1.0)]);
    passes(&marked(5, false, 2, 0.02, false).fill, s, &[(0.0, 0.0), (1.0, 0.5), (1.764, 0.0), (2.0, -1.0), (2.0, 1.0)]);
    passes(&marked(6, false, 2, 0.02, false).fill, s, &[(0.0, 0.0), (1.0, -0.5), (2.236, 0.0), (2.0, -1.0), (2.0, 1.0)]);
}

#[test]
fn closed_parts_are_painted_by_number_solid_ones_filled_and_hollow_ones_stroked() {
    // The Paint column, by part: the pure solids fill only; 35 to 38 fill their disc and stroke what else they have; every other number
    // strokes only (open strokes, outlines of hollow parts).
    let pure_solid = [2, 4, 5, 6, 8, 10, 11, 13, 39, 42];
    let mixed = [35, 36, 37, 38];
    for (number, ..) in BOXES {
        let ends = marked(number, false, 2, 0.02, false);
        let (filled, stroked) = (!ends.fill.elements().is_empty(), !ends.strokes.elements().is_empty());
        let want = if pure_solid.contains(&number) {
            (true, false)
        } else if mixed.contains(&number) {
            (true, true)
        } else {
            (false, true)
        };
        assert_eq!((filled, stroked), want, "number {number}");
    }
}

#[test]
fn a_square_is_four_distinct_corners_a_half_side_of_0_75_from_the_vertex_solid_for_11_and_hollow_for_21() {
    // -0.75 to 0.75, spread 1.5: the box alone would pass a square with two corners on one another, so the corners are checked.
    let s = 0.035 + 0.02;
    let corners = vec![(-0.75, -0.75), (-0.75, 0.75), (0.75, -0.75), (0.75, 0.75)];
    let solid = marked(11, false, 2, 0.02, false);
    assert!(solid.strokes.elements().is_empty());
    assert_eq!(vertices(&solid.fill, false, s), corners);
    let hollow = marked(21, false, 2, 0.02, false);
    assert!(hollow.fill.elements().is_empty());
    assert_eq!(vertices(&hollow.strokes, false, s), corners);
}

#[test]
fn a_forms_back_is_how_far_it_reaches_and_the_rearmost_closed_part_decides_the_overlap() {
    // The helpers themselves: a polygon reaches to its farthest vertex, a disc or a square to its centre plus its radius.
    assert_eq!(Form::Poly(vec![(0.0, 0.0), (2.0, 1.0), (1.5, 0.0)]).back(), 2.0);
    assert_eq!(Form::Poly(vec![(-3.0, 0.0), (-1.0, 1.0)]).back(), -1.0);
    assert_eq!(Form::Disc(2.25, 0.75).back(), 3.0);
    assert_eq!(Form::Square(0.5, 0.75).back(), 1.25);
    // The part furthest back decides whether the overlap applies, whatever order the art lists its parts in.
    let made = |pieces: Vec<Piece>| Art { pieces, stop: 3.0 };
    let near = || Form::Poly(vec![(0.0, 0.0), (2.0, 1.0), (2.0, -1.0)]);
    let far = || Form::Disc(2.25, 0.75);
    assert!(!made(vec![solid(near()), ring(far())]).solid_back());
    assert!(!made(vec![ring(far()), solid(near())]).solid_back());
    assert!(made(vec![solid(far()), ring(near())]).solid_back());
    assert!(made(vec![ring(near()), solid(far())]).solid_back());
    // Open pieces have no back to stop at, and a mark with no closed part has no solid back.
    assert!(made(vec![bar(5.0), solid(near())]).solid_back());
    assert!(!made(vec![bar(5.0), open_head(0.0, 3.0)]).solid_back());
    // No mark has two closed parts that end at the same place, so that no tie is left to decide.
    for number in 1..=45 {
        let backs: Vec<f64> = art(number)
            .expect("an art")
            .pieces
            .iter()
            .filter_map(|p| if let Piece::Closed(form, _) = p { Some(form.back()) } else { None })
            .collect();
        for (i, a) in backs.iter().enumerate() {
            assert!(backs.iter().skip(i + 1).all(|b| (a - b).abs() > 1.0e-9), "number {number}: {backs:?}");
        }
    }
}

/// The reach is the length of the box each mark is drawn in, in units of `S`; a number that draws none reaches nowhere.
#[test]
fn a_line_end_reaches_as_far_in_as_its_box_is_long() {
    let s = unit(4, 1.0 / 72.0);
    for (number, long) in [
        (4, 2.0),
        (5, 2.0),
        (6, 2.236),
        (16, 2.0),
        (10, 0.75),
        (21, 0.75),
        (22, 4.5),
        (23, 3.0),
        (24, 1.5),
        (27, 1.5),
        (29, 3.0),
        (35, 2.25),
        (39, 4.0),
        (40, 4.0),
        (42, 1.5),
        (45, 5.0),
        (0, 0.0),
        (99, 0.0),
    ] {
        assert!((line_end_reach(number, 4, 1.0 / 72.0) - long * s).abs() < 1.0e-12, "{number}");
    }
}

#[test]
fn a_size_class_is_its_base_plus_the_weight_class_6_is_18_points_and_other_numbers_read_as_class_2() {
    // The bases: class 6 is 18 points, twice class 5's, and a number outside 0 to 6 takes class 2's.
    for (class, points) in POINTS.iter().enumerate() {
        let class = i64::try_from(class).expect("small");
        for weight in [0.0, 0.01, 0.5] {
            assert!((unit(class, weight) - (points / 72.0 + weight)).abs() < 1.0e-12, "class {class} weight {weight}");
        }
    }
    assert!((COLOSSAL_BASE * 72.0 - 18.0).abs() < 1.0e-12 && (COLOSSAL_BASE - 2.0 * SIZE_BASE[5]).abs() < 1.0e-12);
    for outside in [-1, 7, 8, 254, i64::MAX, i64::MIN] {
        assert!((unit(outside, 0.02) - (2.52 / 72.0 + 0.02)).abs() < 1.0e-12, "class {outside}");
    }
    // A weight below 0 adds nothing.
    assert!((unit(2, -1.0) - 2.52 / 72.0).abs() < 1.0e-12);
    assert!(size_is_standin(-1) && size_is_standin(7) && size_is_standin(i64::MAX));
    assert!((0..=6).all(|class| !size_is_standin(class)));
}

#[test]
fn a_mark_is_drawn_for_the_numbers_1_to_45_and_for_no_other() {
    assert!((1..=45).all(is_drawn));
    for other in [0, 46, 47, 99, 253, 254, 255, 1000, -1, i64::MAX, i64::MIN] {
        assert!(!is_drawn(other), "{other}");
    }
}

// ---- The vectors of the measured places. ----

/// A line 400 points long along x, in inches.
fn long_line() -> BezPath {
    path(|p| {
        p.move_to((0.0, 0.0));
        p.line_to((400.0 / 72.0, 0.0));
    })
}

/// The mark at the beginning of the long line, at `size` on a line of `weight` points; `see_through` as the line is.
fn on_long(number: i64, size: i64, weight: f64, see_through: bool) -> Ends {
    marked_on(&long_line(), number, true, size, weight / 72.0, see_through)
}

/// Every end of a stroke of `ends` as points, in points.
fn strokes_pt(ends: &Ends) -> Vec<Vec<(f64, f64)>> {
    let mut out: Vec<Vec<(f64, f64)>> = Vec::new();
    for el in ends.strokes.elements() {
        match *el {
            PathEl::MoveTo(p) => out.push(vec![(p.x * 72.0, p.y * 72.0)]),
            PathEl::LineTo(p) => out.last_mut().expect("a stroke").push((p.x * 72.0, p.y * 72.0)),
            _ => {}
        }
    }
    out
}

/// Whether some stroke runs between `a` and `b`, either way round, to 0.01 point.
fn strokes_between(ends: &Ends, a: (f64, f64), b: (f64, f64)) -> bool {
    let near = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 0.01 && (p.1 - q.1).abs() < 0.01;
    strokes_pt(ends).iter().any(|s| s.first().zip(s.last()).is_some_and(|(&p, &q)| (near(p, a) && near(q, b)) || (near(p, b) && near(q, a))))
}

/// The box of the filled parts, or of the rings, in points.
fn box_pt(path: &BezPath) -> (f64, f64, f64, f64) {
    let b = path.bounding_box();
    (b.x0 * 72.0, b.y0 * 72.0, b.x1 * 72.0, b.y1 * 72.0)
}

fn near_box(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    [(a.0, b.0), (a.1, b.1), (a.2, b.2), (a.3, b.3)].iter().all(|(x, y)| (x - y).abs() < 0.05)
}

#[test]
fn the_vector_end_v18_holds_the_places_of_the_marks() {
    // A line of 1 point at size 6 (`S` 19 points): the places of 29, 9, 23, 10, 42 and 35, and the bars of 28, 44 and 45.
    let fork = on_long(29, 6, 1.0, false);
    assert!(strokes_between(&fork, (0.0, 0.0), (28.5, 0.0)), "{:?}", strokes_pt(&fork));
    assert!(strokes_between(&on_long(9, 6, 1.0, false), (-19.0, -19.0), (19.0, 19.0)));
    assert!(strokes_between(&on_long(23, 6, 1.0, false), (19.0, 19.0), (57.0, -19.0)));
    let end = marked_on(&long_line(), 23, false, 6, 1.0 / 72.0, false);
    assert!(strokes_between(&end, (381.0, -19.0), (343.0, 19.0)), "turned by 180 degrees: {:?}", strokes_pt(&end));
    let disc = |number: i64| box_pt(&on_long(number, 6, 1.0, false).fill);
    assert!(near_box(disc(10), (-14.25, -14.25, 14.25, 14.25)), "{:?}", disc(10));
    assert!(near_box(disc(42), (0.0, -14.25, 28.5, 14.25)), "{:?}", disc(42));
    assert!(near_box(disc(35), (-1.425, -15.675, 29.925, 15.675)), "{:?}", disc(35));
    assert!(strokes_between(&on_long(35, 6, 1.0, false), (42.75, -14.25), (42.75, 14.25)));
    for (number, at) in [(28, 42.75), (44, 57.0), (45, 95.0)] {
        let ends = on_long(number, 6, 1.0, false);
        assert!(strokes_between(&ends, (at, -14.25), (at, 14.25)), "{number}: {:?}", strokes_pt(&ends));
    }
}

#[test]
fn the_vector_end_v19_holds_where_the_line_begins() {
    // The stops on a see-through line, then on an opaque one, where an opaque solid mark is overlapped by 0.1 `S`.
    let begins = |number: i64, see_through: bool| on_long(number, 6, 1.0, see_through).shaft.bounding_box().x0 * 72.0;
    let small = |number: i64, see_through: bool| on_long(number, 4, 4.0, see_through).shaft.bounding_box().x0 * 72.0;
    let see =
        [(4, 33.25, 13.93), (13, 52.25, 21.89), (5, 28.766, 12.051), (8, 29.45, 12.338), (22, 82.65, 34.626), (38, 111.15, 46.566), (10, 0.0, 0.0)];
    for (number, big, little) in see {
        assert!((begins(number, true) - big).abs() < 0.01, "{number}: {}", begins(number, true));
        assert!((small(number, true) - little).abs() < 0.01, "{number} small: {}", small(number, true));
    }
    for (number, big, little) in [(4, 31.35, 13.134), (13, 50.35, 21.094), (10, 0.0, 0.0), (22, 82.65, 34.626), (38, 111.15, 46.566)] {
        assert!((begins(number, false) - big).abs() < 0.01, "{number}: {}", begins(number, false));
        assert!((small(number, false) - little).abs() < 0.01, "{number} small: {}", small(number, false));
    }
}

#[test]
fn the_vector_end_v7_holds_the_shaft_under_number_4() {
    // A path of 100 points with `EndArrow` 4 at size 2 and a weight of 1 point (`S` 3.52): the shaft ends at 94.192 on an opaque line
    // and at 93.84 on a see-through one, and runs to 100 with number 1.
    let line = path(|p| {
        p.move_to((0.0, 0.0));
        p.line_to((100.0 / 72.0, 0.0));
    });
    let ends_at = |number: i64, see_through: bool| marked_on(&line, number, false, 2, 1.0 / 72.0, see_through).shaft.bounding_box().x1 * 72.0;
    assert!((ends_at(4, false) - 94.192).abs() < 0.001, "{}", ends_at(4, false));
    assert!((ends_at(4, true) - 93.84).abs() < 0.001, "{}", ends_at(4, true));
    assert!((ends_at(1, false) - 100.0).abs() < 0.001);
}

// ---- Each end looks at its own part of the line alone. ----

/// The line that runs 3 inches along x and then turns a corner up by `rise`, its two vertices at (0, 0) and (3, `rise`); `at_begin` runs
/// it the other way round, so that the mark is at the other end.
fn bent(rise: f64, at_begin: bool) -> BezPath {
    path(|p| {
        if at_begin {
            p.move_to((3.0, rise));
            p.line_to((3.0, 0.0));
            p.line_to((0.0, 0.0));
        } else {
            p.move_to((0.0, 0.0));
            p.line_to((3.0, 0.0));
            p.line_to((3.0, rise));
        }
    })
}

/// The marks of `number` on `p` at the begin or the end, with no custom end.
fn marked_on(p: &BezPath, number: i64, at_begin: bool, size: i64, weight: f64, see_through: bool) -> Ends {
    let (begin, end) = if at_begin { (number, 0) } else { (0, number) };
    let request = Request { begin, end, begin_size: size, end_size: size, weight, see_through, begin_custom: None, end_custom: None, tips: None };
    plan(p, &request, false).ends.expect("a mark is drawn")
}

/// The length of a path's pieces, in paper inches.
fn length(p: &BezPath) -> f64 {
    subpaths(p).iter().flatten().map(|seg| seg.arclen(1.0e-9)).sum()
}

/// A path of `steps` pieces, each `step` inches long, the direction turning by `turn` degrees at every joint.
fn stepped(steps: usize, step: f64, turn: f64) -> BezPath {
    path(|p| {
        p.move_to((0.0, 0.0));
        let (mut at, mut heading) = (Point::ZERO, 0.0);
        for _ in 0..steps {
            heading += turn.to_radians();
            at += Vec2::from_angle(heading) * step;
            p.line_to(at);
        }
    })
}

#[test]
fn a_solid_head_on_an_opaque_line_keeps_the_shaft_whole_when_the_cut_passes_a_corner() {
    // (0, 0) to (3, 0) to (3, 0.1), end 4 at class 5 and weight 0.025: the head is 0.3 inch long and the cut 0.2475, longer than the last
    // piece. So the shaft is not cut at this end: it keeps the whole level piece and runs on to the vertex. The same with a last piece 0.02
    // long, and both again with the head at the beginning.
    for rise in [0.1, 0.02] {
        for at_begin in [false, true] {
            let ends = marked_on(&bent(rise, at_begin), 4, at_begin, 5, 0.025, false);
            let got = length(&ends.shaft);
            assert!((got - (3.0 + rise)).abs() < 1.0e-9, "rise {rise} at_begin {at_begin}: shaft {got}");
        }
    }
}

#[test]
fn a_hollow_head_a_see_through_line_and_a_custom_end_cut_nothing_off_a_part_shorter_than_their_stop() {
    // The same line: a hollow head (19), a see-through line under 4 and a custom end look at the last piece alone, which is shorter than what
    // they would cut: the line is drawn whole, through the figure to its tip.
    for rise in [0.1, 0.02] {
        for at_begin in [false, true] {
            let p = bent(rise, at_begin);
            let hollow = marked_on(&p, 19, at_begin, 5, 0.025, false);
            assert!((length(&hollow.shaft) - (3.0 + rise)).abs() < 1.0e-9, "hollow, rise {rise} at_begin {at_begin}");
            let clear = marked_on(&p, 4, at_begin, 5, 0.025, true);
            assert!((length(&clear.shaft) - (3.0 + rise)).abs() < 1.0e-9, "see-through, rise {rise} at_begin {at_begin}");
            let custom = CustomEnd { fill: BezPath::new(), strokes: BezPath::new(), parts: Vec::new(), upright: false, trim: 0.285 };
            let request = Request {
                begin: 0,
                end: 0,
                begin_size: 5,
                end_size: 5,
                weight: 0.025,
                see_through: false,
                begin_custom: at_begin.then(|| custom.clone()),
                end_custom: (!at_begin).then_some(custom),
                tips: None,
            };
            let custom = plan(&p, &request, false).ends.expect("a custom end is placed");
            assert!((length(&custom.shaft) - (3.0 + rise)).abs() < 1.0e-9, "custom, rise {rise} at_begin {at_begin}");
        }
    }
}

#[test]
fn a_curve_made_of_five_degree_steps_is_cut_as_before() {
    // 36 pieces of 0.1 inch, each turned by 5 degrees: no joint turns by more than 15, so the cut is measured along the path as before,
    // 0.2475 inch from the vertex, and a path shorter than the cut is left with nothing.
    let ends = marked_on(&stepped(36, 0.1, 5.0), 4, false, 5, 0.025, false);
    let got = length(&ends.shaft);
    assert!((got - (3.6 - 0.2475)).abs() < 1.0e-6, "shaft {got}");
    let short = marked_on(&stepped(2, 0.1, 5.0), 4, false, 5, 0.025, false);
    assert!((length(&short.shaft) - 0.2).abs() < 1.0e-9, "a line no longer than the cut is drawn whole");
}

#[test]
fn two_ends_on_one_straight_line_cut_each_for_itself_and_what_lies_between_the_stops_is_drawn() {
    // 0.4 inch with 4 at both ends at class 5: each cuts 0.2475, so the stops are 0.2475 and 0.1525 from the begin, past one another.
    let p = path(|p| {
        p.move_to((0.0, 0.0));
        p.line_to((0.4, 0.0));
    });
    let request =
        Request { begin: 4, end: 4, begin_size: 5, end_size: 5, weight: 0.025, see_through: false, begin_custom: None, end_custom: None, tips: None };
    let shaft = plan(&p, &request, false).ends.expect("two marks").shaft.bounding_box();
    assert!((shaft.x0 - 0.1525).abs() < 1.0e-6 && (shaft.x1 - 0.2475).abs() < 1.0e-6, "{shaft:?}");
}

/// The line that runs 3 inches along x, goes aside by `jog` and then 0.1 inch on, or `turned` up; `at_begin` runs it the other way round.
fn jogged(jog: f64, turned: bool, at_begin: bool) -> BezPath {
    let last = if turned { (3.0 + jog, 0.1) } else { (3.1, jog) };
    let aside = if turned { (3.0 + jog, jog) } else { (3.0, jog) };
    let mut points = [(0.0, 0.0), (3.0, 0.0), aside, last];
    if at_begin {
        points.reverse();
    }
    path(|p| {
        p.move_to(points[0]);
        points.iter().skip(1).for_each(|point| p.line_to(*point));
    })
}

/// The length of the shaft on `p` with, at the end or the begin, a solid head on an opaque line, a hollow head, the solid head on a see-through line, and a custom end; and what each of them cuts.
fn shafts(p: &BezPath, at_begin: bool) -> [(f64, f64); 4] {
    let custom = CustomEnd { fill: BezPath::new(), strokes: BezPath::new(), parts: Vec::new(), upright: false, trim: 0.285 };
    let request = Request {
        begin: 0,
        end: 0,
        begin_size: 5,
        end_size: 5,
        weight: 0.025,
        see_through: false,
        begin_custom: at_begin.then(|| custom.clone()),
        end_custom: (!at_begin).then_some(custom),
        tips: None,
    };
    let custom = plan(p, &request, false).ends.expect("a custom end is placed");
    let mark = |number: i64, see_through: bool| length(&marked_on(p, number, at_begin, 5, 0.025, see_through).shaft);
    [(mark(4, false), 0.2475), (mark(16, false), 0.3), (mark(4, true), 0.2625), (length(&custom.shaft), 0.285)]
}

#[test]
fn a_jog_too_short_to_see_is_no_corner() {
    // The line goes on its way behind the jog, so each cut is measured along the path over it. The head is 0.3 inch long, and the piece behind the jog 0.1.
    for jog in [0.000_2, 0.001_9] {
        for at_begin in [false, true] {
            for (at, (shaft, cut)) in shafts(&jogged(jog, false, at_begin), at_begin).into_iter().enumerate() {
                assert!((shaft - (3.1 + jog - cut)).abs() < 1.0e-6, "jog {jog} at_begin {at_begin}, end {at}: shaft {shaft}");
            }
        }
    }
}

#[test]
fn a_longer_jog_and_a_corner_cut_off_by_a_tiny_piece_are_corners() {
    // A jog of 0.0025 inch, and a line that turns up for good over a piece of 0.0003 inch: the last part is the piece behind the joint, shorter than every cut, so no end cuts anything.
    for (jog, turned) in [(0.002_5, false), (0.000_2, true)] {
        for at_begin in [false, true] {
            let p = jogged(jog, turned, at_begin);
            let whole = length(&p);
            for (at, (shaft, _)) in shafts(&p, at_begin).into_iter().enumerate() {
                assert!((shaft - whole).abs() < 1.0e-9, "jog {jog} at_begin {at_begin}, end {at}: shaft {shaft} against {whole}");
            }
        }
    }
}

#[test]
fn a_jog_on_the_grid_of_a_file_is_a_corner_from_six_hundredths_on_at_each_place_of_the_page() {
    // The points of a path that is read from a file are whole hundredths of a millimetre, and an inch has 2,540 of them. The line runs 1,000 up, goes aside by `jog` and then 254 on.
    let inches = |hundredths: i32| f64::from(hundredths) / 2540.0;
    for (jog, is_corner) in [(4, false), (5, false), (6, true)] {
        for place in (0..=20_000).step_by(713) {
            for (level, side, at_begin) in [(0, jog, false), (317, -jog, false), (0, -jog, true), (317, jog, true)] {
                let mut points = [(place, level), (place, level + 1000), (place + side, level + 1000), (place + side, level + 1254)]
                    .map(|(x, y)| (inches(x), inches(y)));
                if at_begin {
                    points.reverse();
                }
                let p = path(|p| {
                    p.move_to(points[0]);
                    points.iter().skip(1).for_each(|point| p.line_to(*point));
                });
                let [(solid, cut), ..] = shafts(&p, at_begin);
                let want = if is_corner { length(&p) } else { length(&p) - cut };
                assert!(
                    (solid - want).abs() < 1.0e-6,
                    "a jog of {side} hundredths at {place}, {level}, at_begin {at_begin}: shaft {solid} against {want}"
                );
            }
        }
    }
}

#[test]
fn a_line_drawn_by_hand_takes_the_size_class_two_above_up_to_the_largest() {
    assert_eq!([0, 1, 2, 3, 4, 5, 6, 9, -1].map(|s| drawn_size(s, true)), [2, 3, 4, 5, 6, 6, 6, 4, 4]);
    assert_eq!([0, 2, 6, 9].map(|s| drawn_size(s, false)), [0, 2, 6, 9]);
}

// ---- The seven marks with arcs (5, 6, 7, 8, 17, 18 and 19). ----

/// The path a mark is drawn with: the filled one of a solid mark, the stroked one of an outline or an open mark.
fn outline_of(ends: &Ends) -> &BezPath {
    if ends.fill.elements().is_empty() { &ends.strokes } else { &ends.fill }
}

fn distance_to(path: &BezPath, p: Point) -> f64 {
    path.segments().map(|s| s.nearest(p, 1.0e-9).distance_sq.sqrt()).fold(f64::MAX, f64::min)
}

/// Points of the table of each number, (back, across) in `S`: the corners and the middle of each arc, and one more on each arc from its circle.
fn arc_points(number: i64) -> Vec<(f64, f64)> {
    let root5 = 5.0_f64.sqrt();
    let angle = f64::atan2(1.0, -2.0) / 2.0 + std::f64::consts::FRAC_PI_2;
    let back = (4.0 + root5 * angle.cos(), root5 * angle.sin());
    let angle = f64::atan2(1.0, 2.0) / 2.0;
    let bulge = (root5 * angle.cos(), root5 * angle.sin());
    let angle = -std::f64::consts::FRAC_PI_2 + (f64::atan2(-1.5, 2.0) + std::f64::consts::FRAC_PI_2) / 4.0;
    let side = (2.5 * angle.cos(), 2.5 + 2.5 * angle.sin());
    let more = match number {
        5 | 17 => vec![(1.764, 0.0), back],
        6 | 18 => vec![(2.236, 0.0), bulge],
        7 => vec![(1.118, 0.264), (1.118, -0.264), side],
        8 => vec![(1.103, 0.294), (1.103, -0.294), (1.764, 0.0), back],
        19 => vec![(1.118, 0.264), (1.118, -0.264), (1.764, 0.0), side, back],
        other => panic!("number {other}"),
    };
    [(0.0, 0.0), (2.0, 1.0), (2.0, -1.0)].into_iter().chain(more).collect()
}

#[test]
fn the_seven_marks_with_arcs_are_curves_through_the_points_of_the_table() {
    let s = 0.035 + 0.02;
    for number in [5, 6, 7, 8, 17, 18, 19] {
        let ends = marked(number, true, 2, 0.02, false);
        let outline = outline_of(&ends);
        assert!(outline.elements().iter().any(|e| matches!(e, PathEl::CurveTo(..))), "{number} has no curve");
        for (back, across) in arc_points(number) {
            let p = Point::new(back * s, across * s);
            assert!(distance_to(outline, p) < 2.0e-3 * s, "{number}: ({back}, {across}) is {} S off", distance_to(outline, p) / s);
        }
    }
}

#[test]
fn numbers_5_and_8_and_17_and_19_differ() {
    let s = 0.035 + 0.02;
    let at = |number: i64, p: (f64, f64)| distance_to(outline_of(&marked(number, true, 2, 0.02, false)), Point::new(p.0 * s, p.1 * s)) / s;
    for (round, straight) in [(8, 5), (19, 17)] {
        let side = if round == 8 { (1.103, 0.294) } else { (1.118, 0.264) };
        assert!(at(round, side) < 2.0e-3 && at(straight, side) > 0.1, "{round} and {straight}: {} {}", at(round, side), at(straight, side));
    }
}
