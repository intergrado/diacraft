//! What `document.inspect` says of the technical details of BPMN files that a drawing holds: how many elements hold them and how large they are.

use std::collections::HashSet;

use diacraft_doc::{Document, RawElement};
use serde_json::{Value, json};

use super::super::entry::{BESIDE, DETAILS, PART, WAS, ours};
use super::super::holder::{Holder, holders};
use super::super::{Store, conditions, holds};
use super::{Tally, is_declaration, reached};

impl<'a> Tally<'a> {
    /// Adds the details of `entry`, which stands in the elements `around`, the outermost first: their names, values and texts, and no declaration.
    fn details(&mut self, entry: &'a RawElement, around: &[&'a RawElement]) {
        let around: Vec<&RawElement> = around.iter().copied().chain([entry]).collect();
        for part in ours(entry, PART, &around) {
            let around: Vec<&RawElement> = around.iter().copied().chain([part]).collect();
            for name in [WAS, BESIDE] {
                self.add(part.attrs.get(name).map_or(0, str::len));
            }
            if let Some(held) = ours(part, DETAILS, &around).next() {
                for (name, value) in held.attrs.iter().filter(|(name, _)| !is_declaration(name)) {
                    self.add(name.len().saturating_add(value.len()));
                }
                held.children.iter().for_each(|node| self.size(node));
            }
        }
    }
}

/// `bpmn_details` of `document.inspect`: `{holders, bytes}`, `None` when nothing of the drawing holds a detail.
pub(crate) fn answer(doc: &Document) -> Option<Value> {
    let (holding, bytes) = told(doc);
    (holding > 0).then(|| json!({ "holders": holding, "bytes": bytes }))
}

/// How many elements of `doc` hold technical details.
pub(crate) fn count(doc: &Document) -> usize {
    told(doc).0
}

/// How many holders of `doc` hold details, those with the row of a condition among them, and the bytes of the details and of the conditions.
fn told(doc: &Document) -> (usize, usize) {
    let store = Store::of(doc);
    let wanted = holds::details(&store);
    let (mut holding, mut keys) = (HashSet::new(), Vec::new());
    for (holder, key) in holders(doc).filter(|(_, key)| wanted.contains(key)) {
        holding.insert(holder);
        keys.push(key);
    }
    let mut tally = Tally::default();
    for entry in reached(&store, &keys) {
        tally.details(entry, &store.around);
    }
    for page in doc.pages.iter() {
        for (shape, _) in page.shapes.walk().filter(|(shape, _)| !shape.del) {
            if let Some(bytes) = conditions::bytes(&shape.sheet) {
                holding.insert(Holder::Shape { page: page.id, id: shape.id });
                tally.add(bytes);
            }
        }
    }
    let mut masters = HashSet::new();
    for master in doc.masters.iter() {
        for (shape, _) in master.shapes.walk().filter(|(shape, _)| !shape.del) {
            if let Some(bytes) = conditions::bytes(&shape.sheet) {
                masters.insert((master.id, shape.id));
                tally.add(bytes);
            }
        }
    }
    (holding.len().saturating_add(masters.len()), tally.bytes)
}
