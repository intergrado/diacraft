//! The `UniqueID`s of the parts of the flowcharts with lanes of a drawing.

use std::collections::{BTreeMap, HashMap};

use diacraft_doc::Document;

use crate::draw::container::page::Page;
use crate::stencil::renewed;

/// The attribute of a shape that names it apart from every other shape, a GUID in braces.
pub(super) const UNIQUE_ID: &str = "UniqueID";

/// The `UniqueID`s of the parts of the flowcharts with lanes of a drawing: a shape keeps the one it holds when no shape before it holds the same, and any other is given one of its own.
pub(super) struct UniqueIds {
    /// The first shape of the drawing, its page and its `ID`, that holds each `UniqueID`.
    held: HashMap<String, (u32, u32)>,
    /// What the new ones are made from beside the shape's page and `ID`: the drawing's creation time and title, so that the same shape of two drawings has two.
    seed: String,
    /// Those made and not taken yet ([`UniqueIds::take_made`]), by the shape's `ID`.
    made: BTreeMap<u32, String>,
}

impl UniqueIds {
    /// Those the shapes of the drawing `doc` hold.
    pub(super) fn of(doc: &Document) -> UniqueIds {
        let mut held = HashMap::new();
        for page in doc.pages.iter() {
            for (shape, _) in page.shapes.walk() {
                if let Some(unique) = shape.raw.get(UNIQUE_ID).filter(|text| !text.trim().is_empty()) {
                    held.entry(key(unique)).or_insert((page.id, shape.id));
                }
            }
        }
        let seed = format!("{}|{}", doc.props.created.as_deref().unwrap_or(""), doc.title);
        UniqueIds { held, seed, made: BTreeMap::new() }
    }

    /// The `UniqueID` of the shape `id` of the page: the one it holds, or one made for it now.
    pub(super) fn of_shape(&mut self, p: &Page<'_>, id: u32) -> String {
        let own = p.shape_ref(id).and_then(|at| p.doc.shape(&at)).and_then(|shape| shape.raw.get(UNIQUE_ID));
        if let Some(own) = own.filter(|own| self.held.get(&key(own)) == Some(&(p.id, id))) {
            return own.to_owned();
        }
        if let Some(made) = self.made.get(&id) {
            return made.clone();
        }
        let seed = format!("{}|{}|{id}", self.seed, p.id);
        // One of as many tries as there are texts to step over, and one more, is free. A text is stepped over for one shape and one try alone, so all the shapes of a drawing try no more than there are
        // shapes and texts.
        let tries = u64::try_from(self.held.len()).unwrap_or(u64::MAX).saturating_add(1);
        let made = (1..=tries).map(|n| renewed(&seed, n)).find(|text| !self.held.contains_key(&key(text))).unwrap_or_else(|| renewed(&seed, 0));
        self.held.insert(key(&made), (p.id, id));
        self.made.insert(id, made.clone());
        made
    }

    /// Makes sure that the shape `id` of the page has a `UniqueID` of its own.
    pub(super) fn ensure(&mut self, p: &Page<'_>, id: u32) {
        self.of_shape(p, id);
    }

    /// Those made for shapes of the page since they were last taken: each shape's `ID` and its `UniqueID`.
    pub(super) fn take_made(&mut self) -> BTreeMap<u32, String> {
        std::mem::take(&mut self.made)
    }
}

/// A `UniqueID` as two are compared: without regard to the case of its letters.
fn key(text: &str) -> String {
    text.trim().to_ascii_uppercase()
}
