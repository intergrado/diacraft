//! The `PublishedPage` rows of the document part's `PublishSettings` name pages by `ID`: a row of a page that went goes with it.

use std::collections::HashSet;

use diacraft_doc::Document;
use diacraft_opc::xml::{El, Node};

use crate::ns::Scope;
use crate::passthrough::{is_blank, read_u32};

/// The pages that the `PublishedPage` rows of the document part's `root` name.
pub(in crate::write) fn published_pages(root: &El, sc: &Scope) -> HashSet<u32> {
    let mut named = HashSet::new();
    for settings in root.elements() {
        let inner = sc.enter(settings);
        if inner.is(settings, "PublishSettings") {
            named.extend(settings.elements().filter_map(|row| published_page(row, &inner)));
        }
    }
    named
}

/// Takes out of the document part's `root` each `PublishedPage` whose page `goes` says is gone, with the white space before it. → whether one went.
pub(in crate::write) fn drop_published_pages(root: &mut El, sc: &Scope, goes: &dyn Fn(u32) -> bool) -> bool {
    let mut dropped = false;
    for node in &mut root.children {
        let Node::El(settings) = node else { continue };
        let inner = sc.enter(settings);
        if !inner.is(settings, "PublishSettings") {
            continue;
        }
        let mut kept: Vec<Node> = Vec::with_capacity(settings.children.len());
        for child in std::mem::take(&mut settings.children) {
            if let Node::El(row) = &child
                && published_page(row, &inner).is_some_and(goes)
            {
                dropped = true;
                if matches!(kept.last(), Some(Node::Text(t)) if is_blank(t)) {
                    kept.pop();
                }
                continue;
            }
            kept.push(child);
        }
        settings.children = kept;
    }
    dropped
}

/// The same for a document part made from the model: after an edit (`edited`), the row of a page the model does not hold goes.
pub(in crate::write) fn drop_unheld_pages(root: &mut El, doc: &Document, edited: bool) {
    if !edited {
        return;
    }
    let pages: HashSet<u32> = doc.pages.iter().map(|p| p.id).collect();
    let sc = Scope::empty().enter(root);
    drop_published_pages(root, &sc, &|id| !pages.contains(&id));
}

/// The page that `row`, a child of the element `sc` is the scope inside, names when it is a `PublishedPage`.
fn published_page(row: &El, sc: &Scope) -> Option<u32> {
    if !sc.enter(row).is(row, "PublishedPage") {
        return None;
    }
    read_u32(row.attr("ID")?).0
}
