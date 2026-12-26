//! The connectors of a page that may be flows of the file: those whose row says a kind, and the plain lines between two elements, which gives one.

use std::collections::HashMap;

use diacraft_bpmn::model::{Condition, LinkKind};
use diacraft_doc::{Page, SheetRef};
use diacraft_sort::SharedSort as _;

use super::left_out::Look;
use super::page_read::PageRead;
use super::things::Things;
use crate::draw::Reader;
use crate::solutions::process::may_join::{FlowKind, Joined, first_allowed};

/// The most `Connect` rows read of a page, as many as its process graph reads.
pub(super) const MAX_CONNECT_ROWS: usize = 200_000;

/// A connector of a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Wire {
    /// The `ID` of its shape.
    pub(super) shape: u32,
    pub(super) kind: LinkKind,
    /// The `ID`s of the shapes that its begin and its end are glued to, `None` for a loose end.
    pub(super) from: Option<u32>,
    pub(super) to: Option<u32>,
    /// Whether it is a plain line, which does not say its kind itself.
    pub(super) is_line: bool,
}

/// The connectors of the page `read`, in drawing order. The first of an `ID` that a hostile page repeats counts.
pub(super) fn wires(reader: &Reader<'_>, read: &PageRead<'_>, things: &Things, look: &Look) -> Vec<Wire> {
    let flows = read.graph.flows.iter().map(|flow| Wire {
        shape: flow.shape,
        kind: flow.kind,
        from: flow.from.map(|end| end.shape),
        to: flow.to.map(|end| end.shape),
        is_line: false,
    });
    let mut wires: Vec<Wire> = flows.chain(lines(reader, read, things, look)).collect();
    wires.shared_sort_by_key(|wire| read.place(wire.shape));
    wires.dedup_by_key(|wire| wire.shape);
    wires
}

/// The plain lines whose two ends are glued to elements that BPMN lets a flow join, each with the kind that a new connector between them gets.
fn lines(reader: &Reader<'_>, read: &PageRead<'_>, things: &Things, look: &Look) -> Vec<Wire> {
    let ends = glued_ends(read.on);
    // What a line between two elements is does not depend on which line it is, so it is asked once for all lines between the two.
    let mut kinds: HashMap<(usize, usize), Option<LinkKind>> = HashMap::new();
    let mut lines = Vec::new();
    for (place, held) in read.shapes.iter().enumerate() {
        let shape = held.shape.id;
        let Some([Some(from), Some(to)]) = ends.get(&shape).copied() else { continue };
        if !look.is_plain(read, place) || read.is_hidden(shape) || !reader.is_one_d(&SheetRef::Shape(held.at.clone())) {
            continue;
        }
        let Some(between) = things.element(read, from).zip(things.element(read, to)) else { continue };
        let kind = *kinds.entry(between).or_insert_with(|| kind_between(read, between));
        lines.extend(kind.map(|kind| Wire { shape, kind, from: Some(from), to: Some(to), is_line: true }));
    }
    lines
}

/// The kind of a new connector from the element `from` to the element `to`, `None` where BPMN lets none join them.
fn kind_between(read: &PageRead<'_>, (from, to): (usize, usize)) -> Option<LinkKind> {
    let kind = first_allowed(&read.graph, Joined::Element(from), Joined::Element(to)).ok()?;
    Some(match kind {
        FlowKind::Sequence => LinkKind::Sequence(Condition::None),
        FlowKind::Message => LinkKind::Message,
        FlowKind::Association(direction) => LinkKind::Association(direction),
    })
}

/// The shapes that the begin and the end of each connector of `page` are glued to. The first row of an end counts.
pub(super) fn glued_ends(page: &Page) -> HashMap<u32, [Option<u32>; 2]> {
    let mut ends: HashMap<u32, [Option<u32>; 2]> = HashMap::new();
    let rows = page.connects.iter().take(MAX_CONNECT_ROWS).inspect(|_| crate::tally::draw::connect_row_read());
    for row in rows.filter(|row| row.is_an_end()) {
        let is_begin = row.from_cell.as_deref().is_some_and(|cell| cell.starts_with("Begin"));
        let [begin, end] = ends.entry(row.from_sheet).or_default();
        (if is_begin { begin } else { end }).get_or_insert(row.to_sheet);
    }
    ends
}
