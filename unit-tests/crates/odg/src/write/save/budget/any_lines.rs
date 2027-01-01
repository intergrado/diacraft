//! What is counted of the outlines before a save is no less than what a read takes for them, for any outlines of lines: rows by share, by value or by both, polylines of shares and of lengths, in shapes
//! of any size and with texts met before or not.
//!
//! **Only of lines, and of sections that are written in one set.** A curve, a rounded corner and a section that is written once to fill and once to stroke take more rows in the path than the shape has,
//! and the count is of the shape's rows.

use proptest::prelude::*;

use super::*;

/// The rows of a section after its move.
#[derive(Clone, Debug)]
enum Line {
    /// `RelLineTo`.
    Shares([f64; 2]),
    /// `LineTo`, each coordinate a formula of the frame or a length with none.
    To([Coordinate; 2]),
    /// `PolylineTo`: whether the vertices are shares along each axis, the vertices, and the end.
    Poly([bool; 2], Vec<[f64; 2]>, [Coordinate; 2]),
}

#[derive(Clone, Debug)]
struct Outlined {
    size: [f64; 2],
    /// `NoFill` and `NoLine` of the sections that fill: the same for all, so that one set holds them.
    fills: [&'static str; 2],
    /// Each with whether it only strokes, and where it begins.
    sections: Vec<(bool, [Coordinate; 2], Vec<Line>)>,
}

/// A coordinate as a share of the frame, and whether its cell says a share or a length.
type Coordinate = (f64, bool);

impl Line {
    fn row(&self, size: [f64; 2]) -> Row {
        let kind = |kind: &str| Row { row_type: Some(Arc::from(kind)), ..Row::default() };
        match self {
            Line::Shares([x, y]) => {
                let mut row = kind("RelLineTo");
                row.cells.insert(CellName::new("X"), cell(&x.to_string()));
                row.cells.insert(CellName::new("Y"), cell(&y.to_string()));
                row
            }
            Line::To(end) => {
                let mut row = kind("LineTo");
                ends(&mut row, end, size);
                row
            }
            Line::Poly(shares, points, end) => {
                let mut row = kind("PolylineTo");
                ends(&mut row, end, size);
                let along = |axis: usize, share: f64| if shares[axis] { share } else { share * size[axis] };
                let points: String = points.iter().map(|&[x, y]| format!(",{},{}", along(0, x), along(1, y))).collect();
                let [x, y] = shares.map(|is_share| u8::from(!is_share));
                row.cells.insert(CellName::new("A"), cell(&format!("POLYLINE({x},{y}{points})")));
                row
            }
        }
    }
}

impl Outlined {
    fn shape(&self, id: u32) -> Arc<Shape> {
        let mut made = (*framed(id, f64::from(id), 0)).clone();
        let sheet = Arc::make_mut(&mut made.sheet);
        for (name, extent) in ["Width", "Height"].into_iter().zip(self.size) {
            sheet.cells.insert(CellName::new(name), cell(&extent.to_string()));
        }
        sheet.sections.clear();
        for (ix, (only_strokes, start, lines)) in (0..).zip(&self.sections) {
            let mut section = Section::new("Geometry", Some(ix));
            let [no_fill, no_line] = if *only_strokes { ["1", "0"] } else { self.fills };
            section.cells.insert(CellName::new("NoFill"), cell(no_fill));
            section.cells.insert(CellName::new("NoLine"), cell(no_line));
            let mut first = Row { row_type: Some(Arc::from("MoveTo")), ..Row::default() };
            ends(&mut first, start, self.size);
            for (row_ix, mut row) in (1..).zip(std::iter::once(first).chain(lines.iter().map(|line| line.row(self.size)))) {
                row.ix = Some(row_ix);
                section.rows.push(Arc::new(row));
            }
            sheet.sections.push(Arc::new(section));
        }
        Arc::new(made)
    }
}

/// A share: none, the whole, one of a few that come again and again, any on the page, and some past it on either side.
fn share() -> impl Strategy<Value = f64> {
    prop_oneof![
        1 => Just(0.0),
        1 => Just(1.0),
        1 => Just(-1.0),
        4 => (-4..12_i32).prop_map(|n| f64::from(n) * 0.125),
        6 => -0.5..1.5,
        1 => -1.0e-6..1.0e-6,
        1 => -1.0e9..1.0e9,
    ]
}

fn line() -> impl Strategy<Value = Line> {
    let end = || [(share(), any::<bool>()), (share(), any::<bool>())];
    prop_oneof![
        [share(), share()].prop_map(Line::Shares),
        end().prop_map(Line::To),
        (any::<[bool; 2]>(), proptest::collection::vec([share(), share()], 0..40), end())
            .prop_map(|(shares, points, end)| Line::Poly(shares, points, end)),
    ]
}

fn outlined_shape() -> impl Strategy<Value = Outlined> {
    let extent = || prop_oneof![Just(1.0), Just(2.0), 0.01..40.0];
    let start = [(share(), any::<bool>()), (share(), any::<bool>())];
    let section = (any::<bool>(), start, proptest::collection::vec(line(), 1..8));
    let fills = prop_oneof![Just(["0", "0"]), Just(["0", "1"])];
    ([extent(), extent()], fills, proptest::collection::vec(section, 1..4)).prop_map(|(size, fills, sections)| Outlined { size, fills, sections })
}

/// The cells `X` and `Y` of a row that ends at `end`.
fn ends(row: &mut Row, end: &[Coordinate; 2], size: [f64; 2]) {
    for (((name, axis), &(share, by_share)), extent) in [("X", "Width"), ("Y", "Height")].into_iter().zip(end).zip(size) {
        let value = (share * extent).to_string();
        let formula = by_share.then(|| format!("{axis}*{share}"));
        row.cells.insert(CellName::new(name), Cell::read(formula.as_deref(), Some(&value), None, None, &mut 1_000));
    }
}

/// The items a read takes of the file of `doc` with the outlines of `over` as rectangles, and how many shapes the save made rectangles.
fn read_with(doc: &Document, over: HashSet<(usize, u32)>) -> (u64, usize) {
    let mut work = WriteWork { outline_known: Some(Arc::new(over)), ..WriteWork::default() };
    let written = write_counted(doc, None, &WriteOptions::default(), &mut work).unwrap_or_else(|e| panic!("{e}"));
    let rectangles = written.notes.iter().filter(|note| matches!(note, SaveNote::OutlineApproximated { .. })).count();
    (read(&written.bytes, &Limits::default()).unwrap_or_else(|e| panic!("{e}")).1.work.items, rectangles)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn the_items_counted_for_any_lines_are_no_less_than_a_read_takes(shapes in proptest::collection::vec(outlined_shape(), 1..6)) {
        let doc = drawing(&[(1..).zip(&shapes).map(|(id, shape)| shape.shape(id)).collect()]);
        let listed = polylines(&doc);
        let counted: u64 = listed.iter().map(|shape| shape.2 as u64).sum();
        let (real, left_out) = read_with(&doc, HashSet::new());
        prop_assert_eq!(left_out, 0, "every outline is written");
        let (rectangles, _) = read_with(&doc, past(&listed, 0));
        prop_assert!(real <= rectangles + counted, "a read takes {real}, {rectangles} without the outlines, and {counted} are counted");
    }
}
