use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Section, Value};

use super::*;

type P = (f64, f64);

fn number_cell(v: f64) -> Cell {
    Cell::constant(Value::from_number(v).unwrap())
}

fn row_of(kind: Option<&str>, ix: u32, cells: &[(&str, f64)]) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: kind.map(Arc::from), ..Row::default() };
    for (name, v) in cells {
        row.cells.insert(CellName::new(name), number_cell(*v));
    }
    Arc::new(row)
}

/// A line from `a` to `b` whose frame is `height` high and holds its ends `low` above its bottom, with a point at each of `points`: along the line and across it, inches from the frame's corner.
fn line((a, b): (P, P), (height, low): (f64, f64), points: &[P]) -> Sheet {
    let mut sheet = Sheet::default();
    let length = (b.0 - a.0).hypot(b.1 - a.1);
    // A turn is held at nine places, as a drawing's copy holds it.
    let angle = ((b.1 - a.1).atan2(b.0 - a.0) * 1.0e9).round() / 1.0e9;
    let cells = [
        ("BeginX", a.0),
        ("BeginY", a.1),
        ("EndX", b.0),
        ("EndY", b.1),
        ("PinX", f64::midpoint(a.0, b.0)),
        ("PinY", f64::midpoint(a.1, b.1)),
        ("Width", length),
        ("Height", height),
        ("LocPinX", length / 2.0),
        ("LocPinY", low),
        ("Angle", angle),
    ];
    for (name, v) in cells {
        sheet.cells.insert(CellName::new(name), number_cell(v));
    }
    let mut section = Section::new("Connection", None);
    section.rows = points.iter().zip(0..).map(|((x, y), ix)| row_of(None, ix, &[("X", *x), ("Y", *y)])).collect();
    sheet.sections.push(Arc::new(section));
    sheet
}

/// The arc over a chord of 4 inches with a bow of 1: a half ellipse, its frame 1 inch high and its ends at the bottom of it.
fn arc((a, b): (P, P), points: &[P]) -> Sheet {
    let mut sheet = line((a, b), (1.0, 0.0), points);
    let mut section = Section::new("Geometry", Some(0));
    section.cells.insert(CellName::new("NoFill"), number_cell(1.0));
    section.rows.push(row_of(Some("MoveTo"), 1, &[("X", 0.0), ("Y", 0.0)]));
    section.rows.push(row_of(Some("EllipticalArcTo"), 2, &[("X", 4.0), ("Y", 0.0), ("A", 2.0), ("B", 1.0), ("C", 0.0), ("D", 2.0)]));
    sheet.sections.push(Arc::new(section));
    sheet
}

/// The points in the box, by number, and the box's size.
fn shares(sheet: &Sheet, outer: &Affine, of: LineBox) -> (Vec<(usize, f64, f64)>, P) {
    let (rows, frame) = line_rows_of(sheet, outer, of, &mut 0).expect("rows");
    let near = |v: f64| (v * 1.0e6).round() / 1.0e6;
    (rows.iter().map(|r| (r.row, near(r.point.x), near(r.point.y))).collect(), (near(frame.size.0), near(frame.size.1)))
}

/// **A point a quarter along a line is a quarter along the box of its ends**, whichever way the line runs, from the left and the bottom of the page. A box with no length along an axis has it at the middle.
#[test]
fn a_point_of_a_line_is_its_share_of_the_box_of_the_ends_on_the_page() {
    let cases: [((P, P), P, P); 5] = [
        (((2.0, 6.0), (6.0, 6.0)), (0.25, 0.5), (4.0, 0.0)),
        (((2.0, 4.0), (6.0, 6.0)), (0.25, 0.25), (4.0, 2.0)),
        (((2.0, 6.0), (6.0, 4.0)), (0.25, 0.75), (4.0, 2.0)),
        (((3.0, 7.0), (3.0, 3.0)), (0.5, 0.75), (0.0, 4.0)),
        (((6.0, 6.0), (2.0, 6.0)), (0.75, 0.5), (4.0, 0.0)),
    ];
    for ((a, b), (x, y), size) in cases {
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        let sheet = line((a, b), (0.0, 0.0), &[(length / 4.0, 0.0)]);
        assert_eq!(shares(&sheet, &Affine::IDENTITY, LineBox::Ends), (vec![(0, x, y)], size), "{a:?} to {b:?}");
    }
}

/// **The frame of a master's line may be a quarter of an inch high with its ends along the bottom**: the points are measured from the line of the ends, not from the middle of the frame.
#[test]
fn a_line_whose_ends_are_not_at_the_middle_of_its_frame_has_its_points_on_the_line_of_the_ends() {
    for low in [0.0, 0.1, 0.25] {
        let sheet = line(((2.0, 4.0), (5.0, 8.0)), (0.25, low), &[(1.25, low), (5.0, low)]);
        assert_eq!(
            shares(&sheet, &Affine::IDENTITY, LineBox::Ends),
            (vec![(0, 0.25, 0.25), (1, 1.0, 1.0)], (3.0, 4.0)),
            "ends {low} above the bottom"
        );
    }
}

/// A point beside the line is in the box of a slanted line, and in none of a level one: it is left out, and the numbers of the others stay.
#[test]
fn a_point_past_the_box_is_left_out_and_the_others_keep_their_numbers() {
    let level = line(((2.0, 6.0), (6.0, 6.0)), (0.5, 0.25), &[(1.0, 0.0), (1.0, 0.25), (4.0, 0.2504)]);
    assert_eq!(shares(&level, &Affine::IDENTITY, LineBox::Ends).0, [(1, 0.25, 0.5), (2, 1.0, 0.5)], "a file's rounding is on the line");
    let slanted = line(((2.0, 2.0), (5.0, 6.0)), (1.0, 0.5), &[(2.5, 1.0), (0.0, 1.0)]);
    // The middle, half an inch across the line: 0.4 inch left and 0.3 up. The begin, as far across it: left of the box.
    let (rows, _) = shares(&slanted, &Affine::IDENTITY, LineBox::Ends);
    assert_eq!(rows, [(0, 0.366667, 0.575)]);
}

/// The points of an arc are measured on the box of the arc, whose top is where the chord is not, and turn with it.
#[test]
fn a_point_of_an_arc_is_its_share_of_the_box_of_the_arc() {
    let points = [(2.0, 1.0), (0.0, 0.0), (4.0, 0.0), (2.0, 1.5)];
    let (level, size) = shares(&arc(((1.0, 3.0), (5.0, 3.0)), &points), &Affine::IDENTITY, LineBox::Outline);
    assert_eq!((level, size), (vec![(0, 0.5, 1.0), (1, 0.0, 0.0), (2, 1.0, 0.0)], (4.0, 1.0)), "and a point over the arc is no point of its box");
    let (upright, size) = shares(&arc(((3.0, 1.0), (3.0, 5.0)), &points), &Affine::IDENTITY, LineBox::Outline);
    assert_eq!((upright, size), (vec![(0, 0.0, 0.5), (1, 1.0, 0.0), (2, 1.0, 1.0)], (1.0, 4.0)), "an arc drawn upwards bows to the left");
}

/// The groups around the shape are in the measure: a group turned by a quarter turn turns the box.
#[test]
fn the_map_of_the_groups_around_a_line_is_in_the_measure() {
    let sheet = line(((1.0, 1.0), (5.0, 1.0)), (0.0, 0.0), &[(1.0, 0.0)]);
    let quarter = Affine { a: 0.0, b: 1.0, c: -1.0, d: 0.0, e: 7.0, f: 2.0 };
    assert_eq!(shares(&sheet, &quarter, LineBox::Ends), (vec![(0, 0.5, 0.25)], (0.0, 4.0)));
}

/// The way out of a point is a direction of the page, and what nine places leave of a quarter turn is none.
#[test]
fn the_way_out_of_a_point_is_the_pages() {
    let way = |ends: (P, P)| {
        let mut sheet = line(ends, (0.0, 0.0), &[(1.0, 0.0)]);
        let section = Arc::make_mut(&mut sheet.sections[0]);
        let row = Arc::make_mut(&mut section.rows[0]);
        row.cells.insert(CellName::new("DirX"), number_cell(0.0));
        row.cells.insert(CellName::new("DirY"), number_cell(1.0));
        line_rows_of(&sheet, &Affine::IDENTITY, LineBox::Ends, &mut 0).unwrap().0[0].point.way
    };
    assert_eq!(way(((1.0, 1.0), (4.0, 1.0))), Some((0.0, 1.0)));
    let up = way(((1.0, 1.0), (1.0, 4.0))).unwrap();
    assert!(up.1 == 0.0 && (up.0 + 1.0).abs() < 1.0e-9, "the line runs up, and its left is the page's: {up:?}");
    let mut none = line(((1.0, 1.0), (4.0, 1.0)), (0.0, 0.0), &[(1.0, 0.0)]);
    assert_eq!(line_rows_of(&none, &Affine::IDENTITY, LineBox::Ends, &mut 0).unwrap().0[0].point.way, None);
    // A place that is no number is no point, and numbers that do not rise are no list of points.
    let section = Arc::make_mut(&mut none.sections[0]);
    section.rows = vec![row_of(None, 0, &[("Y", 0.0)]), row_of(None, 1, &[("X", 1.0), ("Y", 0.0)])].into();
    assert_eq!(shares(&none, &Affine::IDENTITY, LineBox::Ends).0, [(1, 0.333333, 0.5)]);
    let section = Arc::make_mut(&mut none.sections[0]);
    section.rows = vec![row_of(None, 1, &[("X", 1.0), ("Y", 0.0)]), row_of(None, 1, &[("X", 2.0), ("Y", 0.0)])].into();
    assert!(line_rows_of(&none, &Affine::IDENTITY, LineBox::Ends, &mut 0).is_none());
}
