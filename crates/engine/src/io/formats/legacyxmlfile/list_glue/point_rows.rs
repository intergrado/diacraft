//! The connection points of a shape by what a row of a list of connections names them with.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{RowKey, SectionKey, ShapeRef, SheetRef};

use crate::draw::{ConnectionPoint, Reader};

/// The connection points of a shape as a row of the list names them: what each name gives is the index the point has in DiaCraft.
#[derive(Default)]
pub(super) struct PointRows {
    /// By the number of the row, or by its place where no row of the shape has a number.
    pub(super) by_number: HashMap<u32, u32>,
    /// In the order of the numbers of the rows.
    pub(super) in_order: Vec<u32>,
    pub(super) by_name: HashMap<Arc<str>, u32>,
}

impl PointRows {
    /// The points `points` of the rows with the keys `keys`, both in the order of the rows.
    pub(super) fn of(keys: &[RowKey], points: &[ConnectionPoint]) -> PointRows {
        let numbered = keys.iter().any(|key| number_of(key).is_some());
        let mut rows = PointRows::default();
        for (place, (key, point)) in (0u32..).zip(keys.iter().zip(points)) {
            if let Some(number) = if numbered { number_of(key) } else { Some(place) } {
                rows.by_number.entry(number).or_insert(point.index);
            }
            if let RowKey::Name(name) = key {
                rows.by_name.entry(Arc::clone(name)).or_insert(point.index);
            }
        }
        rows.in_order = points.iter().map(|point| point.index).collect();
        rows.in_order.sort_unstable();
        rows
    }
}

/// The keys of the `Connection` rows of the shape at `at`, in their order.
pub(super) fn row_keys(reader: &Reader<'_>, at: &ShapeRef) -> Vec<RowKey> {
    let rows = reader.resolver().effective_rows(&SheetRef::Shape(at.clone()), &SectionKey::new("Connection", None));
    rows.map(|rows| rows.into_iter().map(|row| row.key).collect()).unwrap_or_default()
}

/// The number of a row: its `IX`, or what follows `Row_` in the name of a row that the file gave an `ID`.
pub(super) fn number_of(key: &RowKey) -> Option<u32> {
    match key {
        RowKey::Ix(ix) => Some(*ix),
        RowKey::Name(name) => name.strip_prefix("Row_")?.parse().ok(),
    }
}
