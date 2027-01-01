//! The ids that the elements of a part hold, and what refers to a shape by one of them beside the connectors.

use super::{DIACRAFT_URI, DRAW_URI, Scanner, keep};
use crate::ext::odf14::is_standards_namespace;
use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::splice::attrs::as_read;

/// The namespace of an animation's `smil:targetElement`.
const SMIL_URI: &str = "urn:oasis:names:tc:opendocument:xmlns:smil-compatible:1.0";
/// The namespace of a link's `xlink:href`.
const XLINK_URI: &str = "http://www.w3.org/1999/xlink";

/// An attribute that holds one of the ids the scan was asked about ([`super::Ask::refs_to`]) and may mean the shape of it. The ends of the connectors are none of these: a save reads them on their tags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct IdRef {
    /// Where the start tag that holds the attribute is.
    pub at: usize,
    pub id: String,
    /// The standard says that the attribute names a shape of its page. Nothing says so of an attribute of another program, or what a link into the drawing leads to.
    pub known: bool,
}

/// Notes the largest number among the ids (`xml:id`, `draw:id`) of the form `id` and digits on the tag being scanned.
pub(super) fn note_ids(sc: &mut Scanner<'_>) {
    let mut best = sc.scan.max_id;
    for a in &sc.spans {
        let Some(name) = sc.bytes.get(a.name.0..a.name.1).and_then(|n| std::str::from_utf8(n).ok()) else { continue };
        if !name.ends_with(":id") {
            continue;
        }
        let (ns, local) = sc.ns_of(name, true);
        if local != "id" || !matches!(ns, Ns::Xml | Ns::Draw) {
            continue;
        }
        let value = sc.bytes.get(a.value.0..a.value.1).and_then(|v| std::str::from_utf8(v).ok()).unwrap_or_default();
        if let Some(n) = value
            .strip_prefix("id")
            .filter(|d| !d.is_empty() && d.len() <= 18 && d.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|d| d.parse::<u64>().ok())
        {
            best = best.max(n);
        }
    }
    sc.scan.max_id = best;
}

/// Notes the attributes of the tag that starts at `at` which refer to one of the ids asked about. (The URIs are had where the scan is asked for the holder's bindings, [`super::Ask::holder`].)
pub(super) fn note_refs(sc: &mut Scanner<'_>, at: usize) -> Result<(), WriteError> {
    for i in 0..sc.spans.len() {
        let Some(a) = sc.spans.get(i).copied() else { break };
        let Some(name) = sc.bytes.get(a.name.0..a.name.1).and_then(|n| std::str::from_utf8(n).ok()) else { continue };
        let (prefix, local) = name.split_once(':').unwrap_or(("", name));
        if matches!(prefix, "xml" | "xmlns") || name == "xmlns" {
            continue;
        }
        let value = as_read(sc.bytes.get(a.value.0..a.value.1).unwrap_or_default());
        let led_to = value.rsplit_once('#').map(|(_, id)| id).filter(|id| sc.ask.refs_to.contains(*id));
        let named = sc.ask.refs_to.contains(&value);
        if !named && led_to.is_none() {
            continue;
        }
        // (An attribute with no prefix is in no namespace, whatever the default is.)
        let bound = sc.bound.get(prefix).and_then(|stack| stack.last()).filter(|_| !prefix.is_empty());
        let uri = bound.and_then(|binding| sc.uris.get(binding.uri as usize)).map_or("", String::as_str);
        let known = if named { names_a_shape(uri, local) } else { leads_into_the_drawing(uri).then_some(false) };
        if let Some(known) = known {
            let id = led_to.filter(|_| !named).map_or_else(|| value.clone(), str::to_owned);
            keep(&mut sc.scan.id_refs, IdRef { at, id, known }, "memory for the references to the ids of a part")?;
        }
    }
    Ok(())
}

/// Whether the attribute `local` of the namespace `uri`, whose value is an id, names the shape of it: `Some(true)` for the ones the standard says so of (an effect or an animation of a shape, the shape of a
/// caption), `None` for every other attribute of the standard's and for DiaCraft's own, which names a shape by its number, and `Some(false)` for an attribute that nothing says the meaning of.
fn names_a_shape(uri: &str, local: &str) -> Option<bool> {
    match (uri, local) {
        (DRAW_URI, "shape-id" | "caption-id") | (SMIL_URI, "targetElement") => Some(true),
        _ if uri == DIACRAFT_URI || is_standards_namespace(uri) => None,
        _ => Some(false),
    }
}

/// Whether an attribute of the namespace `uri` that ends in `#` and an id is a link: one of `xlink`, or of another program. (A colour of the standard's is written so too.)
fn leads_into_the_drawing(uri: &str) -> bool {
    uri == XLINK_URI || !(uri == DIACRAFT_URI || is_standards_namespace(uri))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/markup/scan/ids/tests.rs"]
mod tests;
