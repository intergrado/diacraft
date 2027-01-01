//! The formulas of listed sheets made to follow a renamed shape, with the drawing's page names read once.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Owner, ShapeRef, Sheet};

use super::level::Level;
use super::{PageNames, sheet_rewritten};
use crate::draw::{Problem, page_mut, shape_mut};

/// A sheet that may name a shape by its name: the document's, a style (by its place in the list), a page's own or a shape's (by its page and path).
pub(in crate::draw) enum Reader {
    Document,
    Style(usize),
    Page(u32),
    Shape(u32, Vec<u32>),
}

/// How a renamed shape stood in its level, as a formula read it, before the rename.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::draw) struct Standing {
    /// Its old name alone reached it: no shape before it in the level held the name.
    pub(in crate::draw) alone: bool,
    /// Another shape holds `<old name>.<ID>` as its whole name.
    pub(in crate::draw) whole_held: bool,
    /// It has no name of its own, and `<master's stem>.<ID>` reached it.
    pub(in crate::draw) instance: bool,
}

/// What the renames of one edit share to follow them: the page names a formula's `Pages[..]` finds.
pub(in crate::draw) struct ListedSheets {
    names: PageNames,
}

impl ListedSheets {
    pub(in crate::draw) fn of(doc: &Document) -> ListedSheets {
        ListedSheets { names: PageNames::of(doc) }
    }

    /// Rewrites, among the sheets `readers` lists, the formulas that name a shape of `level`, the level whose parent is at `parent` on page `page`.
    pub(super) fn follow(&self, doc: &mut Document, page: u32, parent: &[u32], level: &Level, readers: &[&Reader]) -> Result<(), Problem> {
        let none = HashMap::new();
        // Only a shape of the top level is named through its page.
        let top = parent.is_empty().then_some(level);
        for &reader in readers {
            let next = |sheet: &Arc<Sheet>, peers: Option<&Level>| sheet_rewritten(sheet, page, &none, &self.names, peers, top);
            match reader {
                Reader::Document => {
                    if let Some(sheet) = next(&doc.sheet, None) {
                        doc.sheet = sheet;
                    }
                }
                Reader::Style(at) => {
                    let held = doc.styles.get(*at).ok_or_else(|| Problem::failed("a style went away"))?;
                    if let Some(sheet) = next(&held.sheet, None) {
                        let style = doc.styles.get_mut(*at).ok_or_else(|| Problem::failed("a style went away"))?;
                        Arc::make_mut(style).sheet = sheet;
                    }
                }
                Reader::Page(on) => {
                    let held = doc.page(*on).ok_or_else(|| Problem::failed("a page went away"))?;
                    if let Some(sheet) = next(&held.sheet, None) {
                        page_mut(doc, *on).ok_or_else(|| Problem::failed("a page went away"))?.sheet = sheet;
                    }
                }
                Reader::Shape(on, path) => {
                    let at = ShapeRef { owner: Owner::Page(*on), path: path.clone() };
                    let held = doc.shape(&at).ok_or_else(|| Problem::failed("a shape went away"))?;
                    // A name is looked for among the peers of the shape whose formula it is: the level of its parent.
                    let peers = (*on == page && path.split_last().is_some_and(|(_, up)| up == parent)).then_some(level);
                    if let Some(sheet) = next(&held.sheet, peers) {
                        shape_mut(doc, *on, path).ok_or_else(|| Problem::failed("a shape went away"))?.sheet = sheet;
                    }
                }
            }
        }
        Ok(())
    }
}
