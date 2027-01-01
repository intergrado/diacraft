//! What Paste as Hyperlink makes: one link to one address, on each of the shapes named or on the page itself. No shape is made.

use std::collections::HashMap;

use diacraft_doc::{CellAddr, Document, SheetRef};

use super::gain::Gain;
use super::{Holder, LinkSpec, MAX_LINKS, MAX_TEXT_CHARS, add_links, check_added, is_hidden, read_sheet_links};
use crate::draw::layers::{self, Layer};
use crate::draw::protect::{self, Passed, Why, name_of};
use crate::draw::settle::settle_cells;
use crate::draw::{Named, Problem, require_page, write_cells};

/// Where a pasted link went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PastedLink {
    /// On the page itself, as the row named.
    Page { row: String },
    /// On each of `linked`, after the links it has. `passed` are the shapes on a locked layer, which get none.
    Shapes { linked: Vec<u32>, passed: Vec<Passed> },
}

/// Why a link cannot hold `address`, in words for a person: it is longer than [`MAX_TEXT_CHARS`] characters, or a character of it is a control character or an invisible mark, a line
/// break among them, which would make it read as another address. A path is taken as the system gives it, and nothing is taken out of it.
pub fn address_fault(address: &str) -> Option<String> {
    if address.chars().nth(MAX_TEXT_CHARS).is_some() {
        return Some(format!(crate::said!("the address is longer than {most} characters, and a link cannot hold it"), most = MAX_TEXT_CHARS));
    }
    let hidden = address.chars().any(is_hidden);
    hidden.then(|| crate::said!("the address holds a line break, a control character or an invisible mark, and a link cannot hold it").to_owned())
}

/// Puts the link `spec` on each of the shapes `ids` of page `page`, or on the page itself when there are none. A shape on a locked layer is passed over. Refused, with the document as it was, for a link [`add_links`] refuses, for a page that holds [`MAX_LINKS`] links, and when every shape is passed over.
pub(crate) fn paste_link(doc: &mut Document, page: u32, ids: &[u32], spec: LinkSpec) -> Result<PastedLink, Problem> {
    if let Some(why) = spec.address.as_deref().and_then(address_fault) {
        return Err(Problem::bad(why));
    }
    let specs = [spec];
    if ids.is_empty() {
        return paste_on_page(doc, page, &specs).map(|row| PastedLink::Page { row });
    }
    let (free, passed) = split_locked(doc, page, ids)?;
    if free.is_empty() {
        return Err(protect::refusal(&passed, "changed"));
    }
    let linked = add_links(doc, page, &free, &specs)?.linked;
    Ok(PastedLink::Shapes { linked, passed })
}

/// Adds the one link of `specs` to the page's own links, and gives the name of its row.
fn paste_on_page(doc: &mut Document, page: u32, specs: &[LinkSpec; 1]) -> Result<String, Problem> {
    check_added(specs, 1)?;
    require_page(doc, page)?;
    let sheet = SheetRef::Page(page);
    let current = read_sheet_links(doc, &sheet)?;
    if current.len() >= MAX_LINKS {
        return Err(Holder::Page.holds_at_most());
    }
    let gain = Gain::of(doc, sheet, &current, 1);
    let mut writes = Vec::new();
    gain.writes(doc, specs, false, &mut writes);
    let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
    write_cells(doc, writes)?;
    settle_cells(doc, page, changed)?;
    gain.names.into_iter().next().ok_or_else(|| Holder::Page.went_away())
}

/// The shapes `ids`, each once, split into those a link may be put on and those on a locked layer, each with why. No cell of the `Protection` section bars a link.
fn split_locked(doc: &Document, page: u32, ids: &[u32]) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    let ids = crate::draw::scan::distinct(ids);
    let named = Named::of(doc, page, ids.iter().copied())?;
    let on_layers: HashMap<u32, Layer> = layers::locked_of(doc, page, &ids, usize::MAX)?.into_iter().collect();
    let (mut free, mut passed) = (Vec::with_capacity(ids.len()), Vec::new());
    for id in ids {
        let at = named.require(id)?;
        match on_layers.get(&id) {
            Some(layer) => {
                passed.push(Passed { id, name: name_of(doc, &at, id), why: Why::OnLockedLayer { layer: crate::text::shown(&layer.name, 64) } })
            }
            None => free.push(id),
        }
    }
    Ok((free, passed))
}
