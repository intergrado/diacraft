//! The heights of a table's rows as a save finds them, for any small grid: they are read from the edges of the cells and are as high together as the group.

use std::sync::Arc;

use diacraft_doc::{Cell, CellMark, Shape};
use proptest::prelude::*;

use super::{Member, grew, row_heights};

/// How far a height may be from what it has to be: a cell keeps nine digits after the point.
const NEAR: f64 = 1e-7;

/// A table: for each row its height in the drawing and the one its file states, in hundredths of an inch, and for each column the rows that its cells go over, one after another.
#[derive(Clone, Debug)]
struct Table {
    rows: Vec<(u32, u32)>,
    columns: Vec<Vec<usize>>,
}

impl Table {
    /// The height of the rows from `from` to `to` in the drawing, inches.
    fn height(&self, from: usize, to: usize) -> f64 {
        f64::from(self.rows[from..to].iter().map(|row| row.0).sum::<u32>()) / 100.0
    }

    /// The first row of each cell and the one after its last, column by column: the last cell of a column ends with the table.
    fn spans(&self) -> Vec<(usize, usize)> {
        let mut spans = Vec::new();
        for column in &self.columns {
            let mut from = 0;
            for over in column {
                let to = (from + over).min(self.rows.len());
                if from < to {
                    spans.push((from, to));
                }
                from = to;
            }
            if from < self.rows.len() {
                spans.push((from, self.rows.len()));
            }
        }
        spans
    }

    fn cells(&self) -> Vec<(Arc<Shape>, CellMark)> {
        let mark = |(from, to): (usize, usize)| CellMark {
            row: u32::try_from(from).unwrap(),
            column: 0,
            rows_spanned: u32::try_from(to - from).unwrap(),
            columns_spanned: 1,
            old_height: None,
        };
        let drawn = |(from, to): (usize, usize)| {
            let (height, below) = (self.height(from, to), self.height(to, self.rows.len()));
            shape(&[("Height", height), ("LocPinY", height / 2.0), ("PinY", below + height / 2.0)])
        };
        self.spans().into_iter().map(|span| (drawn(span), mark(span))).collect()
    }
}

fn table() -> impl Strategy<Value = Table> {
    let rows = proptest::collection::vec((0..300_u32, prop_oneof![1 => Just(0_u32), 4 => 1..300_u32]), 1..7);
    let columns = proptest::collection::vec(proptest::collection::vec(1..4_usize, 6), 1..4);
    (rows, columns).prop_map(|(rows, columns)| Table { rows, columns })
}

fn shape(cells: &[(&str, f64)]) -> Arc<Shape> {
    let mut shape = Shape::new(1);
    for (name, value) in cells {
        Arc::make_mut(&mut shape.sheet).cells.put(name, Cell::number(*value));
    }
    Arc::new(shape)
}

/// The heights that the save finds, in a group as high as its rows on a page of the scale `factor`.
fn found(table: &Table, factor: f64) -> Option<Vec<f64>> {
    let cells = table.cells();
    let members: Vec<Member<'_>> = cells.iter().map(|(shape, mark)| Member { at: 0, shape, mark: *mark }).collect();
    let stated: Vec<f64> = table.rows.iter().map(|row| f64::from(row.1) / 100.0).collect();
    row_heights(&shape(&[("Height", table.height(0, table.rows.len()))]), &members, table.rows.len(), factor, &stated)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 2048,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// The rows between two edges that cells have are as high as the edges are apart, and share that as the file's heights do, alike where it states none.
    #[test]
    fn the_rows_are_as_high_as_the_edges_of_the_cells_are_apart(table in table(), factor in proptest::sample::select(&[1.0, 0.25, 2.0][..])) {
        let found = found(&table, factor).unwrap();
        prop_assert_eq!(found.len(), table.rows.len());
        let mut edges: Vec<usize> = table.spans().into_iter().flat_map(|(from, to)| [from, to]).collect();
        edges.sort_unstable();
        edges.dedup();
        for edge in edges.windows(2) {
            let (from, to) = (edge[0], edge[1]);
            let whole = table.height(from, to) * factor;
            let stated = table.rows[from..to].iter().map(|row| f64::from(row.1)).sum::<f64>();
            for (row, height) in found.iter().enumerate().take(to).skip(from) {
                let share = if stated > 0.0 { f64::from(table.rows[row].1) / stated } else { 1.0 / f64::from(u32::try_from(to - from).unwrap()) };
                prop_assert!((height - whole * share).abs() < NEAR, "row {} is {} high in {:?}", row, height, found);
            }
        }
    }

    /// Rows that a resize made higher or lower are the same rows. With one of them higher by a hundredth of an inch, or with one row fewer, they are not.
    #[test]
    fn rows_scaled_alike_are_told_from_a_row_that_grew(rows in proptest::collection::vec(10..300_u32, 2..7), scale in 0.2..5.0_f64, pick in 0..6_usize, by in 0.01..3.0_f64) {
        let before: Vec<f64> = rows.iter().map(|row| f64::from(*row) / 100.0).collect();
        let mut now: Vec<f64> = before.iter().map(|row| row * scale).collect();
        prop_assert!(!grew(&now, &before, scale));
        now[pick % rows.len()] += by;
        prop_assert!(grew(&now, &before, scale));
        now[pick % rows.len()] -= by;
        now.pop();
        prop_assert!(grew(&now, &before, scale));
    }
}

#[test]
fn a_group_that_does_not_say_its_rows_has_no_heights() {
    let table = Table { rows: vec![(100, 100), (100, 100)], columns: vec![vec![1, 1]] };
    let cells = table.cells();
    let members: Vec<Member<'_>> = cells.iter().map(|(shape, mark)| Member { at: 0, shape, mark: *mark }).collect();
    let group = shape(&[("Height", 2.0)]);
    assert_eq!(row_heights(&group, &members, 2, 1.0, &[1.0, 1.0]), Some(vec![1.0, 1.0]));
    assert_eq!(row_heights(&group, &members, 2, 1.0, &[1.0]), None, "the file states another number of rows");
    assert_eq!(row_heights(&group, &members, 0, 1.0, &[]), None);
    assert_eq!(row_heights(&shape(&[]), &members, 2, 1.0, &[1.0, 1.0]), None, "a group with no height");
}
