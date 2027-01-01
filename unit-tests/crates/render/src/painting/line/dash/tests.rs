use kurbo::ParamCurve;

use super::*;

/// The points a path's elements end at, in order.
fn points(path: &BezPath) -> Vec<Point> {
    path.elements()
        .iter()
        .filter_map(|el| match el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some(*p),
            PathEl::ClosePath => None,
        })
        .collect()
}

fn polyline(through: &[(f64, f64)]) -> BezPath {
    let mut path = BezPath::new();
    for (k, (x, y)) in through.iter().enumerate() {
        if k == 0 {
            path.move_to((*x, *y));
        } else {
            path.line_to((*x, *y));
        }
    }
    path
}

fn near(a: Point, x: f64, y: f64) -> bool {
    (a.x - x).abs() < 1e-9 && (a.y - y).abs() < 1e-9
}

/// A Letter page at 120 pixels to the inch: paper inches (y up) to pixels (y down).
fn letter_120() -> Affine {
    Affine::new([120.0, 0.0, 0.0, -120.0, 0.0, 1320.0])
}

/// The points of a path in device pixels through [`letter_120`].
fn device(path: &BezPath) -> Vec<Point> {
    points(path).into_iter().map(|p| letter_120() * p).collect()
}

fn near_px(a: Point, x: f64, y: f64) -> bool {
    (a.x - x).abs() < 1e-6 && (a.y - y).abs() < 1e-6
}

#[test]
fn a_rectangle_along_the_pixel_grid_has_its_sides_on_the_middles_of_pixels_and_stays_closed() {
    // Corners on the edges of pixels (1 inch is pixel 120): each side moves to the middle of the pixel after the edge, the corner where
    // the path closes with the others, and the closing segment stays a point.
    let mut rect = polyline(&[(1.0, 1.0), (3.0, 1.0), (3.0, 2.0), (1.0, 2.0), (1.0, 1.0)]);
    rect.close_path();
    let snapped = on_pixel_middles(&rect, letter_120()).expect("it moves");
    let p = device(&snapped);
    assert_eq!(p.len(), 5, "{p:?}");
    let corners = [(120.5, 1200.5), (360.5, 1200.5), (360.5, 1080.5), (120.5, 1080.5), (120.5, 1200.5)];
    for (found, (x, y)) in p.iter().zip(corners) {
        assert!(near_px(*found, x, y), "{p:?}");
    }
    assert!(matches!(snapped.elements().last(), Some(PathEl::ClosePath)));
    // Lines already on the middles of pixels do not move.
    let middles = polyline(&[(120.5 / 120.0, 11.0 - 1200.5 / 120.0), (360.5 / 120.0, 11.0 - 1200.5 / 120.0)]);
    assert!(on_pixel_middles(&middles, letter_120()).is_none());
}

#[test]
fn a_line_moves_across_itself_only_and_to_the_pixel_its_middle_falls_in() {
    // A horizontal line whose middle is 0.625 pixel above an edge (the half of a 96-dot pixel moved at 120): onto the middle of that
    // pixel, its ends where they were along it.
    let y = 1.0 + 1.0 / 192.0;
    let line = polyline(&[(1.0, y), (3.0, y)]);
    let p = device(&on_pixel_middles(&line, letter_120()).expect("it moves"));
    assert!(near_px(p[0], 120.0, 1199.5) && near_px(p[1], 360.0, 1199.5), "{p:?}");
    // A vertical one moves along x only.
    let up = device(&on_pixel_middles(&polyline(&[(1.3, 1.0), (1.3, 2.0)]), letter_120()).expect("it moves"));
    assert!(near_px(up[0], 156.5, 1200.0) && near_px(up[1], 156.5, 1080.0), "{up:?}");
}

#[test]
fn open_ends_keep_their_positions_along_their_runs_when_other_segments_share_their_coordinates() {
    // The first column and the last row each occur elsewhere in the path.
    let mut path = polyline(&[(2.0, 3.0), (9.0, 3.0), (9.0, 8.0), (2.0, 8.0), (2.0, 5.0), (6.0, 5.0), (6.0, 3.0)]);
    let corners = [(9.5, 3.5), (9.5, 8.5), (2.5, 8.5), (2.5, 5.5), (6.5, 5.5)].map(Point::from);
    let open = points(&on_pixel_middles(&path, Affine::IDENTITY).unwrap());
    assert_eq!(open[1..6], corners);
    assert_eq!((open[0], open[6]), (Point::new(2.0, 3.5), Point::new(6.5, 3.0)));

    path.close_path();
    let closed = on_pixel_middles(&path, Affine::IDENTITY).unwrap();
    let vertices = points(&closed);
    assert_eq!((vertices[0], vertices[6]), (Point::new(2.5, 3.5), Point::new(6.5, 3.5)));
    assert!(matches!(closed.elements().last(), Some(PathEl::ClosePath)));
}

#[test]
fn zero_length_segments_at_open_ends_move_with_their_endpoint() {
    let path = polyline(&[(3.0, 2.0), (3.0, 2.0), (3.0, 9.0), (8.0, 9.0), (8.0, 2.0), (3.0, 2.0), (3.0, 2.0)]);
    let p = points(&on_pixel_middles(&path, Affine::IDENTITY).unwrap());
    assert_eq!(p[..2], [Point::new(3.5, 2.0); 2]);
    assert_eq!(p[5..], [Point::new(3.0, 2.5); 2]);
}

#[test]
fn a_slanted_or_curved_subpath_stays_where_it_is_and_the_others_still_move() {
    assert!(on_pixel_middles(&polyline(&[(1.0, 1.0), (3.0, 1.1)]), letter_120()).is_none(), "a slanted line");
    let mut bent = BezPath::new();
    bent.move_to((1.0, 1.0));
    bent.line_to((2.0, 1.0));
    bent.curve_to((2.5, 1.0), (3.0, 1.5), (3.0, 2.0));
    assert!(on_pixel_middles(&bent, letter_120()).is_none(), "a subpath with a curve");
    // A rectangle and a slanted line in one path: the rectangle moves, the line keeps its points exactly.
    let mut both = polyline(&[(1.0, 1.0), (3.0, 1.0), (3.0, 2.0)]);
    both.move_to((0.5, 0.5));
    both.line_to((0.9, 0.7));
    let snapped = on_pixel_middles(&both, letter_120()).expect("the rectangle's part moves");
    let p = points(&snapped);
    assert!(near_px(letter_120() * p[0], 120.0, 1200.5) && near_px(letter_120() * p[2], 360.5, 1080.0), "{p:?}");
    assert_eq!((p[3], p[4]), (Point::new(0.5, 0.5), Point::new(0.9, 0.7)));
}

/// A staircase along the pixel grid of `steps` steps of 0.013 inch (1.56 pixels at 120 to the inch): a step's row and column are its own.
fn staircase(steps: u32) -> BezPath {
    let mut stairs = BezPath::new();
    stairs.move_to((0.0, 0.0));
    for k in 0..steps {
        let at = f64::from(k) * 0.013;
        stairs.line_to((at + 0.013, at));
        stairs.line_to((at + 0.013, at + 0.013));
    }
    stairs
}

#[test]
fn a_staircase_of_many_steps_is_moved_in_counted_work() {
    // 200,001 points on 100,000 rows and 100,000 columns, as a hostile file's polyline can hold: each point's row and column is a search
    // of the sorted lines, at most 18 looks each, where a search of every line made 40 thousand million.
    let stairs = staircase(100_000);
    let mut probes = 0;
    let moved = on_pixel_middles_counted(&stairs, letter_120(), &mut probes).expect("it moves");
    let p = device(&moved);
    assert_eq!(p.len(), 200_001);
    // Every step's lines are on the middles of pixels (but the first point's column and the last one's row, which no step runs along),
    // and the steps stay steps.
    let middle = |v: f64| (v - v.floor() - 0.5).abs() < 1e-6;
    assert!(p[1..p.len() - 1].iter().all(|q| middle(q.x) && middle(q.y)), "{:?}", &p[..4]);
    assert!(p.windows(2).all(|w| (w[0].x == w[1].x) != (w[0].y == w[1].y)), "each segment along a row or a column");
    assert!(probes <= 200_001 * 2 * 18, "{probes} looks");
}

#[test]
#[ignore = "a timing: the counted twin is a_staircase_of_many_steps_is_moved_in_counted_work"]
fn a_staircase_of_many_steps_is_moved_in_a_moment() {
    // 100,001 points on 50,000 rows and 50,000 columns: a search of every line for every point took seconds.
    let stairs = staircase(50_000);
    let started = std::time::Instant::now();
    let moved = on_pixel_middles(&stairs, letter_120());
    assert!(moved.is_some_and(|p| points(&p).len() == 100_001));
    assert!(started.elapsed() < std::time::Duration::from_millis(500), "{:?}", started.elapsed());
}

#[test]
fn a_path_of_curves_is_charged_no_snap_work_and_straight_sub_paths_are_charged_as_before() {
    // A sketch's stroke is curves, which snap_subpath leaves where they are, so it is charged no snap work.
    let mut curved = BezPath::new();
    curved.move_to((1.0, 1.0));
    curved.curve_to((2.0, 1.0), (3.0, 1.0), (3.0, 2.0));
    curved.curve_to((3.0, 3.0), (2.0, 3.0), (1.0, 2.0));
    assert_eq!(snap_elements(&curved), 0);
    assert_eq!(snap_work(snap_elements(&curved)), 0, "a path of curves costs nothing");

    let straight = staircase(4);
    let elements = straight.elements().len();
    assert!(snap_work(elements) > 0, "the straight path costs something");
    assert_eq!(snap_elements(&straight), elements);
    assert_eq!(snap_work(snap_elements(&straight)), snap_work(elements), "a path of straight lines is charged as before");

    let mut both = straight;
    both.move_to((10.0, 10.0));
    both.curve_to((11.0, 10.0), (12.0, 10.0), (12.0, 11.0));
    assert_eq!(snap_work(snap_elements(&both)), snap_work(elements), "only its straight sub-path is charged");
}

#[test]
fn a_transform_with_no_inverse_or_a_point_that_is_no_number_moves_nothing() {
    let line = polyline(&[(1.0, 1.0), (3.0, 1.0)]);
    assert!(on_pixel_middles(&line, Affine::scale(0.0)).is_none());
    assert!(on_pixel_middles(&line, Affine::new([f64::NAN, 0.0, 0.0, 1.0, 0.0, 0.0])).is_none());
    assert!(on_pixel_middles(&polyline(&[(1.0, f64::NAN), (3.0, 1.0)]), letter_120()).is_none());
    assert!(on_pixel_middles(&BezPath::new(), letter_120()).is_none());
}

#[test]
fn the_bands_of_each_type_share_the_weight_and_a_single_line_has_none() {
    // Type 1 is two bands of a third with a third between; 2 is 0.6, 0.2, 0.2; 3 is its mirror; 4 is a sixth, a sixth, a third, a sixth and a sixth.
    for (kind, widths) in [(1, vec![1.0 / 3.0; 2]), (2, vec![0.6, 0.2]), (3, vec![0.2, 0.6]), (4, vec![1.0 / 6.0, 1.0 / 3.0, 1.0 / 6.0])] {
        let found = bands(kind, 3.0);
        assert_eq!(found.iter().map(|b| b.width).collect::<Vec<_>>().len(), widths.len(), "type {kind}");
        for (band, share) in found.iter().zip(&widths) {
            assert!((band.width - share * 3.0).abs() < 1e-12, "type {kind}: {band:?}");
            // Every band lies inside the weight, between its edges.
            assert!(band.offset - band.width / 2.0 >= -1.5 - 1e-12 && band.offset + band.width / 2.0 <= 1.5 + 1e-12, "type {kind}: {band:?}");
        }
        // The first is on the left (a positive offset) and the last on the right, and bands do not overlap.
        assert!(found.first().is_some_and(|b| b.offset > 0.0) && found.last().is_some_and(|b| b.offset < 0.0), "type {kind}");
        assert!(found.windows(2).all(|w| w[0].offset - w[0].width / 2.0 >= w[1].offset + w[1].width / 2.0 - 1e-12), "type {kind}");
    }
    for kind in [0, 5, 6, 255] {
        assert!(bands(kind, 3.0).is_empty(), "type {kind} is one line");
    }
    for total in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(bands(1, total).is_empty(), "a weight of {total} has no bands");
    }
}

#[test]
fn a_line_offset_to_the_left_runs_parallel_at_the_distance_and_to_the_right_for_a_negative_one() {
    let path = polyline(&[(0.0, 0.0), (4.0, 0.0)]);
    assert_eq!(points(&offset_path(&path, 0.5, 0.01)).len(), 2);
    let left = points(&offset_path(&path, 0.5, 0.01));
    assert!(near(left[0], 0.0, 0.5) && near(left[1], 4.0, 0.5), "{left:?}");
    let right = points(&offset_path(&path, -0.5, 0.01));
    assert!(near(right[0], 0.0, -0.5) && near(right[1], 4.0, -0.5), "{right:?}");
    // Up the page the left is toward -x.
    let up = points(&offset_path(&polyline(&[(0.0, 0.0), (0.0, 4.0)]), 0.5, 0.01));
    assert!(near(up[0], -0.5, 0.0) && near(up[1], -0.5, 4.0), "{up:?}");
}

#[test]
fn a_corner_is_mitred_to_where_the_offsets_cross_on_both_sides() {
    // East then north, a left turn: the left offset is the inside of the corner, the right the outside.
    let path = polyline(&[(0.0, 0.0), (3.0, 0.0), (3.0, 3.0)]);
    let inside = points(&offset_path(&path, 0.25, 0.01));
    assert_eq!(inside.len(), 3, "{inside:?}");
    assert!(near(inside[0], 0.0, 0.25) && near(inside[1], 2.75, 0.25) && near(inside[2], 2.75, 3.0), "{inside:?}");
    let outside = points(&offset_path(&path, -0.25, 0.01));
    assert!(near(outside[0], 0.0, -0.25) && near(outside[1], 3.25, -0.25) && near(outside[2], 3.25, 3.0), "{outside:?}");
}

#[test]
fn a_corner_sharper_than_the_miter_limit_is_bevelled_and_not_spiked() {
    // A turn of about 161 degrees: the outer miter would reach several offsets from the corner. It is bevelled: the two ends stay apart and a line joins them.
    let path = polyline(&[(0.0, 0.0), (4.0, 0.0), (0.0, 0.5)]);
    let found = points(&offset_path(&path, -0.1, 0.01));
    assert!(found.len() >= 4, "bevelled, with a point on each side of the corner: {found:?}");
    assert!(found.iter().all(|p| p.x < 4.0 + 0.1 * MITRE_LIMIT + 1e-9), "no spike past the limit: {found:?}");
}

#[test]
fn a_closed_outline_is_offset_whole_and_stays_closed() {
    let mut square = polyline(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]);
    square.close_path();
    let inward = offset_path(&square, 0.25, 0.01);
    assert!(matches!(inward.elements().last(), Some(PathEl::ClosePath)), "{:?}", inward.elements());
    let p = points(&inward);
    assert_eq!(p.len(), 5, "a move and four sides, the last back at the start: {p:?}");
    assert!(
        near(p[0], 0.25, 0.25) && near(p[1], 1.75, 0.25) && near(p[2], 1.75, 1.75) && near(p[3], 0.25, 1.75) && near(p[4], 0.25, 0.25),
        "the corner at the start is mitred too: {p:?}"
    );
    // The same outline drawn back to its first point with no close is closed all the same.
    let open = polyline(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (0.0, 0.0)]);
    let q = points(&offset_path(&open, 0.25, 0.01));
    assert!(near(q[0], 0.25, 0.25) && matches!(offset_path(&open, 0.25, 0.01).elements().last(), Some(PathEl::ClosePath)), "{q:?}");
}

#[test]
fn a_curve_is_offset_by_the_distance_and_a_curve_on_a_line_is_a_line() {
    let mut arc = BezPath::new();
    arc.move_to((0.0, 0.0));
    arc.curve_to((1.0, 1.0), (3.0, 1.0), (4.0, 0.0));
    let found = offset_path(&arc, 0.2, 0.001);
    let p = points(&found);
    assert!(found.elements().iter().any(|el| matches!(el, PathEl::CurveTo(..))), "the offset of a bend is a curve: {:?}", found.elements());
    // The curve is symmetric about x = 2 and 0.75 high there, so the offset passes 0.2 above that, at (2, 0.95): the pieces of it, however many, come within a hundredth of it.
    let nearest = found
        .segments()
        .map(|seg| (0..=100).map(|k| seg.eval(f64::from(k) / 100.0).distance(Point::new(2.0, 0.95))).fold(f64::INFINITY, f64::min))
        .fold(f64::INFINITY, f64::min);
    assert!(nearest < 0.01, "the offset passes through (2, 0.95): {nearest}");
    // Its ends are 0.2 to the left of the curve's ends (the tangents there are not along x, so only the distance is checked).
    assert!(((p[0] - Point::new(0.0, 0.0)).hypot() - 0.2).abs() < 1e-9, "{:?}", p[0]);
    assert!(((p[p.len() - 1] - Point::new(4.0, 0.0)).hypot() - 0.2).abs() < 1e-3, "{:?}", p[p.len() - 1]);
    // Control points on the chord are a line.
    let mut flat = BezPath::new();
    flat.move_to((0.0, 0.0));
    flat.curve_to((1.0, 0.0), (2.0, 0.0), (3.0, 0.0));
    let line = points(&offset_path(&flat, 0.5, 0.001));
    assert_eq!(line.len(), 2, "{line:?}");
    assert!(near(line[0], 0.0, 0.5) && near(line[1], 3.0, 0.5), "{line:?}");
    // A quadratic goes the same way.
    let mut quad = BezPath::new();
    quad.move_to((0.0, 0.0));
    quad.quad_to((2.0, 2.0), (4.0, 0.0));
    assert!(offset_path(&quad, 0.2, 0.001).elements().iter().any(|el| matches!(el, PathEl::CurveTo(..))));
}

#[test]
fn what_has_no_direction_or_no_number_has_no_offset_and_costs_nothing_beyond_its_size() {
    // Points that are no numbers, a distance or a tolerance that is none, and a tolerance of 0 or less: nothing, with no panic.
    let good = polyline(&[(0.0, 0.0), (1.0, 0.0)]);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(offset_path(&polyline(&[(0.0, 0.0), (bad, 1.0)]), 0.1, 0.01).is_empty());
        assert!(offset_path(&polyline(&[(bad, 0.0), (1.0, 1.0)]), 0.1, 0.01).is_empty());
        assert!(offset_path(&good, bad, 0.01).is_empty());
        assert!(offset_path(&good, 0.1, bad).is_empty());
    }
    assert!(offset_path(&good, 0.1, 0.0).is_empty() && offset_path(&good, 0.1, -1.0).is_empty());
    // Repeated points, a lone move, an empty path and a path of nothing but closes: no direction anywhere.
    assert!(offset_path(&polyline(&[(2.0, 2.0), (2.0, 2.0), (2.0, 2.0)]), 0.1, 0.01).is_empty());
    assert!(offset_path(&BezPath::new(), 0.1, 0.01).is_empty());
    let mut lone = BezPath::new();
    lone.move_to((1.0, 1.0));
    lone.close_path();
    lone.close_path();
    assert!(offset_path(&lone, 0.1, 0.01).is_empty());
    // A cubic that is a point.
    let mut dot = BezPath::new();
    dot.move_to((1.0, 1.0));
    dot.curve_to((1.0, 1.0), (1.0, 1.0), (1.0, 1.0));
    assert!(offset_path(&dot, 0.1, 0.01).is_empty());
    // A repeated point inside a line changes nothing about it.
    let twice = points(&offset_path(&polyline(&[(0.0, 0.0), (0.0, 0.0), (2.0, 0.0), (2.0, 0.0)]), 0.5, 0.01));
    assert_eq!(twice.len(), 2, "{twice:?}");
}

#[test]
fn a_huge_coordinate_and_a_long_path_give_a_finite_answer_in_counted_work() {
    // Coordinates near the largest a path may hold are offset without overflow into a number that is none.
    let huge = polyline(&[(-1.0e12, 0.0), (1.0e12, 0.0), (1.0e12, 1.0e12)]);
    let found = offset_path(&huge, 0.5, 0.01);
    assert!(points(&found).iter().all(|p| p.x.is_finite() && p.y.is_finite()));
    // A hundred thousand segments make a hundred thousand pieces and no more; the work counted for them is as many units as the path has elements, for each band.
    let long: Vec<(f64, f64)> = (0..100_000).map(|k| (f64::from(k) * 0.001, if k % 2 == 0 { 0.0 } else { 0.5 })).collect();
    let path = polyline(&long);
    assert_eq!(offset_work(&path, 2), 2 * 100_000, "a unit for each element of a path of lines, and each band");
    let found = offset_path(&path, 0.01, 0.01);
    // A turn of nearly half a circle is bevelled, so there may be a point more at a corner; there are never fewer than the path's own.
    assert!(points(&found).len() >= 99_999, "{} points", points(&found).len());
    assert!(points(&found).len() <= 2 * 100_000, "and at most a bevel at each");
    // A curve is charged more than a line is, and the work of no bands is nothing.
    let mut bend = BezPath::new();
    bend.move_to((0.0, 0.0));
    bend.curve_to((1.0, 1.0), (3.0, 1.0), (4.0, 0.0));
    assert!(offset_work(&bend, 1) > offset_work(&polyline(&[(0.0, 0.0), (4.0, 0.0)]), 1));
    assert_eq!(offset_work(&bend, 0), 0);
}

/// A writer of SVG or PDF keeps the pattern of a line and a viewer draws it, so no mark or gap may be of no length: a viewer paints a dot
/// for one under a round cap, and the window paints none (`for_stroker` takes it out of what it strokes).
#[test]
fn no_pattern_or_dash_style_makes_a_mark_or_a_gap_of_no_length() {
    let mut patterns = 0;
    for (cap, weight, hairline) in [(0_u8, 0.05, 0.0), (1, 0.05, 0.0), (2, 0.05, 0.0), (0, 0.05, 0.2), (2, 0.01, 0.2), (0, 0.0, 0.0), (1, 0.0, 0.0)] {
        let widths = Widths::of(weight, hairline);
        let plans = (0..=30)
            .filter(|n| pattern_list(*n).is_some())
            .map(|n| plan(widths, n, cap, 20.0, 96.0))
            .chain(crate::painting::line::dash_styles::DASH_STYLES.iter().map(|style| plan_style(widths, style, cap, 20.0, 96.0)));
        for plan in plans {
            assert!(plan.stroke.dash_pattern.iter().all(|d| *d > 0.0), "cap {cap}, weight {weight}: {:?}", plan.stroke.dash_pattern);
            patterns += usize::from(!plan.stroke.dash_pattern.is_empty());
        }
    }
    assert!(patterns > 200, "the dashes were laid out: {patterns}");
}
