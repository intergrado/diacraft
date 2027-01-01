use std::sync::Arc;

use diacraft_doc::{Cell, Shape, ShapeList, Value};

use super::super::super::page_mut;
use super::*;

fn put(shape: &mut Shape, name: &str, cell: Cell) {
    Arc::make_mut(&mut shape.sheet).cells.put(name, cell);
}

fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&n.to_string()))
}

fn formula(source: &str) -> Cell {
    Cell::with_formula(source, Some(Value::from_text("1")))
}

/// A connector with the `ID` `id`.
fn connector(id: u32) -> Shape {
    let mut shape = Shape::new(id);
    for (name, value) in [("BeginX", 1.0), ("BeginY", 1.0), ("EndX", 4.0), ("EndY", 1.0)] {
        put(&mut shape, name, number(value));
    }
    shape
}

/// A shape with the pins `x` and `y`.
fn pinned(id: u32, x: &str, y: &str) -> Shape {
    let mut shape = Shape::new(id);
    put(&mut shape, "PinX", formula(x));
    put(&mut shape, "PinY", formula(y));
    shape
}

fn along(connector: u32, share: &str, left: &str) -> (String, String) {
    let call = format!("PAR(POINTALONGPATH(Sheet.{connector}!Geometry1.Path,{share},{left}))");
    (format!("PNTX({call})"), format!("PNTY({call})"))
}

fn label(id: u32, connector: u32) -> Shape {
    let (x, y) = along(connector, "0.5", "0.1");
    pinned(id, &x, &y)
}

fn page_of(shapes: Vec<Shape>) -> Document {
    let mut doc = Document::new_blank();
    page_mut(&mut doc, 1).unwrap().shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc
}

#[test]
fn a_delete_of_no_connector_passes_over_no_list() {
    let doc = page_of((1..=5_000).map(Shape::new).collect());
    crate::tally::draw::reset();
    let found = labels_of(&doc, 1, &[vec![0], vec![1]], &BTreeSet::from([1, 2]), &BTreeSet::new()).unwrap();
    assert!(found.going.is_empty() && found.staying.is_empty());
    assert_eq!(crate::tally::draw::labels_looked(), 0, "no list is passed over");
    assert_eq!(crate::tally::draw::nodes_walked(), 0, "and the page is not walked");
}

#[test]
fn two_thousand_labels_of_one_connector_are_found_in_one_pass() {
    let shapes = std::iter::once(connector(1)).chain((2..=2_001).map(|id| label(id, 1))).collect();
    let doc = page_of(shapes);
    crate::tally::draw::reset();
    let found = labels_of(&doc, 1, &[vec![0]], &BTreeSet::from([1]), &BTreeSet::new()).unwrap();
    assert_eq!(found.going.len(), 2_000);
    assert_eq!(crate::tally::draw::labels_looked(), 2_001, "each shape of the list once");
}

#[test]
fn more_labels_than_follow_one_edit_are_refused_in_words() {
    let most = u32::try_from(MAX_FOLLOWING).unwrap();
    let shapes = std::iter::once(connector(1)).chain((2..=most + 2).map(|id| label(id, 1))).collect();
    let doc = page_of(shapes);
    let refused = labels_of(&doc, 1, &[vec![0]], &BTreeSet::from([1]), &BTreeSet::new()).unwrap_err().message;
    assert_eq!(refused, format!("more than {MAX_FOLLOWING} labels would go with the connectors"));
}

#[test]
fn a_shape_is_tied_when_both_pins_say_one_connector_and_one_place() {
    let (x, y) = along(7, "0.25", "-0.1");
    assert_eq!(tie_of(&pinned(2, &x, &y)), Some(7));
    assert_eq!(tie_of(&pinned(2, &format!("{x}+0.5"), &format!("{y}-0.25"))), Some(7), "a number added");
    let added = pins_of(&pinned(2, &format!("{x}+0.5"), &format!("{y}-0.25"))).unwrap();
    assert_eq!((added.0.added, added.1.added, added.0.share, added.0.left), (0.5, -0.25, 0.25, -0.1));
    assert_eq!(tie_of(&pinned(2, &x.to_ascii_lowercase(), &y.to_ascii_lowercase())), Some(7), "in any case");
    let (ox, oy) = along(8, "0.25", "-0.1");
    assert_eq!(tie_of(&pinned(2, &x, &oy)), None, "two connectors");
    assert_eq!(tie_of(&pinned(2, &ox, &y)), None);
    let (sx, _) = along(7, "0.5", "-0.1");
    assert_eq!(tie_of(&pinned(2, &sx, &y)), None, "two places");
    assert_eq!(tie_of(&pinned(2, &x, "4")), None, "one pin of its own");
    assert_eq!(tie_of(&pinned(2, &y, &x)), None, "the pins the wrong way round");
    assert_eq!(tie_of(&pinned(2, "PNTX(PAR(POINTALONGPATH(Geometry1.Path,0.5)))", &y)), None, "its own path");
    let long = format!("{x}+{}", "1".repeat(3_000));
    assert_eq!(tie_of(&pinned(2, &long, &y)), None, "a formula past the longest read");
    assert_eq!(tie_of(&Shape::new(2)), None, "no pin");
}

/// The two pins of the text of an arrow, as the reader of an Excalidraw file writes them.
fn arrow_text(connector: u32, share: &str, step: &str) -> (String, String) {
    let path = format!("POINTALONGPATH(Sheet.{connector}!Geometry1.Path,{share},0.25)");
    let angle = format!("ANGLEALONGPATH(Sheet.{connector}!Geometry1.Path,{share})");
    let point = format!("PAR(PNT(PNTX({path})+({step})*COS({angle}),PNTY({path})+({step})*SIN({angle})))");
    (format!("PNTX({point})"), format!("PNTY({point})"))
}

#[test]
fn the_text_of_an_arrow_is_tied_when_both_pins_take_one_point_of_one_path() {
    let (x, y) = arrow_text(7, "0.25", "-0.5");
    assert_eq!(tie_of(&pinned(2, &x, &y)), Some(7));
    assert_eq!(tie_of(&pinned(2, &format!("{x}+1"), &format!("{y}-1"))), Some(7), "a number added");
    let (across, up) = pins_of(&pinned(2, &format!("{x}+1"), &format!("{y}-1"))).expect("the writer of draw.io files reads it");
    assert_eq!((across.connector, across.share, across.left, across.along), (7, 0.25, 0.25, -0.5));
    assert_eq!((across.added, up.added, up.along), (1.0, -1.0, -0.5));
    let (ox, oy) = arrow_text(8, "0.25", "-0.5");
    assert_eq!(tie_of(&pinned(2, &x, &oy)), None, "two points");
    assert_eq!(tie_of(&pinned(2, &ox, &y)), None);
    let turned_elsewhere = |pin: &str| pin.replace("ANGLEALONGPATH(Sheet.7!", "ANGLEALONGPATH(Sheet.8!");
    assert_eq!(tie_of(&pinned(2, &turned_elsewhere(&x), &turned_elsewhere(&y))), None, "the turn of another path");
}

#[test]
fn a_label_that_a_connector_is_glued_to_or_that_is_a_connector_is_no_label() {
    let mut line = connector(3);
    let (x, y) = along(1, "0.5", "0");
    put(&mut line, "PinX", formula(&x));
    put(&mut line, "PinY", formula(&y));
    let doc = page_of(vec![connector(1), label(2, 1), line, label(4, 1)]);
    let going = |doc: &Document| {
        let found = labels_of(doc, 1, &[vec![0]], &BTreeSet::from([1]), &BTreeSet::new()).unwrap();
        found.going.iter().map(|(id, _)| *id).collect::<Vec<_>>()
    };
    assert_eq!(going(&doc), [2, 4], "the line is not a label");
    let mut glued = doc.clone();
    let row = diacraft_doc::Connect { from_sheet: 3, to_sheet: 2, from_cell: Some("BeginX".into()), ..diacraft_doc::Connect::default() };
    page_mut(&mut glued, 1).unwrap().connects = diacraft_doc::Connects::from_vec(vec![row]);
    assert_eq!(going(&glued), [4]);
}

#[test]
fn a_group_that_a_connector_is_glued_inside_is_no_label() {
    let mut group = label(2, 1);
    group.children = ShapeList::from_vec(vec![Arc::new(Shape::new(5))]);
    let doc = page_of(vec![connector(1), group, connector(3)]);
    let going = |doc: &Document| labels_of(doc, 1, &[vec![0]], &BTreeSet::from([1]), &BTreeSet::new()).unwrap().going.len();
    assert_eq!(going(&doc), 1);
    let mut glued = doc.clone();
    let row = diacraft_doc::Connect { from_sheet: 3, to_sheet: 5, from_cell: Some("BeginX".into()), ..diacraft_doc::Connect::default() };
    page_mut(&mut glued, 1).unwrap().connects = diacraft_doc::Connects::from_vec(vec![row]);
    assert_eq!(going(&glued), 0);
}

#[test]
fn an_id_that_an_earlier_shape_holds_names_that_one_and_takes_no_label() {
    let doc = page_of(vec![connector(1), connector(1), label(2, 1)]);
    let found = labels_of(&doc, 1, &[vec![1]], &BTreeSet::from([1]), &BTreeSet::new()).unwrap();
    assert!(found.going.is_empty(), "the formula follows the first shape with the ID");
}
