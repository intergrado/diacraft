use std::sync::Arc;

use diacraft_doc::{Cell, CellName, ForeignData, Held, HeldGroup, Page, Passthrough, RawAttrs, RawElement, RawNode, Value};

use super::*;
use crate::table::{Grid, GridCell, Margins, Tracks, VerticalAlign, group};

fn grid() -> Grid {
    let tracks = |sizes: &[f64]| Tracks { shown: sizes.to_vec(), stated: sizes.to_vec(), open: Vec::new() };
    let cell = |column| GridCell {
        row: 0,
        column,
        rows_spanned: 1,
        columns_spanned: 1,
        fill: None,
        margins: Margins::default(),
        vertical_align: VerticalAlign::Top,
        words: Default::default(),
    };
    Grid { columns: tracks(&[1.0, 1.0]), rows: tracks(&[1.0]), cells: vec![cell(0), cell(1)], ..Grid::default() }
}

/// An object shape with the picture and the markup an `.odg` gives a frame that holds a table.
fn object(id: u32) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Foreign;
    shape.foreign = Some(Arc::new(ForeignData::default()));
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("Width", 2.0), ("Height", 1.0), ("PinX", 3.0), ("PinY", 5.0)] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::number9(value)));
    }
    let data = shape.ext.make_mut();
    data.odf.kept.raw = RawAttrs::from_pairs([("draw:name", "T")]);
    data.odf.kept.kept = Passthrough::from_nodes(vec![diacraft_doc::Placed {
        after: 0,
        node: RawNode::Element(RawElement { name: "table:table".into(), attrs: RawAttrs::new(), children: Vec::new() }),
    }]);
    Arc::new(shape)
}

fn table(id: u32, first_member: u32) -> Arc<Shape> {
    Arc::new(group(&grid(), &object(id), first_member).expect("a table"))
}

fn drawing(shapes: Vec<Arc<Shape>>) -> Document {
    let mut doc = Document::empty();
    let mut page = Page::new(4, "P");
    page.shapes = ShapeList::from_vec(shapes);
    doc.pages.push(Arc::new(page));
    doc
}

fn read(objects: &[Arc<Shape>]) -> TableObjects {
    objects.iter().map(|object| ((4, object.id), Arc::clone(object))).collect()
}

fn first(doc: &Document) -> &Arc<Shape> {
    doc.pages.get(0).and_then(|page| page.shapes.iter().next()).expect("a shape")
}

#[test]
fn the_fold_of_an_unchanged_table_is_the_very_shape_that_was_read() {
    let was = object(1);
    let objects = read(&[Arc::clone(&was)]);
    let folded = Fold::new(&objects).document(&drawing(vec![table(1, 2)])).expect("a table");
    assert!(Arc::ptr_eq(first(&folded), &was), "{:?}", first(&folded));
}

#[test]
fn a_drawing_and_what_it_was_share_the_folded_page() {
    let doc = drawing(vec![table(1, 2)]);
    let was = doc.clone();
    let objects = read(&[object(1)]);
    let mut fold = Fold::new(&objects);
    let (baseline, doc) = (fold.document(&was).expect("a table"), fold.document(&doc).expect("a table"));
    let page = |doc: &Document| Arc::clone(doc.pages.get(0).expect("a page"));
    assert!(Arc::ptr_eq(&page(&baseline), &page(&doc)));
}

#[test]
fn a_moved_table_is_its_object_moved_with_the_picture_it_had() {
    let mut moved = Shape::clone(&table(1, 2));
    Arc::make_mut(&mut moved.sheet).cells.put("PinX", Cell::constant(Value::number9(4.0)));
    let was = object(1);
    let objects = read(&[Arc::clone(&was)]);
    let folded = Fold::new(&objects).document(&drawing(vec![Arc::new(moved)])).expect("a table");
    let mut expected = Shape::clone(&was);
    Arc::make_mut(&mut expected.sheet).cells.put("PinX", Cell::constant(Value::number9(4.0)));
    assert_eq!(**first(&folded), expected);
}

#[test]
fn a_table_that_was_not_read_is_its_object_without_a_picture() {
    let objects = TableObjects::new();
    let folded = Fold::new(&objects).document(&drawing(vec![table(1, 2)])).expect("a table");
    let mut expected = Shape::clone(&object(1));
    expected.foreign = None;
    assert_eq!(**first(&folded), expected);
}

#[test]
fn a_table_in_a_group_is_folded_where_it_stands() {
    let mut group = Shape::new(9);
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec(vec![table(1, 2)]);
    let was = object(1);
    let objects = read(&[Arc::clone(&was)]);
    let folded = Fold::new(&objects).document(&drawing(vec![Arc::new(group)])).expect("a table");
    let inner = first(&folded).children.iter().next().expect("a member");
    assert!(Arc::ptr_eq(inner, &was));
}

#[test]
fn a_group_whose_members_are_not_the_tables_is_saved_as_a_group() {
    let mut tampered = Shape::clone(&table(1, 2));
    let mut member = Shape::clone(tampered.children.iter().next().expect("a cell"));
    Arc::make_mut(&mut member.sheet).cells.put("FillPattern", Cell::constant(Value::number9(1.0)));
    let _ = tampered.children.set(0, Arc::new(member));
    let objects = TableObjects::new();
    let mut fold = Fold::new(&objects);
    let folded = fold.document(&drawing(vec![Arc::new(tampered)])).expect("a table");
    let group = first(&folded);
    assert_eq!((group.kind.clone(), group.children.len(), fold.made_ordinary()), (ShapeType::Group, 2, 1));
    let data = group.ext.get().expect("the frame's name");
    assert!(data.odf.held.is_empty() && data.odf.kept.kept.is_empty(), "{data:?}");
}

#[test]
fn a_table_whose_words_another_program_changed_is_still_the_object() {
    let mut changed = Shape::clone(&table(1, 2));
    let mut member = Shape::clone(changed.children.iter().next().expect("a cell"));
    member.text = Some(Arc::new(diacraft_doc::Text { parts: vec![diacraft_doc::TextPart::Chars("new".into())], ..Default::default() }));
    let _ = changed.children.set(0, Arc::new(member));
    let objects = TableObjects::new();
    let mut fold = Fold::new(&objects);
    let folded = fold.document(&drawing(vec![Arc::new(changed)])).expect("a table");
    assert_eq!((first(&folded).kind.clone(), fold.made_ordinary()), (ShapeType::Foreign, 0));
}

#[test]
fn a_drawing_with_no_table_is_not_copied() {
    let mut group = Shape::new(9);
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec(vec![Arc::new(Shape::new(3))]);
    let mut held = Shape::new(5);
    held.ext.make_mut().odf.held.push(Held { group: HeldGroup::Fill, stamp: None, attrs: RawAttrs::new(), kept: Passthrough::new() });
    let objects = TableObjects::new();
    assert!(Fold::new(&objects).document(&drawing(vec![Arc::new(group), Arc::new(held)])).is_none());
}
