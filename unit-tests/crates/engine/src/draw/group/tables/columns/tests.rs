//! The width that a new size gives a table with columns that state no width: their shares of the width asked for are stated, so the width that fits them is taken at once.

use std::sync::Arc;

use diacraft_doc::{Cell, CellMark, CellName, MemberMark, Shape, ShapeList, TableMark, looks_stamp, words_stamp};
use proptest::prelude::*;

use super::{asked, column_widths, fitting, frame_that_fits, hundredths, inches};

/// The drawing units to an inch of the page: not 1, so that a width in the wrong unit is seen.
const PER_INCH: f64 = 2.0;

/// A column: the width that it states in hundredths of a millimetre, or `None`; its share of what the others leave; and the least width of its cell, from 100 on.
type Column = (Option<i64>, u32, i64);

/// A shape with these cells.
fn shape(cells: &[(&str, f64)]) -> Shape {
    let mut shape = Shape::new(1);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::number(*value));
    }
    shape
}

/// The group of a table `width` hundredths of a millimetre wide, with one row and a cell in each of `columns`, and its mark.
fn table(columns: &[Column], width: i64) -> (Shape, TableMark) {
    let cell = |(column, &(_, _, least)): (u32, &Column)| {
        let mut member = shape(&[("LeftMargin", inches(least - 100))]);
        let mark = CellMark { row: 0, column, rows_spanned: 1, columns_spanned: 1, old_height: None };
        member.ext.make_mut().odf.held.push(MemberMark::Cell(mark).held());
        Arc::new(member)
    };
    let mut group = shape(&[("Width", inches(width) * PER_INCH)]);
    group.children = ShapeList::from_vec((0..).zip(columns).map(cell).collect());
    let open = columns.iter().any(|(stated, ..)| stated.is_none());
    let share = |&(stated, share, _): &Column| stated.is_none().then_some(share);
    let mark = TableMark {
        rows: 1,
        columns: u32::try_from(columns.len()).unwrap(),
        column_widths: columns.iter().map(|(stated, ..)| inches(stated.unwrap_or(0))).collect(),
        row_heights: vec![1.0],
        row_growth: Vec::new(),
        open_columns: if open { columns.iter().map(share).collect() } else { Vec::new() },
        open_rows: false,
        looks: looks_stamp(std::iter::empty()),
        words: words_stamp(std::iter::empty()),
    };
    (group, mark)
}

/// Asks for `wanted` as the width of the table of `columns`, and holds the width it gets to what is true for every table: it is not below the one asked for, the columns take it, and the saved file opens
/// with no column below its least width and with columns no wider together than the table, but for the hundredths that cutting takes. The answer is the width.
fn held(columns: &[Column], wanted: i64) -> i64 {
    let (group, mut mark) = table(columns, wanted);
    let width = hundredths(fitting(&group, &mut mark, PER_INCH, true) / PER_INCH);
    let (stated, cells) = (mark.column_widths.iter().copied().map(hundredths).collect::<Vec<_>>(), asked(&group));
    let shown = column_widths(&stated, &cells, Some(width));
    assert!(width >= wanted.max(0), "{columns:?} asked for {wanted} gets {width}");
    assert!(shown.iter().zip(columns).all(|(shown, (.., least))| shown >= least), "{columns:?} in {width} opens as {shown:?}");
    let cut = i64::try_from(columns.len()).unwrap() - 2;
    assert!(shown.iter().sum::<i64>() <= width + cut.max(0), "{columns:?} in {width} opens as {shown:?}");
    assert_eq!(frame_that_fits(&stated, &cells, width), width, "{columns:?} asked for {wanted} does not take {width}");
    width
}

/// The first column needs 1 mm more than it states and the last has 0.1 mm to give, and the column between them states none. What the first pass cannot take from the others makes the table a little wider.
#[test]
fn a_column_of_no_width_beside_a_column_below_its_least_gets_a_width_near_the_one_asked_for() {
    let columns = [(Some(500), 1, 600), (None, 1, 600), (Some(610), 1, 600)];
    for (wanted, given) in [(1900, 1978), (2000, 2076), (4000, 4043), (6200, 6207), (6600, 6600)] {
        assert_eq!(held(&columns, wanted), given, "asked for {wanted}");
    }
}

/// Asked for 8 mm, the columns that state a width take more than that, so the other one gets no share and stands at its least width.
#[test]
fn a_column_that_gets_no_share_of_the_width_asked_for_stands_at_its_least() {
    let columns = [(None, 1, 600), (Some(300), 1, 600), (Some(550), 1, 400)];
    assert_eq!(held(&columns, 800), 1600);
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 1024,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// Any table of up to six columns, asked for any width, below nothing too.
    #[test]
    fn a_table_gets_no_less_than_asked_and_no_column_below_its_least(
        columns in proptest::collection::vec((prop_oneof![Just(None), (0..900i64).prop_map(Some), (0..6000i64).prop_map(Some)], 0..5u32, 100..900i64), 1..7),
        wanted in prop_oneof![-50..3000i64, -500..20_000i64],
    ) {
        held(&columns, wanted);
    }
}
