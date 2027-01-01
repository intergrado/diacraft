use super::*;

const WHOLE: Rect = Rect::new(0.0, 0.0, 100.0, 100.0);

/// The projection of a plane turned `turn` degrees about the vertical axis through the page's origin, seen from an eye 1.5 inches off.
fn turned(turn: f64) -> Homography {
    let (eye, (s, c)) = (1.5, turn.to_radians().sin_cos());
    Homography { pin: Point::ZERO, m: [[eye * c, 0.0, 0.0], [0.0, eye, 0.0], [s, 0.0, eye]], smallest: 0.05 * eye }
}

/// A picture of 100 by 100 pixels, an inch wide about the page's origin, on a target of `side` by `side` units with that origin in its middle, `ppi` units to the inch.
fn grid(warp: &Homography, ppi: f64, side: f64) -> Grid<'_> {
    Grid {
        flat: Affine::new([0.01, 0.0, 0.0, -0.01, -0.5, 0.5]),
        warp,
        to_px: Affine::new([ppi, 0.0, 0.0, -ppi, side / 2.0, side / 2.0]),
        view: Rect::new(0.0, 0.0, side, side),
        fine: 1.0,
    }
}

/// The farthest a cell of `cells` puts a point of its part from where `grid` sees it, in the target's units, looked at in a finer mesh than the grid looks at.
fn worst(grid: &Grid<'_>, cells: &[ImageCell]) -> f64 {
    let mut worst: f64 = 0.0;
    for cell in cells {
        for i in 0..=6 {
            for j in 0..=6 {
                let p = Point::new(cell.part.x0 + cell.part.width() * f64::from(i) / 6.0, cell.part.y0 + cell.part.height() * f64::from(j) / 6.0);
                worst = worst.max((grid.to_px * (cell.place * p)).distance(grid.to_px * grid.seen(p)));
            }
        }
    }
    worst
}

#[test]
fn a_face_square_to_the_eye_is_one_cell() {
    let warp = turned(0.0);
    let cells = grid(&warp, 200.0, 800.0).cells(WHOLE).unwrap();
    assert_eq!(cells.len(), 1);
    assert_eq!(cells[0].part, WHOLE);
}

#[test]
fn no_cell_is_half_a_pixel_off_and_the_grid_is_no_finer_than_that_needs() {
    let warp = turned(45.0);
    let mut before = 1;
    for ppi in [50.0, 100.0, 200.0, 400.0] {
        let grid = grid(&warp, ppi, 8.0 * ppi);
        let cells = grid.cells(WHOLE).unwrap();
        assert!(worst(&grid, &cells) <= 0.55, "{ppi}: {}", worst(&grid, &cells));
        let side = (cells.len() as f64).sqrt() as usize;
        assert_eq!(side * side, cells.len(), "{ppi}: the whole picture shows");
        assert!(side > before && side <= MAX_SIDE, "{ppi}: {side} after {before}");
        before = side;
        // Two cells fewer along a side would not do.
        let coarser: Vec<_> = pieces(WHOLE, side - 2).map(|piece| grid.fit(piece).2).collect();
        assert!(coarser.iter().any(|off| *off > SLACK), "{ppi}: {side} cells a side where {} do", side - 2);
    }
}

#[test]
fn the_cells_cover_the_picture_and_each_is_cut_half_a_pixel_past_its_edges() {
    let warp = turned(45.0);
    let grid = grid(&warp, 200.0, 800.0);
    let cells = grid.cells(WHOLE).unwrap();
    let area: f64 = cells.iter().map(|cell| cell.part.area()).sum();
    assert!((area - WHOLE.area()).abs() < 1.0e-6, "{area}");
    for cell in &cells {
        // The sides that run down are upright for a turn about the vertical axis, so the cut's box is the cell's, half a pixel wider on each side.
        let [a, b, c, d] = corners(cell.part).map(|p| grid.to_px * grid.seen(p));
        let own = Rect::from_points(a, d).union(Rect::from_points(b, c));
        let cut = (grid.to_px * cell.cut.clone()).control_box();
        assert!((own.x0 - cut.x0 - 0.5).abs() < 0.05 && (cut.x1 - own.x1 - 0.5).abs() < 0.05, "{own:?} {cut:?}");
        assert!(own.y0 - cut.y0 > 0.4 && cut.y1 - own.y1 > 0.4, "{own:?} {cut:?}");
    }
}

#[test]
fn a_picture_larger_than_the_view_is_divided_over_the_part_that_shows() {
    // At 20,000 pixels to the inch the whole face would need far more cells than there may be, and the view shows a twentieth of an inch of it.
    let warp = turned(45.0);
    let grid = grid(&warp, 20_000.0, 1_000.0);
    assert_eq!(grid.divided(WHOLE), None);
    let cells = grid.cells(WHOLE).unwrap();
    assert!(!cells.is_empty() && cells.len() <= MAX_SIDE * MAX_SIDE);
    assert!(worst(&grid, &cells) <= 0.55);
    // The middle and the corners of the view are in cells.
    for (x, y) in [(500.0, 500.0), (1.0, 1.0), (999.0, 1.0), (1.0, 999.0), (999.0, 999.0)] {
        let at = grid.to_px.inverse() * Point::new(x, y);
        assert!(cells.iter().any(|cell| cell.cut.control_box().contains(at)), "({x}, {y})");
    }
}

#[test]
fn a_face_the_finest_grid_cannot_follow_has_none() {
    let warp = turned(45.0);
    assert_eq!(grid(&warp, 20_000.0, 60_000.0).cells(WHOLE), None);
}

#[test]
fn a_target_of_finer_pixels_takes_a_finer_grid_while_there_is_one() {
    let warp = turned(45.0);
    let count = |ppi: f64, fine: f64| Grid { fine, ..grid(&warp, ppi, 8.0 * ppi) }.cells(WHOLE).map(|cells| cells.len());
    let (units, pixels) = (count(72.0, 1.0).unwrap(), count(72.0, 300.0 / 72.0).unwrap());
    assert!(pixels > units, "{pixels} {units}");
    // Where the finest grid is not that fine but is fine enough for the units, it is what there is.
    assert_eq!(count(1_000.0, 300.0 / 72.0), Some(MAX_SIDE * MAX_SIDE));
}

#[test]
fn nothing_is_drawn_of_a_picture_out_of_the_view() {
    let warp = turned(45.0);
    let grid = Grid { view: Rect::new(5_000.0, 0.0, 6_000.0, 800.0), ..grid(&warp, 200.0, 800.0) };
    assert_eq!(grid.cells(WHOLE), Some(Vec::new()));
}

#[test]
fn numbers_that_are_none_end_the_search() {
    let warp = turned(45.0);
    for bad in [f64::NAN, f64::INFINITY, 1.0e300] {
        let to_px = Affine::new([bad, 0.0, 0.0, -bad, 0.0, 0.0]);
        let cells = Grid { to_px, ..grid(&warp, 200.0, 800.0) }.cells(WHOLE);
        assert!(cells.is_none_or(|cells| cells.is_empty()), "{bad}");
        let part = Rect::new(0.0, 0.0, bad, bad);
        assert!(grid(&warp, 200.0, 800.0).cells(part).is_none_or(|cells| cells.len() <= MAX_SIDE * MAX_SIDE), "{bad}");
    }
}
