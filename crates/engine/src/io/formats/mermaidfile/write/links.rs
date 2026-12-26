//! The connectors of a page: where their ends are glued, and what line and marks each has.

use std::collections::HashMap;

use diacraft_doc::{Connect, SheetRef};
use diacraft_mermaid::{Mark, Stroke};

use crate::draw::Reader;

/// The line of a link.
pub(super) struct Line {
    pub(super) stroke: Stroke,
    pub(super) begin: Option<Mark>,
    pub(super) end: Option<Mark>,
    /// The mark at the begin is another than the one at the end, and a link has one: it is not written.
    pub(super) is_begin_dropped: bool,
}

/// The shapes that the begin and the end of a connector are glued to.
pub(super) type Ends = [Option<u32>; 2];

/// The ends of each connector that the `Connect` rows of a page glue.
pub(super) fn glued<'a>(connects: impl Iterator<Item = &'a Connect>) -> HashMap<u32, Ends> {
    let mut out: HashMap<u32, Ends> = HashMap::new();
    for connect in connects.filter(|connect| connect.is_an_end()) {
        let at = usize::from(connect.from_cell.as_deref().is_some_and(|cell| cell.starts_with("End")));
        if let Some(end) = out.entry(connect.from_sheet).or_default().get_mut(at) {
            end.get_or_insert(connect.to_sheet);
        }
    }
    out
}

/// The line and the marks of the connector whose sheet is `sheet`. `LineWeight` is in paper inches.
pub(super) fn line_of(reader: &Reader<'_>, sheet: &SheetRef) -> Line {
    let pattern = reader.number(sheet, "LinePattern");
    let (begin, end) = (mark(reader.number(sheet, "BeginArrow")), mark(reader.number(sheet, "EndArrow")));
    let stroke = if pattern == 0.0 && begin.is_none() && end.is_none() {
        Stroke::Invisible
    } else if pattern > 1.0 {
        Stroke::Dotted
    } else if reader.number(sheet, "LineWeight") * 72.0 >= 2.25 - 1e-6 {
        Stroke::Thick
    } else {
        Stroke::Normal
    };
    let is_begin_dropped = begin.is_some() && end.is_some() && begin != end;
    Line { stroke, begin: begin.filter(|_| !is_begin_dropped), end, is_begin_dropped }
}

/// The mark of a line end by its number: 0 is none; 10, 20, 41 and 42 are a circle; 9 and 23 a cross; every other one a point.
fn mark(number: f64) -> Option<Mark> {
    if number <= 0.0 {
        None
    } else if [10.0, 20.0, 41.0, 42.0].contains(&number) {
        Some(Mark::Circle)
    } else if [9.0, 23.0].contains(&number) {
        Some(Mark::Cross)
    } else {
        Some(Mark::Point)
    }
}
