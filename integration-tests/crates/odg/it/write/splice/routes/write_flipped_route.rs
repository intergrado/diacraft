//! A connector along its ends whose own cells flip it is written with its path on the side it is drawn, and its rows and flips come back.

use std::sync::Arc;

use diacraft_doc::{CellName, Row, Section, Shape};

use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{custom, num_of, open, open_bytes, part, real};
use crate::write::shapes::write_new::{PAGE_HEIGHT_CM, cell, connector, push_shape};

/// A connector from (4, `y`) to (10, `y`) cm, 10 cm below the page's top, with one bend 0.5 cm beside its line in its own frame and FlipY 1.
fn bent_connector(id: u32) -> Shape {
    let y = PAGE_HEIGHT_CM - 10.0;
    let mut shape = connector(id, (4.0, y, 10.0, y));
    shape.name = Some(Arc::from("Flipped"));
    shape.name_u = Some(Arc::from("Flipped"));
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("FlipY"), cell(None, 1.0, None));
    let length = cm(6.0);
    let offset = cm(0.5);
    let route = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0)).expect("a route");
    let row = |kind: &str, ix: u32, x: f64, y: f64| {
        let mut row = Row { row_type: Some(Arc::from(kind)), ix: Some(ix), ..Row::default() };
        row.cells.insert(CellName::new("X"), cell(None, x, Some("IN")));
        row.cells.insert(CellName::new("Y"), cell(None, y, Some("IN")));
        Arc::new(row)
    };
    let rows = vec![row("MoveTo", 1, 0.0, 0.0), row("LineTo", 2, length / 2.0, offset), row("LineTo", 3, length, 0.0)];
    Arc::make_mut(route).rows = rows.into();
    shape
}

/// The `Geometry` sections of `shape`.
fn geometry_sections(shape: &Shape) -> Vec<Arc<Section>> {
    shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect()
}

/// The `svg:d` of the shape `name` in `content`.
fn svg_d_of(content: &str, name: &str) -> String {
    let at = content.find(&format!("draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no shape {name}: {content}"));
    let start = content[..at].rfind('<').unwrap();
    let end = at + content[at..].find('>').unwrap();
    let tag = content.get(start..=end).unwrap_or_else(|| panic!("the start tag of {name}"));
    let key = "svg:d=\"";
    let from = tag.find(key).unwrap_or_else(|| panic!("no path: {tag}")) + key.len();
    tag[from..].split('"').next().unwrap_or_else(|| panic!("an open path: {tag}")).to_owned()
}

/// A connector with one bend and FlipY 1 has its path's bend on the side DiaCraft draws it, its Geometry rows and two flips come back, and a second save writes the same bytes.
#[test]
fn a_connector_along_its_ends_with_a_flip_writes_its_bend_on_the_side_it_is_drawn_and_keeps_its_rows() {
    let opened = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = opened.index.next_id(0).unwrap();
    let mut doc = opened.doc.clone();
    let shape = bent_connector(id);
    let rows = geometry_sections(&shape);
    let flips = ["FlipX", "FlipY"].map(|name| num_of(&shape, name));
    push_shape(&mut doc, shape);
    let saved = real(&doc, &opened.bytes, &opened.index).unwrap_or_else(|e| panic!("{e}"));
    assert!(saved.notes.is_empty(), "{:?}", saved.notes);
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(
        svg_d_of(&content, "Flipped"),
        "M 4000 10000 l 3000 500 l 3000 -500",
        "the bend is below the line, where the connector's FlipY puts it: {content}"
    );
    let back = open_bytes(saved.bytes.clone());
    let read = back
        .doc
        .pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .find(|s| s.name.as_deref() == Some("Flipped"))
        .unwrap_or_else(|| panic!("the connector"))
        .clone();
    assert_eq!(geometry_sections(&read), rows, "the drawing keeps the Geometry rows");
    assert_eq!(["FlipX", "FlipY"].map(|name| num_of(&read, name)), flips, "and the two flips");
    assert_eq!(num_of(&read, "FlipY"), 1.0, "the flip is kept");
    let second = real(&back.doc, &back.bytes, &back.index).unwrap_or_else(|e| panic!("{e}"));
    assert!(!second.edited && second.notes.is_empty(), "{:?}", second.notes);
    assert_eq!(second.bytes, saved.bytes, "a second save writes the same bytes");
}
