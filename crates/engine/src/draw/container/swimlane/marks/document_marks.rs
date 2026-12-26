//! The marks by which other programs know a drawing that holds a flowchart with lanes (`docs/commands/containers.md`
//!): rows of the document, and entries of its event list. A save in a format that knows them gives a drawing what it lacks.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, DocumentEvent, Lookup, MAX_SHAPE_DEPTH, Owner, RowKey, Shape, ShapeList, ShapeRef, SheetRef};

use crate::draw::Reader;
use crate::draw::container::page::{Work, categories_of};
use crate::stencil::{plain, text_cell};

/// The row that names what a shape is to the containers, and its first word on the frame of a flowchart with lanes.
const CATEGORIES_ROW: &str = "msvShapeCategories";
const FRAME_CATEGORY: &str = "CFF Container";

/// Whether a save writes the two entries of the event list.
const WRITES_EVENTS: bool = true;

/// The add-on the two entries name, and the event cells of the parts. DiaCraft never runs it.
pub(super) const ADD_ON: &str = "CFF14";

/// The two entries: the making (1) and the opening (2) of the document start (action 1) the add-on that knows a flowchart with lanes. DiaCraft runs neither.
const EVENTS: [DocumentEvent; 2] = [
    DocumentEvent { code: 1, action: 1, target: ADD_ON, arguments: "/cmd=1" },
    DocumentEvent { code: 2, action: 1, target: ADD_ON, arguments: "/cmd=2" },
];

/// The search of a drawing's pages for a frame.
struct Search<'a> {
    reader: Reader<'a>,
    work: Work,
    /// The masters that hold a shape with categories.
    masters: HashSet<u32>,
}

impl Search<'_> {
    /// Whether a shape of `list`, the members of the shape at `parent` (the page's own list for an empty path), is a frame, or holds one. `inherits` is whether the shapes stand for members of one of
    /// the masters.
    fn finds(&self, list: &ShapeList, parent: &ShapeRef, inherits: bool) -> bool {
        if parent.path.len() >= MAX_SHAPE_DEPTH {
            return false;
        }
        list.iter().zip(0_u32..).any(|(shape, place)| {
            let inherits = inherits || shape.master.is_some_and(|id| self.masters.contains(&id));
            let asked = inherits || has_categories(shape);
            if shape.del || (!asked && shape.children.is_empty()) {
                return false;
            }
            let at = ShapeRef { owner: parent.owner, path: parent.path.iter().copied().chain([place]).collect() };
            (asked && self.is_a_frame(&at)) || self.finds(&shape.children, &at, inherits)
        })
    }

    /// Whether the shape at `at` is a frame. (A search that has spent its budget finds none.)
    fn is_a_frame(&self, at: &ShapeRef) -> bool {
        let words = categories_of(&self.reader, &self.work, &SheetRef::Shape(at.clone()), CATEGORIES_ROW).unwrap_or_default();
        words.first().is_some_and(|word| word.eq_ignore_ascii_case(FRAME_CATEGORY))
    }
}

/// The drawing with the marks of a document that holds a flowchart with lanes, a pool too. What the document says already stays as it is, so a drawing that has been through this lacks nothing. `None`
/// when no page holds such a flowchart, and when nothing is lacked.
pub(crate) fn complete(doc: &Document) -> Option<Document> {
    if !holds_a_frame(doc) {
        return None;
    }
    let mut out: Option<Document> = None;
    for (name, cell) in rows() {
        let addr = CellAddr::in_row("User", None, RowKey::name(name), "Value");
        if matches!(doc.sheet.lookup(&addr), Lookup::Missing) {
            let next = out.get_or_insert_with(|| doc.clone());
            // (A sheet at the most rows it may hold takes no more: the drawing is then saved without the mark.)
            let _ = Arc::make_mut(&mut next.sheet).set_cell(&addr, cell);
        }
    }
    if WRITES_EVENTS && EVENTS.iter().any(|event| !doc.holds_event(event)) {
        out.get_or_insert_with(|| doc.clone()).add_events(&EVENTS);
    }
    // (A sheet or a list that is full took nothing.)
    out.filter(|next| next.sheet != doc.sheet || next.passthrough != doc.passthrough)
}

fn rows() -> [(&'static str, Cell); 2] {
    [("visFlowchartType", text_cell("CrossFunctional")), ("visV14CFF", plain(1.0))]
}

/// Whether a page holds the frame of a flowchart with lanes, in a group too: a shape whose first category, its own or its master's, is a frame's.
fn holds_a_frame(doc: &Document) -> bool {
    let masters: HashSet<u32> = doc.masters.iter().filter(|m| m.shapes.walk().any(|(shape, _)| has_categories(shape))).map(|m| m.id).collect();
    let search = Search { reader: Reader::new(doc), work: Work::new(), masters };
    doc.pages.iter().any(|page| search.finds(&page.shapes, &ShapeRef { owner: Owner::Page(page.id), path: Vec::new() }, false))
}

/// Whether the shape's own sheet names categories.
fn has_categories(shape: &Shape) -> bool {
    let rows = shape.sheet.sections.iter().find(|section| section.name.as_str() == "User").map(|section| &section.rows);
    rows.is_some_and(|rows| rows.iter().any(|row| row.name.as_deref() == Some(CATEGORIES_ROW)))
}
