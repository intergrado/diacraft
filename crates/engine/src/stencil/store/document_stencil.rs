//! The Document Stencil: the drawing's own masters read as a stencil, and which shapes use them.
//!
//! The stencil lists the masters of the drawing in the drawing's order. A hidden master is left out, and so is a master that is a fill pattern, a line pattern or a line end,
//! whether a cell uses it or not. Its id is [`ID`]: no built-in or bundled stencil takes it, and a stencil file is `file-n`.
//!
//! The listing is made from the document it is given, so it follows every drop, undo and master command at once. A master is in use when a shape of a page or of
//! another master is its instance, or when a `USE` names it in a cell of a shape, a style, a page, another master or the document's own sheet (a pattern, a line end, a colour set, a data
//! graphic, in any letter case and inside any formula); [`Uses`] counts the users in one walk of the drawing, bounded by [`MAX_SCANNED_SHAPES`].

mod use_kind;
mod uses;

use diacraft_doc::{Document, Master, Sheet};
use diacraft_vsdx::{MasterNames, sheet_use_names};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::draw::data_graphic::{definition, style_master};
use crate::stencil::{MAX_LISTED_MASTERS, MasterEntry, ModelCost, OpenedStencil};
use crate::theme;

pub(crate) use use_kind::Use;
pub(crate) use uses::{MAX_SCANNED_SHAPES, Uses};

/// The id of the Document Stencil in `stencil.list` and in every command that takes a stencil.
pub(crate) const ID: &str = "document";

/// The Document Stencil's title.
pub(crate) const TITLE: &str = "Document Stencil";

/// The most top-level shapes of one master that [`is_own_use_master`] asks about: a style master, a data graphic definition and a set of colors each hold one shape.
const MOST_SHAPES_ASKED: usize = 16;

/// How the cells of one sheet call a master by `USE`.
#[derive(Clone, Copy, Default)]
struct Called {
    /// By its `Name`, which is not its universal name.
    by_name: bool,
}

/// What one walk of a drawing knows: the names a `USE` can call a master by, and which masters are data graphic definitions.
struct Walk {
    known: MasterNames,
    definitions: HashSet<u32>,
    walked: usize,
}

impl Walk {
    fn of(doc: &Document) -> Walk {
        let definitions = doc.masters.iter().filter(|m| definition::is_definition(m)).map(|m| m.id).collect();
        Walk { known: MasterNames::of(doc.masters.iter()), definitions, walked: 0 }
    }

    /// The masters the cells of `sheet` name by `USE`, each once with how the name calls it: not `own`, the master the sheet is part of.
    fn named_by(&self, sheet: &Sheet, own: Option<u32>) -> BTreeMap<u32, Called> {
        let mut called = BTreeSet::new();
        sheet_use_names(sheet, &mut called);
        let mut found: BTreeMap<u32, Called> = BTreeMap::new();
        for name in &called {
            let Some(master) = self.known.find(name).filter(|m| Some(m.id) != own) else { continue };
            let universal = master.name_u.as_deref().is_some_and(|u| u == name.as_str() || u.to_lowercase() == name.to_lowercase());
            let by_name = !universal && master.name.as_deref().is_some_and(|local| local.to_lowercase() == name.to_lowercase());
            found.entry(master.id).or_default().by_name |= by_name;
        }
        found
    }
}

/// The drawing's masters as a stencil, made now. Nothing is kept: the stencil holds the document and the entries of its masters, and goes when the caller is done.
pub(crate) fn opened(doc: &Document) -> OpenedStencil {
    OpenedStencil::new(ID.to_owned(), TITLE.to_owned(), None, 0, ModelCost::default(), doc.clone())
}

/// The Document Stencil of `doc`, for a window to draw its masters and drop them from.
pub fn stencil_of(doc: &Document) -> OpenedStencil {
    opened(doc)
}

/// Whether `master` is one DiaCraft keeps for its own use: the style master of a data graphic's item, the definition of a data graphic, or a set of colors. Drawing Explorer leaves it out,
/// while a hidden master of the drawing is listed. The check asks about no more than [`MOST_SHAPES_ASKED`] top-level shapes of the master and reads no page.
pub fn is_own_use_master(master: &Master) -> bool {
    if master.shapes.len() <= MOST_SHAPES_ASKED && (style_master::is_style_master(master) || definition::is_definition(master)) {
        return true;
    }
    theme::is_set_master(master)
}

/// What `stencil.list {document: true}` adds: `{id, name, builtin, document, editable, masters, masters_total}`, the masters as a stencil file's are listed. Hidden masters, patterns and line
/// ends are left out.
pub(crate) fn listing(doc: &Document) -> Value {
    let stencil = opened(doc);
    let listed: Vec<&MasterEntry> = stencil.entries().iter().filter(|e| !e.hidden && e.pattern.is_none()).collect();
    let masters: Vec<Value> = listed.iter().take(MAX_LISTED_MASTERS).map(|e| e.to_json()).collect();
    json!({ "id": ID, "name": TITLE, "builtin": false, "document": true, "editable": true, "masters": masters, "masters_total": listed.len() })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/store/document_stencil/tests.rs"]
mod tests;
