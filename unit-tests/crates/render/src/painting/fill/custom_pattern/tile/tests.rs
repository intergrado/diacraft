use diacraft_color::Rgba;
use kurbo::{BezPath, Point};

use super::super::tests::tile;
use super::*;

#[test]
fn a_scaled_tile_is_measured_in_the_drawings_units_and_an_unscaled_one_on_paper() {
    let t = tile(0.5, 0.5);
    let fill = Rect::new(0.0, 0.0, 4.0, 4.0);
    // On a page of half a paper inch to a unit: an unscaled tile is a whole unit of the shape's frame, a scaled one half a unit.
    let step = |scaled| {
        let copies = t.fill_copies((Tiling::Repeat, scaled), 0.5, fill, None).unwrap();
        let mut xs: Vec<f64> = copies.iter().map(|a| (*a * Point::ZERO).x).collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        xs[1] - xs[0]
    };
    assert!((step(false) - 1.0).abs() < 1e-9);
    assert!((step(true) - 0.5).abs() < 1e-9);
}

/// A tile of the width and the height `size` whose ink runs from `near` to `far` of its corner.
fn inked(size: f64, near: f64, far: f64) -> Tile {
    Tile { reach: Rect::new(near, near, far, far), ..tile(size, size) }
}

/// Every copy whose drawing reaches into the fill is made and no other, on both axes alike, none for a fill that lies between two drawings: for tiles, drawings and fills of every size in
/// quarters.
#[test]
fn the_copies_are_all_whose_drawing_reaches_the_fill_and_no_other() {
    let quarters = |n: i32| f64::from(n) / 4.0;
    for size in (1..=9).map(quarters) {
        for (near, far) in (-6..=6).flat_map(|near| (0..=9).map(move |long| (near, near + long))).map(|(a, b)| (quarters(a), quarters(b))) {
            for (lo, hi) in [(-9, -2), (-1, 0), (0, 1), (0, 8), (3, 13)].map(|(a, b)| (quarters(a), quarters(b))) {
                let copies = inked(size, near, far).fill_copies((Tiling::Repeat, false), 1.0, Rect::new(lo, lo, hi, hi), None).unwrap();
                let places: Vec<(i64, i64)> =
                    copies.iter().map(|a| *a * Point::ZERO).map(|p| ((p.x / size).round() as i64, (p.y / size).round() as i64)).collect();
                let reach: Vec<i64> = (-80..80).filter(|at| *at as f64 * size + far > lo && *at as f64 * size + near < hi).collect();
                let expected: Vec<(i64, i64)> = reach.iter().flat_map(|up| reach.iter().map(move |across| (*across, *up))).collect();
                assert_eq!(places, expected, "a tile of {size} with ink from {near} to {far} over {lo} to {hi}");
            }
        }
    }
}

#[test]
fn a_fill_of_a_hundred_tiles_by_a_hundred_is_drawn_and_one_column_more_is_too_many() {
    let copies =
        |wide: f64| tile(1.0, 1.0).fill_copies((Tiling::Repeat, false), 1.0, Rect::new(0.0, 0.0, wide, 100.0), None).map(|copies| copies.len());
    assert_eq!((copies(100.0), copies(101.0)), (Ok(10_000), Err(Why::TooMany)));
}

/// A tile of one unit whose only drawing is an upright line at its left side, of `weight` inches and the cap `cap`.
fn lined(weight: f64, cap: u8) -> Tile {
    let mut stroke = BezPath::new();
    stroke.move_to((0.0, 0.0));
    stroke.line_to((0.0, 1.0));
    let line = Part { fill: BezPath::new(), fill_colour: None, stroke, stroke_colour: Some(Rgba::rgb(0, 0, 255)), weight, cap };
    Tile { parts: vec![line], reach: Rect::new(0.0, 0.0, 0.0, 1.0), ..tile(1.0, 1.0) }
}

/// The columns of the copies of [`lined`] over a region of the page up to `hi` units: at one inch to a unit of the master, on a page of half an inch to a unit.
fn columns_of_a_line(weight: f64, cap: u8, hi: f64) -> Vec<i64> {
    let tile = lined(weight, cap);
    // A tile is two units of the page wide.
    let copies = tile.fill_copies((Tiling::Repeat, false), 0.5, Rect::new(0.0, 0.5, 8.0, 1.5), Some(Rect::new(-1.0, 0.0, hi, 2.0))).unwrap();
    let mut columns: Vec<i64> = copies.iter().map(|a| ((*a * Point::ZERO).x / 2.0).round() as i64).collect();
    columns.dedup();
    columns
}

/// Half the thickness of a line of 0.1 inch is a tenth of a unit there: the line at 2 units begins at 1.9.
#[test]
fn a_copy_whose_line_reaches_into_the_region_by_its_thickness_is_made() {
    assert_eq!(columns_of_a_line(0.1, 0, 1.95), [0, 1], "the line at 2 is cut by the edge of what is shown");
    assert_eq!(columns_of_a_line(0.1, 0, 1.85), [0], "and here it is not in it");
    assert_eq!(columns_of_a_line(0.1, 0, 8.0), [0, 1, 2, 3], "the line at 8 begins where the fill ends");
    assert_eq!(columns_of_a_line(0.1, 1, 1.75), [0, 1], "a mitre goes as far as one and a half thicknesses");
    assert_eq!(columns_of_a_line(0.1, 1, 1.65), [0]);
    assert_eq!(
        (columns_of_a_line(0.0, 0, 6.0), columns_of_a_line(0.0, 0, 5.9)),
        (vec![0, 1, 2, 3], vec![0, 1, 2]),
        "a hairline on the edge of what is shown"
    );
}

#[test]
fn a_fill_takes_ten_thousand_copies_and_a_quarter_of_a_million_rows_at_the_most() {
    let copies = |columns: f64, rows: f64, rows_each: usize| {
        counted(&(-1.0..columns - 1.0), &(2.0..rows + 2.0), rows_each).map(|((i, nx), (j, ny))| {
            assert_eq!((i, j), (-1, 2));
            nx * ny
        })
    };
    assert_eq!((copies(100.0, 100.0, 1), copies(1.0, 10_000.0, 25)), (Ok(10_000), Ok(10_000)));
    assert_eq!((copies(100.0, 101.0, 1), copies(1.0, 10_001.0, 1)), (Err(Why::TooMany), Err(Why::TooMany)));
    assert_eq!((copies(100.0, 100.0, 26), copies(1.0, 1.0, 250_000), copies(1.0, 1.0, 250_001)), (Err(Why::TooMany), Ok(1), Err(Why::TooMany)));
}

#[test]
fn columns_of_no_number_or_far_from_the_origin_are_refused() {
    let one = 0.0..1.0;
    for bad in [
        f64::NAN..1.0,
        0.0..f64::NAN,
        0.0..f64::INFINITY,
        f64::NEG_INFINITY..0.0,
        f64::INFINITY..f64::INFINITY,
        1.0e9..1.0e9 + 1.0,
        -1.0e9..1.0 - 1.0e9,
    ] {
        assert_eq!((counted(&bad, &one, 1), counted(&one, &bad, 1)), (Err(Why::Unusable), Err(Why::Unusable)), "{bad:?}");
    }
}

/// The neighbour at the right draws half its line into the picture, and those above and below the ends of theirs. One copy alone has none. A tile whose neighbours
/// would draw more rows than a picture may stands alone.
#[test]
fn a_picture_of_a_tile_shows_the_neighbours_that_reach_into_it() {
    let places = |tile: &Tile, tiling: Tiling| {
        let copies = tile.picture_copies(tiling, kurbo::Size::new(1.0, 1.0));
        copies.iter().map(|a| *a * Point::ZERO).map(|p| (p.x, p.y)).collect::<Vec<_>>()
    };
    assert_eq!(places(&lined(0.1, 0), Tiling::Repeat), [(0.0, -1.0), (1.0, -1.0), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
    assert_eq!((places(&lined(0.1, 0), Tiling::Centre), places(&lined(0.1, 0), Tiling::Stretch)), (vec![(0.0, 0.0)], vec![(0.0, 0.0)]));
    assert_eq!(places(&tile(1.0, 1.0), Tiling::Repeat), [(0.0, 0.0)], "a tile that fills its box has no neighbour in it");
    // A level line, whose box has the inch above it: centred, its picture has the line in its middle.
    let level = Tile { middle: Point::new(0.5, 0.0), ..tile(1.0, 1.0) };
    assert_eq!((places(&level, Tiling::Centre), places(&level, Tiling::Stretch)), (vec![(0.0, 0.5)], vec![(0.0, 0.0)]));
    assert_eq!(places(&lined(1_000.0, 0), Tiling::Repeat), [(0.0, 0.0)], "a line so thick that it reaches over a million tiles");
    let of_rows = |rows: usize| places(&Tile { rows, ..lined(0.1, 0) }, Tiling::Repeat).len();
    assert_eq!((of_rows(MAX_PICTURE_PIECES / 6), of_rows(MAX_PICTURE_PIECES / 6 + 1)), (6, 1));
}

/// A fill so narrow that it begins and ends at the same column of an upright line, as a file may say it, over rows as low as a file may say them: no copy, and no row to go over for none.
#[test]
fn a_fill_that_no_column_reaches_goes_over_no_more_rows_than_there_are_copies() {
    let cols = reaching((0.0, 1.0e-17), (-5.0, -5.0), 1.0);
    let rws = reaching((0.0, 10.0), (0.0, 1.1e-15), 1.1e-15);
    assert!(cols.is_empty(), "{cols:?}");
    let rows = counted(&cols, &rws, 1).map_or(0, |(_, (_, ny))| ny);
    assert!(rows <= MAX_PATTERN_COPIES as i64, "{rows} rows of no copy");
}
