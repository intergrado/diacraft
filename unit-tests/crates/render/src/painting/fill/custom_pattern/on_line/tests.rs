use super::super::Part;
use super::super::tests::tile;
use super::*;

const CLOSE: f64 = 1.0e-9;
/// How true a measured length is, in millimetres.
const MEASURED: f64 = 0.2;
/// The piece of the measured vectors, in millimetres.
const PIECE: (f64, f64) = (12.7, 1.6);
/// A line of 0.75 and one of 3 points, in millimetres.
const THIN: f64 = 0.75 * 25.4 / 72.0;
const THICK: f64 = 3.0 * 25.4 / 72.0;

fn path(points: &[(f64, f64)]) -> BezPath {
    let mut path = BezPath::new();
    for (i, p) in points.iter().enumerate() {
        if i == 0 { path.move_to(*p) } else { path.line_to(*p) }
    }
    path
}

/// Two legs of 40 with a leg of `middle` across between them.
fn legs(middle: f64) -> BezPath {
    path(&[(0.0, 0.0), (40.0, 0.0), (40.0, middle), (80.0, middle)])
}

fn copies(tile: &Tile, mode: (Along, bool), thickness: f64, path: &BezPath) -> Result<Vec<Laid>, Why> {
    let mut room = 10_000;
    OnLine::of(tile, mode, 1.0, thickness)?.copies(path, 0.001, &mut room)
}

/// The places of copies that are moved and turned as a whole.
fn places(copies: &[Laid]) -> Vec<Affine> {
    copies.iter().map(|copy| if let Laid::Whole(place) = copy { *place } else { panic!("a bent copy") }).collect()
}

/// The length along `legs(middle)` of the place on it nearest to `p`.
fn along_legs(middle: f64, p: Point) -> f64 {
    let ends = [
        (Point::ZERO, Point::new(40.0, 0.0)),
        (Point::new(40.0, 0.0), Point::new(40.0, middle)),
        (Point::new(40.0, middle), Point::new(80.0, middle)),
    ];
    let mut before = 0.0;
    let mut best = (f64::INFINITY, 0.0);
    for (a, b) in ends {
        let (way, length) = ((b - a).normalize(), a.distance(b));
        let on = (p - a).dot(way).clamp(0.0, length);
        let off = p.distance(a + way * on);
        if off < best.0 {
            best = (off, before + on);
        }
        before += length;
    }
    best.1
}

#[test]
fn an_unscaled_piece_is_as_high_as_the_line_is_thick_and_a_scaled_one_keeps_its_size() {
    let piece = tile(PIECE.0, PIECE.1);
    let length = |scaled, thickness| OnLine::of(&piece, (Along::Tiled, scaled), 1.0, thickness).unwrap().length();
    assert!((length(false, THIN) - 2.10).abs() < 0.005 && (length(false, THICK) - 8.40).abs() < 0.005);
    assert!((length(true, THIN) - 12.7).abs() < CLOSE && (length(true, THICK) - 12.7).abs() < CLOSE);
    // The scale of the page is a scaled piece's alone.
    let halved = |scaled| OnLine::of(&piece, (Along::Tiled, scaled), 0.5, THICK).unwrap().length();
    assert!((halved(false) - 8.40).abs() < 0.005 && (halved(true) - 6.35).abs() < CLOSE);
}

#[test]
fn a_line_takes_the_nearest_whole_count_of_its_whole_length_spread_evenly() {
    for (middle, scaled, count, repeat) in [(40.0, true, 9, 13.33), (10.0, true, 7, 12.86), (40.0, false, 14, 8.57), (10.0, false, 11, 8.18)] {
        for along in [Along::Tiled, Along::OnTop] {
            let laid = places(&copies(&tile(PIECE.0, PIECE.1), (along, scaled), THICK, &legs(middle)).unwrap());
            assert_eq!(laid.len(), count, "{middle} mm, {scaled}");
            for (i, place) in laid.iter().enumerate() {
                let at = along_legs(middle, *place * Point::new(PIECE.0 / 2.0, PIECE.1 / 2.0));
                assert!((at - repeat * (i as f64 + 0.5)).abs() < 0.05, "{middle} mm, {scaled}: copy {i} at {at}");
            }
        }
        let bent = copies(&tile(PIECE.0, PIECE.1), (Along::Bent, scaled), THICK, &legs(middle)).unwrap();
        assert_eq!(bent.len(), count, "{middle} mm, {scaled}, bent");
    }
}

#[test]
fn the_marks_on_top_of_a_line_with_a_short_leg_stand_where_they_were_measured() {
    // The tick of the piece is 4.2 from its beginning.
    let laid = places(&copies(&tile(PIECE.0, PIECE.1), (Along::OnTop, true), THIN, &legs(10.0)).unwrap());
    for (place, measured) in laid.iter().zip([4.3, 17.2, 30.1, 42.9, 55.8]) {
        let at = along_legs(10.0, *place * Point::new(4.2, PIECE.1 / 2.0));
        assert!((at - measured).abs() < MEASURED, "{at}, not {measured}");
    }
}

#[test]
fn a_copy_as_long_as_its_share_or_shorter_keeps_its_size_and_a_longer_one_is_fitted() {
    let length = |piece: f64, along: Along| {
        let laid = places(&copies(&tile(piece, 0.2), (along, true), 0.02, &path(&[(0.0, 0.0), (3.0, 0.0)])).unwrap());
        (laid.len(), (laid[0] * Point::new(piece, 0.1)).distance(laid[0] * Point::new(0.0, 0.1)))
    };
    // Seven shares of 0.4286 for a piece of 0.42, and seven for one of 0.44.
    for along in [Along::Tiled, Along::OnTop] {
        let ((short, own), (long, fitted)) = (length(0.42, along), length(0.44, along));
        assert_eq!((short, long), (7, 7));
        assert!((own - 0.42).abs() < CLOSE && (fitted - 3.0 / 7.0).abs() < CLOSE, "{own} and {fitted}");
    }
    // A bent copy is as long as its share, so that a line drawn along the piece has no gap.
    let (count, own) = length(0.42, Along::Bent);
    assert!(count == 7 && (own - 3.0 / 7.0).abs() < CLOSE, "{own}");
    // One stretched copy is as long as the line.
    assert_eq!(length(0.42, Along::Stretched).0, 1);
    assert!((length(0.42, Along::Stretched).1 - 3.0).abs() < CLOSE);
}

/// A closed square of 1 inch, 4 around, walked from the origin.
fn square() -> BezPath {
    let mut path = path(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    path.close_path();
    path
}

/// A tile of `width` by 0.2 with a stroke along the middle of its box.
fn stroked(width: f64) -> Tile {
    let stroke = path(&[(0.0, 0.1), (width, 0.1)]);
    let part = Part { fill: BezPath::new(), fill_colour: None, stroke, stroke_colour: Some(diacraft_color::Rgba::BLACK), weight: 0.0, cap: 1 };
    Tile { parts: vec![part], ..tile(width, 0.2) }
}

#[test]
fn a_copy_that_covers_a_whole_closed_line_is_bent_round_it() {
    // The copies of the bent mode leave a gap of half their height, 0.1, on each side of the four corners.
    for (along, length) in [(Along::Bent, 3.2), (Along::Tiled, 4.0), (Along::Stretched, 4.0), (Along::OnTop, 4.0)] {
        let laid = copies(&stroked(6.0), (along, true), 0.02, &square()).unwrap();
        let [Laid::Bent(parts)] = laid.as_slice() else { panic!("{along:?}: {laid:?}") };
        let bounds = parts.iter().map(|part| kurbo::Shape::bounding_box(&part.stroke)).reduce(|all, one| all.union(one)).unwrap();
        assert!((bounds.width() - 1.0).abs() < CLOSE && (bounds.height() - 1.0).abs() < CLOSE, "{along:?}: {bounds:?}");
        let drawn: f64 = parts.iter().map(|part| kurbo::Shape::perimeter(&part.stroke, 1.0e-6)).sum();
        assert!((drawn - length).abs() < 1.0e-6, "{along:?}: {drawn}");
    }
}

#[test]
fn a_bent_copy_on_a_straight_stretch_is_moved_as_a_whole_and_takes_no_points() {
    let mut room = 100;
    let laid =
        OnLine::of(&stroked(0.5), (Along::Bent, true), 1.0, 0.02).unwrap().copies(&path(&[(0.0, 0.0), (1.25, 0.0), (1.25, 1.25)]), 0.001, &mut room);
    let laid = laid.unwrap();
    let bent: Vec<bool> = laid.iter().map(|copy| matches!(copy, Laid::Bent(_))).collect();
    assert_eq!(bent, [false, false, true, false, false]);
    assert!((85..100).contains(&room), "{room}");
    // Past the points it may have, the line is refused.
    let mut none = 3;
    let refused = OnLine::of(&stroked(0.5), (Along::Bent, true), 1.0, 0.02).unwrap().copies(&square(), 0.001, &mut none);
    assert_eq!(refused.err(), Some(Why::TooMany));
}

#[test]
fn copies_and_rows_past_the_caps_are_refused_before_any_is_made() {
    let level = path(&[(0.0, 0.0), (3.0, 0.0)]);
    for along in [Along::Bent, Along::Tiled, Along::OnTop] {
        assert_eq!(copies(&tile(0.0001, 0.2), (along, true), 0.02, &level).err(), Some(Why::TooMany));
        // 3,000 copies of 100 rows.
        let rows = Tile { rows: 100, ..tile(0.001, 0.2) };
        assert_eq!(copies(&rows, (along, true), 0.02, &level).err(), Some(Why::TooMany));
    }
}

#[test]
fn a_line_with_no_length_takes_no_copy_and_says_why() {
    let nowhere = path(&[(1.0, 1.0), (1.0, 1.0)]);
    assert_eq!(copies(&tile(0.4, 0.2), (Along::Tiled, true), 0.02, &nowhere).err(), Some(Why::NoLength));
    // One of less than half a copy has nothing on top of it, and one copy that is not.
    let short = path(&[(0.0, 0.0), (0.15, 0.0)]);
    assert_eq!(copies(&tile(0.4, 0.2), (Along::OnTop, true), 0.02, &short).map(|laid| laid.len()).ok(), Some(0));
    assert_eq!(copies(&tile(0.4, 0.2), (Along::Tiled, true), 0.02, &short).map(|laid| laid.len()).ok(), Some(1));
}

#[test]
fn a_piece_of_no_height_keeps_its_own_size_and_one_of_no_length_is_refused() {
    let flat = Tile { frame: Rect::new(0.0, 0.1, 0.4, 0.1), own_scale: 0.5, ..tile(0.4, 0.2) };
    assert!((OnLine::of(&flat, (Along::Tiled, false), 1.0, 0.02).unwrap().length() - 0.2).abs() < CLOSE);
    let none = Tile { frame: Rect::new(0.0, 0.0, 0.0, 0.2), ..tile(0.4, 0.2) };
    assert_eq!(OnLine::of(&none, (Along::Tiled, false), 1.0, 0.02).err(), Some(Why::Unusable));
}

#[test]
fn a_piece_sized_past_what_a_target_draws_is_refused_before_its_curves_are_flattened() {
    let mut curve = BezPath::new();
    curve.move_to((0.0, 0.0));
    curve.curve_to((0.1, 90.0), (0.3, -90.0), (0.4, 0.1));
    let level = path(&[(0.0, 0.0), (3.0, 0.0)]);
    let part = Part { fill: BezPath::new(), fill_colour: None, stroke: curve, stroke_colour: Some(diacraft_color::Rgba::BLACK), weight: 0.0, cap: 1 };
    // A box a thousandth of a millionth high under a line of 0.02 makes the piece twenty million times as large.
    let low = Tile { parts: vec![part.clone()], frame: Rect::new(0.0, 0.0, 0.4, 1.0e-9), reach: Rect::new(0.0, -90.0, 0.4, 90.0), ..tile(0.4, 0.2) };
    assert_eq!(OnLine::of(&low, (Along::Bent, false), 1.0, 0.02).err(), Some(Why::Unusable));
    // One copy of a piece next to nothing long, stretched over the line, is as large along it.
    let short = Tile { parts: vec![part], frame: Rect::new(0.0, 0.0, 1.0e-9, 0.2), reach: Rect::new(0.0, -90.0, 0.4, 90.0), ..tile(0.4, 0.2) };
    assert_eq!(copies(&short, (Along::Stretched, true), 0.02, &level).err(), Some(Why::Unusable));
}

#[test]
fn a_curve_of_a_bent_piece_stops_at_the_points_it_may_have() {
    let mut tile = stroked(0.5);
    tile.parts[0].stroke.curve_to((0.5, 50.0), (0.0, 50.0), (0.0, 0.1));
    tile.reach = Rect::new(0.0, 0.0, 0.5, 50.0);
    let mut room = 20;
    let refused = OnLine::of(&tile, (Along::Bent, true), 1.0, 0.02).unwrap().copies(&square(), 1.0e-6, &mut room);
    assert_eq!((refused.err(), room), (Some(Why::TooMany), 17), "a leg, a move and a line are paid for, and not the curve");
}

/// The ends of every stroke of `laid` on paper.
fn ends(tile: &Tile, laid: &[Laid]) -> Vec<Point> {
    let mut out = Vec::new();
    for copy in laid {
        let (parts, place) = copy.parts(tile);
        for el in parts.iter().flat_map(|part| part.stroke.elements().to_vec()) {
            out.extend(el.end_point().map(|p| place * p));
        }
    }
    out
}

#[test]
fn a_bent_piece_leaves_the_measured_gap_at_a_square_corner() {
    // Measured from the corner to the nearest ink on both legs, to one pixel of 0.042 mm: the piece's height, whether it is scaled, the line's thickness, the middle of what was measured. The
    // gap is half the height of the piece as it is drawn, whatever the length of the legs.
    let rows = [
        (1.6, true, THIN, 0.78),
        (1.6, true, THICK, 0.78),
        (0.8, true, THIN, 0.36),
        (0.8, true, THICK, 0.36),
        (1.6, false, THICK, 0.49),
        (1.6, false, THIN, 0.11),
    ];
    for (high, scaled, thickness, measured) in rows {
        let mut piece = Tile { parts: stroked(PIECE.0).parts, ..tile(PIECE.0, high) };
        piece.parts[0].stroke = path(&[(0.0, high / 2.0), (PIECE.0, high / 2.0)]);
        let half = if scaled { high } else { thickness } / 2.0;
        for middle in [40.0, 10.0] {
            let ends = ends(&piece, &copies(&piece, (Along::Bent, scaled), thickness, &legs(middle)).unwrap());
            for (corner, level) in [(Point::new(40.0, 0.0), 0.0), (Point::new(40.0, middle), middle)] {
                let nearest = |on: &dyn Fn(&&Point) -> bool| ends.iter().filter(on).map(|p| p.distance(corner)).fold(f64::INFINITY, f64::min);
                let (along, across) = (nearest(&|p| (p.y - level).abs() < CLOSE), nearest(&|p| (p.x - 40.0).abs() < CLOSE));
                for gap in [along, across] {
                    assert!((gap - measured).abs() <= 0.042, "{high} mm, {scaled}, {thickness}, {middle}: {gap}, not {measured}");
                    assert!((gap - half).abs() < CLOSE, "{gap}, not {half}");
                }
            }
        }
    }
}

#[test]
fn a_mark_beside_a_corner_stays_straight_and_a_curve_has_no_gap() {
    // A tick of 1 across the middle of a piece 0.4 long and 0.2 high, its place 0.2 before the corner: it reaches 0.5 to each side and is not slanted.
    let mut tick = tile(0.4, 0.2);
    let stroke = path(&[(0.2, -0.4), (0.2, 0.6)]);
    tick.parts =
        vec![Part { fill: BezPath::new(), fill_colour: None, stroke, stroke_colour: Some(diacraft_color::Rgba::BLACK), weight: 0.0, cap: 1 }];
    tick.reach = Rect::new(0.0, -0.4, 0.4, 0.6);
    let found = ends(&tick, &copies(&tick, (Along::Bent, true), 0.02, &path(&[(0.0, 0.0), (0.8, 0.0), (0.8, 0.8)])).unwrap());
    let expected = [(0.2, -0.5), (0.2, 0.5), (0.6, -0.5), (0.6, 0.5), (1.3, 0.2), (0.3, 0.2), (1.3, 0.6), (0.3, 0.6)];
    assert!(found.len() == 8 && found.iter().zip(expected).all(|(p, e)| p.distance(e.into()) < CLOSE), "{found:?}");
    // Round a quarter circle the copies are as long as it.
    let mut curve = path(&[(0.0, 0.0), (1.0, 0.0)]);
    curve.curve_to((1.5523, 0.0), (2.0, 0.4477), (2.0, 1.0));
    let laid = copies(&stroked(0.5), (Along::Bent, true), 0.02, &curve).unwrap();
    let drawn: f64 = laid.iter().map(|copy| if let Laid::Bent(parts) = copy { kurbo::Shape::perimeter(&parts[0].stroke, 1.0e-6) } else { 0.5 }).sum();
    assert!((drawn - (1.0 + std::f64::consts::FRAC_PI_2)).abs() < 0.03, "{drawn}");
}

#[test]
fn a_line_whose_every_leg_is_shorter_than_its_gaps_says_that_it_has_no_length() {
    let steps: Vec<(f64, f64)> = (0..9u32).map(|i| (0.05 * f64::from(i.div_ceil(2)), 0.05 * f64::from(i / 2))).collect();
    // Its two ends have a corner on one side alone; a stroke in the middle of the only piece is on no leg.
    let mut middle = stroked(0.4);
    middle.parts[0].stroke = path(&[(0.1, 0.1), (0.3, 0.1)]);
    assert_eq!(copies(&middle, (Along::Bent, true), 0.02, &path(&steps)).err(), Some(Why::NoLength));
    // Where one leg is long enough, the line is drawn on that one.
    let longer = [steps, vec![(2.0, 0.2)]].concat();
    assert!(copies(&middle, (Along::Bent, true), 0.02, &path(&longer)).is_ok());
}
