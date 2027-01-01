use super::*;

use diacraft_testkit::build::{DocBuilder, PageBuilder};

use crate::snap::{SnapPage, SnapSettings, Strength};

/// The drawing inches to a paper inch of the scales the tests use, and a page's paper (Letter and A4) in inches.
const SCALES: [(&str, f64); 3] = [("1:1", 1.0), ("1:100", 100.0), ("1/4 in = 1 ft", 48.0)];
const LETTER: (f64, f64) = (11.0, 8.5);
const A4: (f64, f64) = (11.693_307, 8.267_717);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn a_variable_grid_at_one_to_one_has_a_major_and_a_finest_on_the_ladder() {
    // A new Letter page at 100% zoom: majors of an inch, the finest 0.1 in at 125% scaling and 0.2 in at 100%.
    let cells = GridCells::default();
    let look = cells.look(Axis::X, 1.0, 96.0, 1.25).unwrap();
    assert!(near(look.lines.pitch, 0.1) && look.per_major == 10 && !look.fixed, "{look:?}");
    let look = cells.look(Axis::X, 1.0, 96.0, 1.0).unwrap();
    assert!(near(look.lines.pitch, 0.2) && look.per_major == 5, "{look:?}");
    // The lines snapped to are the ones drawn.
    assert_eq!(cells.grid(Axis::X, 1.0, 96.0, 1.0), Some(look.lines));
    // Normal and Coarse wait for larger zooms; any other density reads as Normal.
    let at = |d: f64| GridCells { density: (d, d), ..GridCells::default() }.grid(Axis::X, 1.0, 96.0, 1.25).unwrap().pitch;
    assert!(near(at(4.0), 0.2) && near(at(2.0), 0.5) && near(at(5.0), at(4.0)), "{} {} {}", at(4.0), at(2.0), at(5.0));
}

#[test]
fn the_ladders_majors_and_finest_steps_are_whole_divisions() {
    // The major: one unit from 28.8 to 288 points (exactly 28.8 being enough); below, the smallest ladder value above one unit that reaches 28.8;
    // above, the largest under one unit that keeps within 288.
    let decimal = |u: f64| major_of(Ladder::Decimal, u);
    assert!(near(decimal(28.8), 1.0) && near(decimal(288.0), 1.0));
    assert!(near(decimal(28.7), 2.0) && near(decimal(14.4), 2.0) && near(decimal(5.0), 10.0));
    assert!(near(decimal(289.0), 0.5) && near(decimal(700.0), 0.2));
    // Fractional inches: 3 past an inch (2 is no step), halves under it; feet and inches: 2 ft past a foot, 6 in and 3 in under it.
    assert!(near(major_of(Ladder::Halves, 24.0), 3.0) && near(major_of(Ladder::Halves, 384.0), 0.5) && near(major_of(Ladder::Halves, 768.0), 0.25));
    assert!(near(major_of(Ladder::FeetInches, 24.0), 2.0) && near(major_of(Ladder::FeetInches, 384.0), 0.5));
    assert!(near(major_of(Ladder::FeetInches, 768.0), 0.25));
    // The ladders.
    assert_eq!(Ladder::Halves.values(0.1, 10.0), [0.125, 0.25, 0.5, 1.0, 3.0, 6.0]);
    assert_eq!(Ladder::FeetInches.values(0.02, 6.0), [1.0 / 48.0, 1.0 / 24.0, 1.0 / 12.0, 0.25, 0.5, 1.0, 2.0, 5.0]);
    assert_eq!(Ladder::Decimal.values(0.15, 3.0), [0.2, 0.5, 1.0, 2.0]);
    assert!(Ladder::Decimal.values(f64::NAN, 1.0).is_empty() && Ladder::Halves.values(2.0, 1.0).is_empty());
    assert!(Ladder::Halves.values(1.0e-300, 1.0e300).len() <= MAX_LADDER_VALUES);
    assert_eq!((times_in(0.2, 0.5), times_in(0.01, 0.2), times_in(0.25 / 12.0, 0.25)), (None, Some(20), Some(12)));
    // The finest's steps: a decimal 0.25 only as the half of 0.5; a spacing wider than the major leaves the major.
    let none = Thresholds { twice: 0.0, two_and_a_half: 0.0 };
    assert_eq!(finest_of(Ladder::Decimal, 0.5, 1.0e9, none, 0.249), (0.25, 2));
    assert_eq!(finest_of(Ladder::Decimal, 1.0, 1.0e9, none, 0.249), (0.5, 2));
    assert_eq!(finest_of(Ladder::Decimal, 0.2, 1.0e9, none, 0.25), (0.2, 1));
    // A major too close for Coarse: its smallest whole multiple that is not (2 in at 14.4 points: 4 in).
    assert_eq!(finest_of(Ladder::Decimal, 2.0, 14.4, COARSE_AT_125, 0.0), (4.0, 1));
    // The grays by h and q.
    let look = |n: u32, ladder: Ladder| GridLook { lines: Marks { pitch: 1.0, origin: 0.0 }, per_major: n, fixed: false, ladder };
    let row = |l: GridLook| (0..i64::from(l.per_major)).map(|i| l.tone(i)).collect::<Vec<_>>();
    assert_eq!(row(look(1, Ladder::Decimal)), [0]);
    assert_eq!(row(look(2, Ladder::Decimal)), [0, 1]);
    assert_eq!(row(look(4, Ladder::Decimal)), [0, 2, 1, 2]);
    assert_eq!(row(look(10, Ladder::Decimal)), [0, 3, 2, 3, 2, 1, 2, 3, 2, 3]);
    assert_eq!(row(look(8, Ladder::Halves)), [0, 3, 2, 3, 1, 3, 2, 3]);
    assert_eq!(row(look(12, Ladder::FeetInches)), [0, 3, 3, 2, 3, 3, 1, 3, 3, 2, 3, 3]);
    assert!(look(25, Ladder::Decimal).tone(i64::MIN) < 4 && look(u32::MAX, Ladder::Halves).tone(i64::MAX) < 4);
}

#[test]
fn the_pitch_of_a_variable_grid_follows_the_drawings_scale_not_the_papers() {
    // The ladder is in the drawing's unit, measured through its scale. In inches at 1:100 a drawing inch is a hundredth of a paper one:
    // at 96 points to the paper inch, 0.96 points; the major is 50 drawing inches (48 points) and the finest 10 (9.6 points, at 125%).
    let cells = GridCells::default();
    for (name, k) in SCALES {
        for scaling in [1.0, 1.25] {
            let look = cells.look(Axis::X, k, 96.0, scaling).unwrap();
            let drawing_pitch = look.lines.pitch * k;
            let mantissa = drawing_pitch / 10f64.powf(drawing_pitch.log10().floor());
            assert!([1.0, 2.0, 2.5, 5.0].iter().any(|m| (m - mantissa).abs() < 1e-6), "{name}: {drawing_pitch} is a step of the ladder");
            assert!(look.lines.pitch * 96.0 >= 9.40 - 1e-9, "{name}: {} points", look.lines.pitch * 96.0);
        }
    }
    let look = cells.look(Axis::X, 100.0, 96.0, 1.25).unwrap();
    assert!(near(look.lines.pitch * 100.0, 10.0) && look.per_major == 5, "{look:?}");
}

#[test]
fn a_fixed_grid_is_at_the_origin_plus_multiples_of_the_spacing_whatever_the_zoom_and_the_scale() {
    // Origin 0.3, spacing 0.5, density 0: lines at 0.3, 0.8, 1.3 and -0.2 (drawing inches), at every zoom wide enough for each line.
    let cells = GridCells { density: (0.0, 0.0), spacing: (0.5, 0.5), origin: (0.3, 0.3), ..GridCells::default() };
    for (name, k) in SCALES {
        for zoom in [960.0, 9600.0, 400_000.0] {
            let x = cells.grid(Axis::X, k, zoom, 1.0).unwrap();
            assert!(near(x.pitch * k, 0.5), "{name} {zoom}");
            for line in [0.3, 0.8, 1.3, -0.2] {
                let at = x.nearest(line / k).unwrap();
                assert!(near(at * k, line), "{name} {zoom}: {line} -> {}", at * k);
            }
        }
    }
    // Zoomed far out, the lines kept are of the same lattice: every m-th, through the origin.
    let x = cells.look(Axis::X, 100.0, 96.0, 1.0).unwrap();
    let every = x.lines.pitch * 100.0 / 0.5;
    assert!(x.fixed && every > 1.0 && (every - every.round()).abs() < 1e-9 && near(x.lines.origin * 100.0, 0.3), "{x:?}");
    assert!(x.lines.pitch * 96.0 >= 3.5 * (1.0 - 1e-9) && (x.lines.pitch - 0.005) * 96.0 < 3.5, "the fewest kept lines that are 3.5 pixels apart");
    // Per axis: the y lines use the y cells.
    let cells = GridCells { density: (0.0, 0.0), spacing: (0.5, 0.25), origin: (0.0, 0.1), ..GridCells::default() };
    assert!(near(cells.grid(Axis::Y, 1.0, 96.0, 1.0).unwrap().pitch, 0.25));
    assert!(near(cells.grid(Axis::Y, 1.0, 96.0, 1.0).unwrap().origin, 0.1));
}

#[test]
fn a_fixed_grid_with_no_spacing_has_no_lines() {
    let cells = GridCells { density: (0.0, 0.0), spacing: (0.0, 0.0), ..GridCells::default() };
    assert!(cells.grid(Axis::X, 1.0, 96.0, 1.0).is_none());
    let cells = GridCells { density: (0.0, 0.0), spacing: (f64::NAN, -1.0), ..GridCells::default() };
    assert!(cells.grid(Axis::X, 1.0, 96.0, 1.0).is_none() && cells.grid(Axis::Y, 1.0, 96.0, 1.0).is_none());
}

#[test]
fn a_variable_grid_with_a_spacing_keeps_its_finest_a_step_of_the_major_and_not_under_it() {
    // Normal and 0.25 in: 0.5 in from 50% to 300% (0.25 in is no step of a major of 1 in), 0.25 in at 400%.
    let cells = GridCells { density: (4.0, 4.0), spacing: (0.25, 0.25), ..GridCells::default() };
    for zoom in [48.0, 96.0, 192.0, 288.0] {
        assert!(near(cells.grid(Axis::X, 1.0, zoom, 1.25).unwrap().pitch, 0.5), "{zoom}");
    }
    assert!(near(cells.grid(Axis::X, 1.0, 384.0, 1.25).unwrap().pitch, 0.25));
    // A spacing above the steps the zoom asks for leaves the smallest step of the major that is not under it: under a major of 5 in at 12.5%, a
    // spacing of 2 in gives 2.5 in (2 in is no step of 5 in).
    let wide = GridCells { density: (8.0, 8.0), spacing: (2.0, 2.0), ..GridCells::default() };
    assert!(near(wide.grid(Axis::X, 1.0, 12.0, 1.0).unwrap().pitch, 2.5), "{:?}", wide.look(Axis::X, 1.0, 12.0, 1.0));
}

#[test]
fn the_nearest_line_is_the_nearest_whatever_the_page_and_the_numbers() {
    let marks = Marks { pitch: 0.25, origin: 0.1 };
    assert!(near(marks.nearest(0.0).unwrap(), 0.1) && near(marks.nearest(0.2).unwrap(), 0.1) && near(marks.nearest(0.3).unwrap(), 0.35));
    assert!(near(marks.nearest(-0.2).unwrap(), -0.15));
    // Hostile numbers give nothing, not a panic or a nonsense line.
    assert_eq!(marks.nearest(f64::NAN), None);
    assert_eq!(marks.nearest(f64::INFINITY), None);
    assert_eq!(marks.nearest(1.0e300), None);
    assert!(Marks::new(0.0, 0.0, 1.0).is_none() && Marks::new(1.0, 0.0, 0.0).is_none() && Marks::new(f64::NAN, 0.0, 1.0).is_none());
    // Letter and A4 hold lines inside them whatever the scale.
    for (w, h) in [LETTER, A4] {
        for (_, k) in SCALES {
            let cells = GridCells::default();
            let x = cells.grid(Axis::X, k, 96.0, 1.0).unwrap();
            let at = x.nearest(w / 2.0).unwrap();
            assert!((at - w / 2.0).abs() <= x.pitch / 2.0 + 1e-9);
            let y = cells.grid(Axis::Y, k, 96.0, 1.0).unwrap();
            assert!((y.nearest(h / 2.0).unwrap() - h / 2.0).abs() <= y.pitch / 2.0 + 1e-9);
        }
    }
}

#[test]
fn the_rulers_subdivisions_are_in_the_rulers_unit_from_its_zero() {
    // A metre ruler at 1:100: whole centimetres, whatever the origin; the zero is the ruler origin (drawing inches).
    let mm = Unit::Millimetre;
    let cells = GridCells { ruler_unit: mm, ruler_origin: (1.0, 0.0), ..GridCells::default() };
    let per_unit = mm.base_per_unit();
    let x = cells.ruler(Axis::X, 1.0, 96.0, 1.0).unwrap();
    // 3 pixels apart at the least (density 32) and a whole number of them: one mm is 3.78 points, so 5 mm (18.9 points) is the first, half way between two numbers.
    let units = x.pitch / per_unit;
    assert!(near(units, 5.0), "{units}");
    assert!(x.pitch * 96.0 >= 3.0 * (1.0 - 1e-9));
    // The zero falls on a tick: the origin is the ruler origin (1 drawing inch).
    assert!(near(x.nearest(1.0).unwrap(), 1.0));
    // In fractional inches it halves from the inch: at 96 points to the inch a tick every thirty-second, 3 points (a new US drawing's ruler).
    let cells = GridCells { ruler_unit: Unit::InchFine, ..GridCells::default() };
    assert!(near(cells.ruler(Axis::X, 1.0, 96.0, 1.0).unwrap().pitch, 1.0 / 32.0));
    // In decimal inches it steps by 1, 2 and 5: 0.2 inch is 19.2 points, within a fortieth of 19.
    let cells = GridCells::default();
    assert!(near(cells.ruler(Axis::X, 1.0, 96.0, 1.0).unwrap().pitch, 0.2));
    // At 1:100 in metres the ruler counts metres of drawing and the ticks are far apart on paper.
    let cells = GridCells { ruler_unit: Unit::Metre, ..GridCells::default() };
    let m = cells.ruler(Axis::X, 100.0 * 39.37007874, 96.0, 1.0);
    assert!(m.is_some());
}

/// A grid line at 3 in, at 100% zoom (96 points to a paper inch) and 100% display scaling, with Snap on, Grid ticked and the Grid strength 5:
/// a guide let go 3 pixels beside the line stands on it, and one 6 pixels beside it finds none.
#[test]
fn a_guide_snaps_to_the_nearest_grid_line_within_the_grid_strength() {
    let doc = DocBuilder::new().page(1, PageBuilder::new()).build();
    let read = SnapPage::read(&doc, 1).unwrap();
    let settings = SnapSettings::of(&doc);
    assert!(settings.snap && settings.grid && settings.strength.grid == 5, "{settings:?}");
    // A decimal-inch grid at 100% has lines 0.2 in apart, 19.2 pixels: 3 in is one of them.
    let lines = read.grid.grid(Axis::X, read.k, 96.0, 1.0).unwrap();
    assert!(near(lines.pitch, 0.2) && near(lines.nearest(3.0).unwrap(), 3.0), "{lines:?}");
    let beside = |pixels: f64| 3.0 + pixels / 96.0;
    let line = |axis, at| nearest_grid_line(&read, &settings, axis, at, 96.0, 1.0);
    assert!(line(Axis::X, beside(3.0)).is_some_and(|at| near(at, 3.0)), "3 pixels right of the line stands on it: {:?}", line(Axis::X, beside(3.0)));
    assert_eq!(line(Axis::X, beside(6.0)), None, "6 pixels right of the line is past the Grid strength of 5");
    assert!(line(Axis::Y, beside(3.0)).is_some_and(|at| near(at, 3.0)), "the y axis has its own lines: {:?}", line(Axis::Y, beside(3.0)));
    // Grid cleared, or Snap off, gives none.
    let cleared = SnapSettings { grid: false, ..settings };
    let off = SnapSettings { snap: false, ..settings };
    assert_eq!(nearest_grid_line(&read, &cleared, Axis::X, beside(3.0), 96.0, 1.0), None, "Grid cleared");
    assert_eq!(nearest_grid_line(&read, &off, Axis::X, beside(3.0), 96.0, 1.0), None, "Snap off");
    // Strength 0 pulls only a place already on the line.
    let zero = SnapSettings { strength: Strength { grid: 0, ..settings.strength }, ..settings };
    assert!(nearest_grid_line(&read, &zero, Axis::X, 3.0, 96.0, 1.0).is_some_and(|at| near(at, 3.0)));
    assert_eq!(nearest_grid_line(&read, &zero, Axis::X, beside(3.0), 96.0, 1.0), None);
}

/// A ruler tick at 3 in, at 100% zoom (96 points to a paper inch) and 100% display scaling, with Snap on and Ruler ticked and the Ruler strength 4:
/// a guide let go 3 pixels beside the tick stands on it, and one 5 pixels beside it finds none.
#[test]
fn a_guide_snaps_to_the_nearest_ruler_tick_within_the_ruler_strength() {
    let doc = DocBuilder::new().page(1, PageBuilder::new()).build();
    let read = SnapPage::read(&doc, 1).unwrap();
    let settings = SnapSettings::of(&doc);
    assert!(settings.snap && settings.ruler && settings.strength.ruler == 4, "{settings:?}");
    let ticks = read.grid.ruler(Axis::X, read.k, 96.0, 1.0).unwrap();
    assert!(near(ticks.pitch, 0.2) && near(ticks.nearest(3.0).unwrap(), 3.0), "{ticks:?}");
    let beside = |pixels: f64| 3.0 + pixels / 96.0;
    let line = |axis, at| nearest_ruler_line(&read, &settings, axis, at, 96.0, 1.0);
    assert!(line(Axis::X, beside(3.0)).is_some_and(|at| near(at, 3.0)), "3 pixels right of the tick stands on it: {:?}", line(Axis::X, beside(3.0)));
    assert_eq!(line(Axis::X, beside(5.0)), None, "5 pixels right of the tick is past the Ruler strength of 4");
    assert!(line(Axis::Y, beside(3.0)).is_some_and(|at| near(at, 3.0)), "the y axis has its own ticks: {:?}", line(Axis::Y, beside(3.0)));
    let cleared = SnapSettings { ruler: false, ..settings };
    let off = SnapSettings { snap: false, ..settings };
    assert_eq!(nearest_ruler_line(&read, &cleared, Axis::X, beside(3.0), 96.0, 1.0), None, "Ruler clear");
    assert_eq!(nearest_ruler_line(&read, &off, Axis::X, beside(3.0), 96.0, 1.0), None, "Snap off");
    let zero = SnapSettings { strength: Strength { ruler: 0, ..settings.strength }, ..settings };
    assert!(nearest_ruler_line(&read, &zero, Axis::X, 3.0, 96.0, 1.0).is_some_and(|at| near(at, 3.0)));
    assert_eq!(nearest_ruler_line(&read, &zero, Axis::X, beside(3.0), 96.0, 1.0), None);
    let grid_clear = SnapSettings { grid: false, ..settings };
    assert!(nearest_ruler_line(&read, &grid_clear, Axis::X, beside(3.0), 96.0, 1.0).is_some_and(|at| near(at, 3.0)), "Grid clear does not matter");
}

#[test]
fn a_unit_that_makes_no_ruler_makes_none() {
    let cells = GridCells { ruler_unit: Unit::Unitless, ..GridCells::default() };
    // A unit with no length gives no usable pitch or a ladder one; never a panic.
    let _ = cells.ruler(Axis::X, 1.0, 96.0, 1.0);
    let cells = GridCells::default();
    assert!(cells.ruler(Axis::X, 1.0, 0.0, 1.0).is_none(), "no zoom, no points to count");
    assert!(cells.ruler(Axis::X, f64::NAN, 96.0, 1.0).is_none());
    assert!(cells.grid(Axis::X, 0.0, 96.0, 1.0).is_none());
}
