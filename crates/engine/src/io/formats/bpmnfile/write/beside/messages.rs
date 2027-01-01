//! Which message of a page is the envelope of which message flow: one that is glued by its pin to the flow's own point, the first in drawing order, and no end of a connector
//! itself. Any other message has a shape of its own.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use diacraft_bpmn::write::model::Key;
use diacraft_doc::Page;
use diacraft_doc::formula_glue::derive_page_within;

use super::super::flows::{End, Flows};
use super::super::page_read::PageRead;
use super::super::wires::MAX_CONNECT_ROWS;
use super::artifacts::Leader;
use crate::draw::Reader;
use crate::draw::flow_point::OWN_POINT;
use crate::solutions::process::graph::ElementKind;

/// `ToPart` of the own point of a flow: that of its first connection point.
const OWN_POINT_PART: u32 = 100_u32.saturating_add(OWN_POINT);

/// The message on each message flow of the page `read` that has one, by the flow's place among the connectors of the page.
pub(super) fn envelopes(reader: &Reader<'_>, read: &PageRead<'_>, flows: &Flows<'_, '_>, leaders: &[Leader]) -> HashMap<usize, Key> {
    let is_message = |kind: ElementKind| kind == ElementKind::Message;
    if !read.graph.elements.iter().any(|element| is_message(element.kind)) {
        return HashMap::new();
    }
    // An association can end on nothing but what is drawn, so a message that is such an end keeps its shape.
    let ends = flows.made().flat_map(|(_, flow)| [flow.from, flow.to]).chain(leaders.iter().map(|leader| leader.to));
    let joined: HashSet<usize> = ends.filter_map(|end| if let End::Element(at) = end { Some(at) } else { None }).collect();
    let pins = pins(reader, read.on);
    let mut envelopes = HashMap::new();
    for (at, element) in read.graph.elements.iter().enumerate() {
        if !is_message(element.kind) || joined.contains(&at) || read.stands.element(at).is_none() {
            continue;
        }
        let Some(flow) = pins.get(&element.shape).and_then(|flow| flows.message_flow(*flow)) else { continue };
        if let (Entry::Vacant(free), Some(key)) = (envelopes.entry(flow), flows.key(End::Element(at))) {
            free.insert(key);
        }
    }
    envelopes
}

/// What the pin of each shape of `page` is glued to, for those glued to the point that is a flow's own. A record of the page says it, and where there is none the formulas of the pin do as they
/// are now: what was worked out from them when the file was opened may be old. The first record of a pin counts.
fn pins(reader: &Reader<'_>, page: &Page) -> HashMap<u32, u32> {
    let formulas = derive_page_within(reader.resolver(), page, MAX_CONNECT_ROWS);
    let records = page.connects.iter().take(MAX_CONNECT_ROWS).filter(|row| !row.derived).chain(&formulas);
    let mut pins: HashMap<u32, Option<u32>> = HashMap::new();
    for row in records.filter(|row| row.from_cell.as_deref() == Some("PinX")) {
        pins.entry(row.from_sheet).or_insert_with(|| (row.to_part == Some(OWN_POINT_PART)).then_some(row.to_sheet));
    }
    pins.into_iter().filter_map(|(shape, to)| Some((shape, to?))).collect()
}
