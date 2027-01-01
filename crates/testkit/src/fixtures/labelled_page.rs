//! A page of many boxes joined by labelled connectors, as the commands make them.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use serde_json::{Value, json};

use super::blocks::in_blocks;

/// The boxes, and the connectors, that are made by commands: a larger page is copies of so many.
const BLOCK: usize = 50;

/// The boxes in a row of a block.
const ROW: usize = 10;

/// A page of boxes, each joined to the next of its block and the last of a block to the first by a connector of `connector.add` that has a label. **A page of more than [`BLOCK`] boxes is copies
/// of such a block, one above the other.**
pub struct LabelledPage {
    /// The drawing.
    pub doc: Document,
    /// The `ID` of the page.
    pub page: u32,
}

impl LabelledPage {
    /// A page of `count` boxes and as many connectors, `count` being so many whole blocks.
    pub fn of(count: usize) -> LabelledPage {
        assert!(count > 0 && count.is_multiple_of(BLOCK), "{count} is no number of whole blocks of {BLOCK}");
        let doc = in_blocks(&block(), BLOCK, count, is_box);
        let page = doc.pages.get(0).expect("a page");
        assert_eq!((page.shapes.len(), page.connects.len()), (2 * count, 2 * count), "as many connectors as boxes, each glued at both ends");
        let page = page.id;
        LabelledPage { doc, page }
    }

    /// The place on the page of a box in the middle of it: the boxes of a block stand before its connectors.
    pub fn middle(&self) -> u32 {
        let blocks = self.doc.page(self.page).expect("the page").shapes.len() / (2 * BLOCK);
        u32::try_from(blocks / 2 * 2 * BLOCK + BLOCK / 2).expect("a place")
    }
}

/// Whether the shape is a box and no connector.
fn is_box(shape: &Shape) -> bool {
    shape.sheet.cell("BeginX").is_none()
}

/// [`BLOCK`] boxes with the connectors between them, made by the commands a person uses.
fn block() -> Document {
    let mut session = Session::isolated();
    session.execute("file.new", &json!({})).expect("a drawing");
    let mut run = |command: &str, params: Value| session.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    let boxes: Vec<Value> = (0..BLOCK)
        .map(|at| {
            let (x, y) = (1.0 + 2.0 * (at % ROW) as f64, 1.0 + 1.5 * (at / ROW) as f64);
            run("shape.drop", json!({"page": 1, "master": "rectangle", "x": x, "y": y}))["id"].clone()
        })
        .collect();
    for (at, from) in boxes.iter().enumerate() {
        let to = &boxes[(at + 1) % BLOCK];
        let id = run("connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": to}}))["id"].clone();
        run("shape.set_text", json!({"id": id, "text": format!("Label {at}")}));
    }
    session.document().expect("the drawing").clone()
}
