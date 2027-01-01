//! The rows of a path as a save numbers them, over a drawing: a shape alone, a master with its shapes, and the file that is saved into.

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Document, Master, Owner, Page, Resolver, Row, RowKey, Section, SectionKey, Shape, ShapeList, ShapeRef, SheetRef, Value,
};

use super::{path_rows, path_rows_within};

/// The rows of the old drawing file: 1, 2, 3, 5, 6, 8.
const GAPS: [u32; 6] = [1, 2, 3, 5, 6, 8];

/// A row whose `X` says which row it is.
fn row(ix: u32) -> Arc<Row> {
    Row::indexed(ix, Some("LineTo"), vec![("X", Cell::constant(Value::from_text(&format!("{ix}.5"))))])
}

fn mark(ix: u32) -> Arc<Row> {
    Arc::new(Row { ix: Some(ix), del: true, ..Row::default() })
}

fn path(ix: u32, rows: Vec<Arc<Row>>) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(ix));
    section.rows.extend(rows);
    Arc::new(section)
}

fn with(mut shape: Shape, section: Arc<Section>) -> Shape {
    Arc::make_mut(&mut shape.sheet).sections.push(section);
    shape
}

/// A shape with the rows `rows` in its first path.
fn shape(id: u32, rows: &[u32]) -> Shape {
    with(Shape::new(id), path(0, rows.iter().map(|ix| row(*ix)).collect()))
}

/// A shape that stands for the shape of master 1.
fn instance(id: u32, rows: Vec<Arc<Row>>) -> Shape {
    let shape = Shape { master: Some(1), ..Shape::new(id) };
    if rows.is_empty() { shape } else { with(shape, path(0, rows)) }
}

fn page(id: u32, shapes: Vec<Shape>) -> Arc<Page> {
    let mut page = Page::new(id, &format!("P{id}"));
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    Arc::new(page)
}

fn drawing(master: Option<Shape>, shapes: Vec<Shape>) -> Document {
    let mut doc = Document::empty();
    if let Some(shape) = master {
        doc.masters.push(Arc::new(Master { id: 1, shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..Master::default() }));
    }
    doc.pages.push(page(1, shapes));
    doc
}

/// `doc` as a save writes it into the file that reads as `held`.
fn saved(doc: &Document, held: Option<&Document>) -> Document {
    path_rows(doc, held).unwrap_or_else(|| doc.clone())
}

fn rows_in(shape: &Shape, ix: u32) -> Vec<String> {
    let section = shape.sheet.section(&SectionKey::new("Geometry", Some(ix)));
    section.into_iter().flat_map(|section| section.rows.iter()).map(|row| format!("{}{}", if row.del { "-" } else { "" }, row.ix.unwrap())).collect()
}

/// The rows that the shape at the place `at` of the first page holds itself, a deleted one with a minus sign.
fn rows(doc: &Document, at: usize) -> Vec<String> {
    rows_in(doc.pages.get(0).unwrap().shapes.get(at).unwrap(), 0)
}

fn master_rows(doc: &Document) -> Vec<String> {
    rows_in(doc.masters.get(0).unwrap().shapes.get(0).unwrap(), 0)
}

/// What each shape of the first page draws: the `X` of each row of its path, with those of its master, in the order they are drawn in.
fn drawn(doc: &Document) -> Vec<Vec<String>> {
    let resolver = Resolver::new(doc);
    let key = SectionKey::new("Geometry", Some(0));
    let of = |at: u32| {
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![at] });
        let rows = resolver.effective_rows(&sheet, &key).unwrap_or_default();
        rows.iter().map(|row| row.cells.iter().find_map(|(_, cell)| Some(cell.value.cell?.value.as_ref()?.text().to_owned())).unwrap()).collect()
    };
    (0..u32::try_from(doc.pages.get(0).unwrap().shapes.len()).unwrap()).map(of).collect()
}

#[test]
fn a_path_with_gaps_and_a_path_from_zero_count_from_one() {
    let doc = drawing(None, vec![shape(1, &GAPS), shape(2, &[0, 1, 2, 3, 4]), shape(3, &[1, 2, 3]), shape(4, &[7])]);
    let out = saved(&doc, None);
    assert_eq!(rows(&out, 0), ["1", "2", "3", "4", "5", "6"]);
    assert_eq!(rows(&out, 1), ["1", "2", "3", "4", "5"]);
    assert_eq!((rows(&out, 2), rows(&out, 3)), (vec!["1".into(), "2".into(), "3".into()], vec!["1".to_owned()]));
    assert_eq!(drawn(&out), drawn(&doc));
    assert_eq!(path_rows(&out, None), None, "a second pass finds nothing");
}

#[test]
fn a_drawing_in_order_is_not_copied() {
    let doc = drawing(
        Some(shape(5, &[1, 2, 3, 4])),
        vec![shape(1, &[1, 2, 3]), instance(2, vec![row(2)]), instance(3, vec![mark(3)]), instance(4, Vec::new())],
    );
    assert_eq!(path_rows(&doc, None), None);
}

/// Rows that stand in the file in another order are drawn by their numbers, so they are numbered by them too.
#[test]
fn rows_out_of_order_are_numbered_in_the_order_they_are_drawn_in() {
    let doc = drawing(None, vec![shape(1, &[8, 2, 5])]);
    let out = saved(&doc, None);
    assert_eq!(rows(&out, 0), ["1", "2", "3"]);
    assert_eq!(drawn(&out), [["2.5", "5.5", "8.5"]]);
}

#[test]
fn the_shapes_of_a_master_get_the_numbers_of_its_rows() {
    let shapes =
        vec![instance(1, vec![row(5)]), instance(2, vec![mark(6), row(8)]), instance(3, Vec::new()), instance(4, vec![row(1), row(9), row(11)])];
    let doc = drawing(Some(shape(5, &GAPS)), shapes);
    let out = saved(&doc, None);
    assert_eq!(master_rows(&out), ["1", "2", "3", "4", "5", "6"]);
    assert_eq!((rows(&out, 0), rows(&out, 1)), (vec!["4".to_owned()], vec!["-5".to_owned(), "6".to_owned()]));
    assert_eq!(rows(&out, 3), ["1", "7", "8"], "rows of its own come after the master's last");
    assert_eq!(drawn(&out), drawn(&doc));
}

/// The member of a group that stands for a member of the master's group.
#[test]
fn the_members_of_a_group_follow_the_members_of_its_master() {
    let group = |shape: Shape, member: Shape| Shape { children: ShapeList::from_vec(vec![Arc::new(member)]), ..shape };
    let member = Shape { master_shape: Some(6), ..shape(8, &[5]) };
    let doc = drawing(Some(group(Shape::new(5), shape(6, &GAPS))), vec![group(instance(7, Vec::new()), member)]);
    let out = saved(&doc, None);
    let member = |doc: &Document| rows_in(doc.pages.get(0).unwrap().shapes.get(0).unwrap().children.get(0).unwrap(), 0);
    assert_eq!((member(&doc), member(&out)), (vec!["5".to_owned()], vec!["4".to_owned()]));
}

/// A gap in the rows of a shape says that the row is the master's; a row past the master's last is the shape's own.
#[test]
fn rows_that_come_from_the_master_leave_no_gap() {
    let doc = drawing(Some(shape(5, &[1, 2, 3, 4])), vec![instance(1, vec![row(2), row(4)]), instance(2, vec![row(3), row(7)])]);
    let out = saved(&doc, None);
    assert_eq!((rows(&out, 0), rows(&out, 1)), (vec!["2".to_owned(), "4".to_owned()], vec!["3".to_owned(), "5".to_owned()]));
    assert_eq!(drawn(&out), drawn(&doc));
}

/// A second path that only the shape has is its own from the first row on.
#[test]
fn a_path_that_the_master_has_not_is_the_shapes_own() {
    let doc = drawing(Some(shape(5, &[1, 2])), vec![with(instance(1, Vec::new()), path(1, vec![row(0), row(4)]))]);
    let out = saved(&doc, None);
    assert_eq!(rows_in(out.pages.get(0).unwrap().shapes.get(0).unwrap(), 1), ["1", "2"]);
}

/// Row 4 of a shape stands between rows 3 and 5 of the master: the master's rows cannot count without a gap and leave it a place.
#[test]
fn a_shape_with_a_row_between_two_of_the_masters_keeps_the_whole_family() {
    let doc = drawing(Some(shape(5, &GAPS)), vec![instance(1, vec![row(4)]), instance(2, vec![row(5)]), shape(3, &GAPS)]);
    let out = saved(&doc, None);
    assert_eq!(master_rows(&out), master_rows(&doc));
    assert_eq!((rows(&out, 0), rows(&out, 1)), (rows(&doc, 0), rows(&doc, 1)));
    assert_eq!(rows(&out, 2), ["1", "2", "3", "4", "5", "6"], "a shape without a master is numbered beside them");
}

#[test]
fn a_path_that_nobody_can_tell_stays() {
    let twice = with(Shape::new(1), path(0, vec![row(1), row(3), row(3)]));
    let nameless = with(Shape::new(2), path(0, vec![row(3), Arc::new(Row::default())]));
    // Its master is not in the drawing, so nobody knows what the gap says.
    let alone = Shape { master: Some(9), ..shape(3, &[2]) };
    let gone = Shape { del: true, ..shape(4, &GAPS) };
    let doc = drawing(None, vec![twice, nameless, alone, gone]);
    assert_eq!(path_rows(&doc, None), None);
}

/// The drawing in the window goes on with 1, 2, 3, 5, 6, 8 after a Save As: the next save makes what the file holds of it, and an edit of one row is one row's.
#[test]
fn a_save_into_the_file_made_from_the_drawing_numbers_it_in_the_same_way() {
    let doc = drawing(Some(shape(5, &GAPS)), vec![shape(1, &GAPS), instance(2, vec![row(5)])]);
    let file = saved(&doc, None);
    assert_eq!(saved(&doc, Some(&file)), file, "nothing was edited");
    let at = |ix| CellAddr::in_row("Geometry", Some(0), RowKey::Ix(ix), "X");
    let moved = |doc: &Document, ix: u32| {
        let mut out = doc.clone();
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![0] });
        out.counted_mut(&sheet).unwrap().set_cell(&at(ix), Cell::constant(Value::from_text("77"))).unwrap();
        out
    };
    assert_eq!(saved(&moved(&doc, 5), Some(&file)), moved(&file, 4));
    // A row is taken out of the drawing in the window.
    let mut fewer = doc.clone();
    let slot = Arc::make_mut(fewer.pages.get_mut(0).unwrap());
    *slot.shapes.get_mut(0).unwrap() = Arc::new(shape(1, &[1, 2, 5, 6, 8]));
    let out = saved(&fewer, Some(&file));
    assert_eq!(rows(&out, 0), ["1", "2", "3", "4", "5"]);
    assert_eq!(drawn(&out), drawn(&fewer));
}

#[test]
fn what_a_file_of_another_program_holds_stands_until_it_is_edited() {
    let file = drawing(Some(shape(5, &GAPS)), vec![shape(1, &GAPS), instance(2, vec![row(5)]), instance(3, vec![row(12)])]);
    assert_eq!(path_rows(&file, Some(&file)), None);
    // Another shape is made, and a row of the first one is taken out.
    let mut doc = file.clone();
    let slot = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    slot.shapes.push(Arc::new(shape(4, &GAPS)));
    *slot.shapes.get_mut(0).unwrap() = Arc::new(shape(1, &[1, 2, 3, 6, 8]));
    let out = saved(&doc, Some(&file));
    assert_eq!(
        (rows(&out, 0), rows(&out, 3)),
        (rows(&drawing(None, vec![shape(1, &[1, 2, 3, 4, 5])]), 0), ["1", "2", "3", "4", "5", "6"].map(str::to_owned).to_vec())
    );
    assert_eq!((master_rows(&out), rows(&out, 1), rows(&out, 2)), (master_rows(&file), rows(&file, 1), rows(&file, 2)));
    // A row of the master is taken out: its shapes go with it, edited or not.
    let mut doc = file.clone();
    *Arc::make_mut(doc.masters.get_mut(0).unwrap()).shapes.get_mut(0).unwrap() = Arc::new(shape(5, &[1, 2, 5, 6, 8]));
    let out = saved(&doc, Some(&file));
    assert_eq!((master_rows(&out).len(), rows(&out, 1), rows(&out, 2)), (5, vec!["3".to_owned()], vec!["6".to_owned()]));
    assert_eq!(rows(&out, 0), rows(&file, 0));
}

/// A shape is found by the number of its page: with two pages of one number, nobody knows whose master it stands for.
#[test]
fn two_pages_of_one_number_are_written_as_they_are() {
    let mut doc = drawing(Some(shape(5, &GAPS)), vec![instance(1, vec![row(5)])]);
    doc.pages.push(page(1, vec![shape(1, &GAPS)]));
    assert_eq!(path_rows(&doc, None), None);
}

#[test]
fn a_drawing_past_the_looks_is_written_as_it_is() {
    let doc = drawing(Some(shape(5, &GAPS)), vec![shape(1, &GAPS), instance(2, vec![row(5)])]);
    let least = (0..200).find(|most| path_rows_within(&doc, None, *most).is_some()).unwrap();
    assert!(least >= 13, "each of the thirteen rows is looked at: {least}");
    assert_eq!(path_rows_within(&doc, None, least), path_rows(&doc, None));
}
