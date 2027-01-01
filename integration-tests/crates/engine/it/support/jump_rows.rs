//! What the tests of an import ask about the line jumps of a drawing: the page's code, and whether a connector's path holds a jump.

use diacraft_doc::{Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::run;

/// The first page's `LineJumpCode` as `page.routing` answers it.
pub(crate) fn jump_code(s: &mut Session) -> u64 {
    run(s, "page.routing", json!({}))["line_jumps"]["code"].as_u64().expect("a code")
}

/// Where along the page the jumps of the first page's connectors are: for each arc row of a connector that lies level, the page `x` of its end.
pub(crate) fn jump_places(doc: &Document) -> Vec<f64> {
    let page = doc.first_foreground_page().expect("a page");
    let mut places = Vec::new();
    for shape in page.shapes.iter().filter(|shape| shape.sheet.cell("BeginX").is_some()) {
        let begin = shape.sheet.cell("BeginX").and_then(|cell| cell.value.as_ref()?.number()).expect("a begin");
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page.id), shape.id).expect("on the page"));
        let rows = Resolver::new(doc).effective_rows(&sheet, &SectionKey::new("Geometry", Some(0))).expect("a path");
        for row in rows.iter().filter(|row| row.row_type.as_deref() == Some("ArcTo")) {
            let x = row.cells.iter().find(|(name, _)| name.as_str() == "X").and_then(|(_, found)| found.value.cell?.value.as_ref()?.number());
            places.push(begin + x.expect("an x"));
        }
    }
    places
}

/// How many connectors the first page holds, and how many of them have an arc row in their path: a jump.
pub(crate) fn connectors_and_jumps(doc: &Document) -> (usize, usize) {
    let page = doc.first_foreground_page().expect("a page");
    let (mut connectors, mut jumps) = (0, 0);
    for shape in page.shapes.iter().filter(|shape| shape.sheet.cell("BeginX").is_some()) {
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page.id), shape.id).expect("on the page"));
        let rows = Resolver::new(doc).effective_rows(&sheet, &SectionKey::new("Geometry", Some(0))).expect("a path");
        connectors += 1;
        jumps += usize::from(rows.iter().any(|row| row.row_type.as_deref() == Some("ArcTo")));
    }
    (connectors, jumps)
}
