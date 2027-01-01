//! The pictures that a frame keeps beside the one it shows, or beside a drawn table. A copy of the shape, and one that an undo brought back, may name another part: a link to the same bytes is no
//! change.

use std::sync::Arc;

use diacraft_doc::{Document, Format, Kept, Passthrough, Placed, RawAttrs, RawElement, RawNode, local_name};
use diacraft_opc::name::lenient_decode;

use super::super::super::meter::Meter;

/// The attribute of a picture's element that links it to its part.
const HREF: &str = "xlink:href";

/// `found`, the markup a shape of the file keeps, with each link of a picture written as `wanted` writes it, where both lead to the same bytes; `None` when no link differs so.
pub(super) fn said_alike(wanted: &Kept, found: &Kept, (drawing, file): (&Document, &Document), meter: &Meter) -> Option<Kept> {
    let links = |kept: &Kept| -> Vec<Option<String>> { images(kept).map(|el| el.attrs.get(HREF).map(str::to_owned)).collect() };
    if !meter.charge(wanted.kept.len().saturating_add(found.kept.len())) || links(wanted) == links(found) {
        return None;
    }
    let mut of_wanted = images(wanted);
    let mut changed = false;
    let nodes: Vec<Placed> = found
        .kept
        .iter()
        .map(|placed| {
            let mut placed = placed.clone();
            if let RawNode::Element(el) = &mut placed.node
                && local_name(&el.name) == "image"
                && let Some(was) = of_wanted.next().and_then(|el| el.attrs.get(HREF))
                && let Some(now) = el.attrs.get(HREF)
                && now != was
                && same_bytes(picture(drawing, was, meter), picture(file, now, meter), meter)
            {
                el.attrs = RawAttrs::from_pairs(el.attrs.iter().map(|(name, value)| (name, if name == HREF { was } else { value })));
                changed = true;
            }
            placed
        })
        .collect();
    changed.then(|| Kept { raw: found.raw.clone(), kept: Passthrough::from_nodes(nodes) })
}

fn images(kept: &Kept) -> impl Iterator<Item = &RawElement> {
    kept.kept.iter().filter_map(|placed| match &placed.node {
        RawNode::Element(el) if local_name(&el.name) == "image" => Some(el),
        _ => None,
    })
}

/// The bytes of the picture of an `.odg` package that `link` names: a part of its own, or one that a shape of `doc` shows, or that stands for one, which `doc` holds with the shape.
fn picture<'a>(doc: &'a Document, link: &str, meter: &Meter) -> Option<&'a Arc<[u8]>> {
    let link = link.strip_prefix("./").unwrap_or(link);
    let decoded = lenient_decode(link);
    if !meter.charge(doc.parts.len()) {
        return None;
    }
    let is_it = |name: &str| name == link || *name == *decoded;
    let part = doc.parts.iter().find(|part| part.format == Format::Odf && is_it(&part.name)).map(|part| &part.bytes);
    part.or_else(|| {
        let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk()).map_while(|(shape, _)| meter.charge(1).then_some(shape));
        let pictures = shapes.filter_map(|shape| shape.foreign.as_ref()?.picture.as_ref());
        pictures.flat_map(|shown| [Some(shown), doc.stand_ins.png(shown)]).flatten().find(|media| is_it(&media.part)).map(|media| &media.bytes)
    })
}

fn same_bytes(a: Option<&Arc<[u8]>>, b: Option<&Arc<[u8]>>, meter: &Meter) -> bool {
    match (a, b) {
        // (A step of the budget for each kilobyte compared.)
        (Some(a), Some(b)) => Arc::ptr_eq(a, b) || meter.charge(a.len() / 1024) && a == b,
        _ => false,
    }
}
