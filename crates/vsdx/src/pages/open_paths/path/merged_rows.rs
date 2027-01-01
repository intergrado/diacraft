//! The rows of a path as a shape has them, read where they stand.

use std::sync::Arc;

use diacraft_doc::{Row, Section};

use super::merged_row::MergedRow;

/// The rows of a path as a shape has them, in the order of their numbers, **read where they stand**: the shape's own and those of its master, which are the two sheets a cell of a path is looked for
/// on. They are the rows of `Resolver::effective_rows`, which finds each cell of each row on its own: too much for a path of thousands of points, of which only the numbers are asked.
pub(super) struct MergedRows<'a> {
    near: &'a [Arc<Row>],
    far: &'a [Arc<Row>],
}

impl<'a> MergedRows<'a> {
    /// The rows of the sections `layers`, the nearest first. `None` where the rows of one do not stand in the order of their numbers, each with a number of its own, as every writer puts them: the
    /// resolver settles what counts there.
    pub(super) fn of(layers: &[&'a Arc<Section>]) -> Option<MergedRows<'a>> {
        let (near, far): (&[Arc<Row>], &[Arc<Row>]) = match layers {
            [] => (&[], &[]),
            [near] => (&near.rows, &[]),
            [near, far] => (&near.rows, &far.rows),
            _ => return None,
        };
        (in_order(near) && in_order(far)).then_some(MergedRows { near, far })
    }
}

impl<'a> Iterator for MergedRows<'a> {
    type Item = MergedRow<'a>;

    /// The next row that is not deleted. A row that the shape deletes is gone, and one that the master deletes is gone where the shape has none of its own.
    fn next(&mut self) -> Option<MergedRow<'a>> {
        loop {
            let ix = match (number_of(self.near), number_of(self.far)) {
                (Some(near), Some(far)) => near.min(far),
                (near, far) => near.or(far)?,
            };
            let near = take(&mut self.near, ix);
            let far = take(&mut self.far, ix).filter(|row| !row.del);
            if near.is_some_and(|row| row.del) || (near.is_none() && far.is_none()) {
                continue;
            }
            return Some(MergedRow { near, far });
        }
    }
}

/// Whether each row has a number, and a greater one than the row before it.
fn in_order(rows: &[Arc<Row>]) -> bool {
    rows.iter().all(|row| row.ix.is_some()) && rows.is_sorted_by(|a, b| a.ix < b.ix)
}

/// The number of the first of `rows`.
fn number_of(rows: &[Arc<Row>]) -> Option<u32> {
    rows.first().and_then(|row| row.ix)
}

/// Takes the first of `rows` when it has the number `ix`.
fn take<'a>(rows: &mut &'a [Arc<Row>], ix: u32) -> Option<&'a Row> {
    let (first, rest) = rows.split_first()?;
    (first.ix == Some(ix)).then(|| {
        *rows = rest;
        &**first
    })
}
