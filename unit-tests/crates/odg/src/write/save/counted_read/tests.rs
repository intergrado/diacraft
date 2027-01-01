use std::sync::Arc;

use diacraft_container::zip::{ArchiveWriter, Method};
use diacraft_doc::{Cell, CellName, Page, Row, Section, Shape, ShapeType, Value};

use super::*;
use crate::write::save::budget::items_of_a_read;
use crate::write::save::made_file::MadeFile;
use crate::write::splice::shapes::{member_places, named};
use crate::write::{WriteOptions, model, write_counted, write_with};
use crate::{OriginalPackage, read};

fn cell(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

/// A square of an inch whose middle is `x` inches from the left of the page.
fn square(id: u32, x: f64) -> Shape {
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("PinX", x), ("PinY", 4.0), ("Width", 1.0), ("Height", 1.0), ("LocPinX", 0.5), ("LocPinY", 0.5)] {
        sheet.cells.insert(CellName::new(name), cell(&value.to_string()));
    }
    shape
}

/// A drawing of one page that holds `shapes`.
fn drawing(shapes: Vec<Shape>) -> Document {
    let mut page = Page::new(0, "Page");
    let sheet = Arc::make_mut(&mut page.sheet);
    sheet.cells.insert(CellName::new("PageWidth"), cell("11"));
    sheet.cells.insert(CellName::new("PageHeight"), cell("8.5"));
    for shape in shapes {
        page.shapes.push(Arc::new(shape));
    }
    let mut doc = Document::new_blank();
    doc.pages = diacraft_doc::SharedVec::from_vec(vec![Arc::new(page)]);
    doc
}

fn squares(count: u32) -> Vec<Shape> {
    (1..=count).map(|id| square(id, f64::from(id) * 0.5)).collect()
}

/// `count` squares and, last, a group of two, the place of one of which is a formula: `count + 3` shapes.
fn with_a_group(count: u32) -> Vec<Shape> {
    let mut shapes = squares(count);
    let mut group = square(count + 1, 8.0);
    group.kind = ShapeType::Group;
    for id in [count + 2, count + 3] {
        let mut member = square(id, 0.5);
        Arc::make_mut(&mut member.sheet).cells.insert(CellName::new("PinY"), cell("0.5"));
        if id == count + 2 {
            let middle = Cell::with_formula(&format!("Sheet.{}!Width*0.5", count + 1), Some(Value::from_text("0.5")));
            Arc::make_mut(&mut member.sheet).cells.insert(CellName::new("PinX"), middle);
        }
        group.children.push(Arc::new(member));
    }
    shapes.push(group);
    shapes
}

/// The drawing of `shapes` saved as a file and opened from it.
fn opened(shapes: Vec<Shape>) -> (Vec<u8>, Document, ReadReport) {
    let bytes = write_with(&drawing(shapes), None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes;
    let (doc, report) = read(&bytes, &Limits::default()).unwrap();
    (bytes, doc, report)
}

/// The four counts: reads of the old file and their shapes, whole reads of the file made and theirs.
fn counts(work: &WriteWork) -> [u64; 4] {
    [work.old_reads, work.shapes_from_the_file, work.whole_reads_made, work.shapes_from_made]
}

#[test]
fn each_read_is_counted_with_the_shapes_it_built() {
    let (bytes, _, report) = opened(with_a_group(4));
    assert_eq!(report.work.shapes_built, 7, "four squares, a group and its two members");
    let (limits, mut work) = (Limits::default(), WriteWork::default());
    read_old(&bytes, &limits, &mut work).unwrap();
    read_old(&bytes, &limits, &mut work).unwrap();
    assert_eq!(counts(&work), [2, 14, 0, 0]);
    let (made, _) = read_made(&bytes, &limits, &mut work);
    assert!(made.is_ok());
    assert_eq!(counts(&work), [2, 14, 1, 7]);
}

/// A read that is refused is one, and the shapes it built before it stopped are counted.
#[test]
fn a_read_that_is_refused_counts_what_it_built() {
    let (bytes, _, report) = opened(with_a_group(12));
    let limits = Limits { max_items: usize::try_from(report.work.items).unwrap() - 1, ..Limits::default() };
    let mut work = WriteWork::default();
    assert!(read_old(&bytes, &limits, &mut work).is_err());
    let [reads, built, ..] = counts(&work);
    assert!(reads == 1 && (1..=15).contains(&built), "{built} shapes in {reads} reads");
    assert!(read_made(&bytes, &limits, &mut work).0.is_err());
    assert_eq!(work.items_of_made, None, "a read that stopped does not say that the file reads");
    assert_eq!(counts(&work), [1, built, 1, built]);
    assert!(read_old(b"no file", &limits, &mut work).is_err());
    assert_eq!(counts(&work), [2, built, 1, built]);
}

/// Every place of a save that reads what it made counts its read, and the checks that share one count one. Each tells what a read of the file takes, as the open of it does.
#[test]
fn every_whole_read_of_the_file_made_is_counted() {
    let (bytes, doc, report) = opened(with_a_group(4));
    let limits = Limits::default();
    let one = |what: &str, ask: &dyn Fn(&mut WriteWork)| {
        let mut work = WriteWork::default();
        ask(&mut work);
        assert_eq!(counts(&work), [0, 0, 1, 7], "{what}");
        assert!(
            work.items_of_made.is_some_and(|items| items.abs_diff(report.work.items) < 32),
            "{what}: {:?} for {}",
            work.items_of_made,
            report.work.items
        );
    };
    one("the items of the outlines", &|work| assert!(items_of_a_read(&bytes, &limits, work).is_some()));
    one("the checks", &|work| {
        let mut made = MadeFile::of(&bytes);
        assert!(made.get(&limits, work).is_ok() && made.get(&limits, work).is_ok());
    });
    one("the formatting of the words", &|work| assert!(model::formats_of(&bytes, &doc, &limits, work).is_some()));
    one("the numbers of the shapes", &|work| {
        work.moved_pages.insert(0);
        assert!(named::misread(&bytes, &doc, &report.index, (&limits, limits.max_write_memory), work, false).unwrap().told);
    });
    one("the positions of the members", &|work| {
        work.member_positions = true;
        work.member_group_edits.insert((0, 5));
        assert!(!member_places::stamp(&bytes, false, &doc, &report.index, &[], &limits, work).unwrap().left_out);
    });
}

/// The read for the places of the members takes what the open of the file takes, the glue that the formulas of the shapes make among it.
#[test]
fn the_read_for_the_places_of_the_members_counts_the_glue_of_the_formulas() {
    let pin = "LOCTOPAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1),Sheet.1!EventXFMod,EventXFMod)";
    let mut shapes = squares(60);
    let mut point = Row { ix: Some(0), ..Row::default() };
    point.cells.insert(CellName::new("X"), cell("0.5"));
    point.cells.insert(CellName::new("Y"), cell("0.5"));
    let mut points = Section::new("Connection", None);
    points.rows.push(Arc::new(point));
    for (at, shape) in shapes.iter_mut().enumerate() {
        let sheet = Arc::make_mut(&mut shape.sheet);
        if at == 0 {
            sheet.sections.push(Arc::new(points.clone()));
            continue;
        }
        for name in ["PinX", "PinY"] {
            sheet.cells.insert(CellName::new(name), Cell::with_formula(pin, Some(Value::from_text("1"))));
        }
    }
    let (bytes, _, report) = opened(shapes);
    assert_eq!(report.work.glue_records, 59);
    let (read, cost) = crate::read::member_outputs(&bytes, &Limits::default(), std::collections::HashSet::new(), &std::collections::HashSet::new());
    assert!(read.is_ok_and(|read| read.places.is_empty() && read.words.is_empty()));
    assert_eq!((cost.items, cost.glue_records), (report.work.items, 59));
}

/// The package of a drawing of `count` rectangles as another program writes one: nothing of DiaCraft's is in it, so that it can be saved as a flat document, and no shape of it carries its number.
fn of_another_program(count: u32) -> Vec<u8> {
    let root = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
        r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.3""#
    );
    let shapes: String =
        (1..=count).map(|k| format!(r#"<draw:rect draw:name="s{k}" svg:x="{k}cm" svg:y="3cm" svg:width="1cm" svg:height="1cm"/>"#)).collect();
    let content = format!(
        r#"<office:document-content {root}><office:body><office:drawing><draw:page draw:name="p" draw:master-page-name="M0">{shapes}</draw:page></office:drawing></office:body></office:document-content>"#
    );
    let styles = format!(
        r#"<office:document-styles {root}><office:automatic-styles><style:page-layout style:name="L0"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="M0" style:page-layout-name="L0"/></office:master-styles></office:document-styles>"#
    );
    let manifest = concat!(
        r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3">"#,
        r#"<manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.graphics"/>"#,
        r#"<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>"#,
        r#"<manifest:file-entry manifest:full-path="styles.xml" manifest:media-type="text/xml"/></manifest:manifest>"#
    );
    let mut writer = ArchiveWriter::new();
    writer.add("mimetype", b"application/vnd.oasis.opendocument.graphics", Method::Stored).unwrap();
    for (name, part) in [("content.xml", content.as_str()), ("styles.xml", &styles), ("META-INF/manifest.xml", manifest)] {
        writer.add(name, part.as_bytes(), Method::Deflated).unwrap();
    }
    writer.finish().unwrap()
}

/// A save into a file reads it, a package or a flat drawing, and a writing that is made again keeps the count of the one before it.
#[test]
fn a_save_counts_its_reads_of_the_old_file_over_all_its_writings() {
    let bytes = of_another_program(4);
    let (doc, report) = read(&bytes, &Limits::default()).unwrap();
    let original = OriginalPackage { bytes: &bytes, index: &report.index };
    let edit = |doc: &mut Document, at: usize, name: &str, change: fn(Cell) -> Cell| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let cells = &mut Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet).cells;
        let cell = change(cells.get(name).cloned().unwrap_or_default());
        cells.insert(CellName::new(name), cell);
    };
    // One rectangle moved, and the file saved as a flat document.
    let mut moved = doc.clone();
    edit(&mut moved, 1, "PinX", |cell| Cell { value: Value::from_number(5.0), ..cell });
    let mut work = WriteWork::default();
    let flat = WriteOptions { form: Some(crate::Form::Flat), ..WriteOptions::default() };
    write_counted(&moved, Some(&original), &flat, &mut work).unwrap_or_else(|e| panic!("not saved flat: {e}"));
    assert!(work.old_reads == 1 && work.shapes_from_the_file > 0, "{:?}", counts(&work));
    // A rectangle that a formula names, and the one before it taken away: the save is written again to give the named one its number.
    let mut tied = doc.clone();
    edit(&mut tied, 3, "Ref", |_| Cell::with_formula("Sheet.2!Width", Some(Value::from_text("1"))));
    Arc::make_mut(tied.pages.get_mut(0).unwrap()).shapes.remove(0);
    let mut work = WriteWork::default();
    let (made, found) = crate::test_support::edits::of(|| write_counted(&tied, Some(&original), &WriteOptions::default(), &mut work));
    assert!(made.is_ok(), "{:?}", made.err());
    assert!(found.writings() > 1, "the save is written again");
    let [reads, built, whole, from_made] = counts(&work);
    assert!(reads >= 1 && built >= 1, "{:?}", counts(&work));
    // The numbers are looked at in the file that each writing made, which holds three rectangles.
    assert!(whole >= found.writings() as u64 && from_made == 3 * whole, "{:?} in {} writings", counts(&work), found.writings());
    // A writing starts from the work of the one before it: what that one read is carried.
    let mut next = WriteWork::default();
    next.carry_consumed(&work);
    assert_eq!(counts(&next), counts(&work));
}

/// The index of a read that a save makes for itself holds none of the pages, so that they go with the drawing that was read. Only a caller's read holds them.
#[test]
fn the_index_of_a_read_that_a_save_makes_holds_no_page() {
    let (bytes, doc, report) = opened(squares(4));
    assert_eq!((doc.pages.len(), report.index.held_pages().count()), (1, 1), "the plain read's");
    let limits = Limits::default();
    let mut work = WriteWork::default();
    let (_, old) = read_old(&bytes, &limits, &mut work).unwrap();
    let (_, made) = read_made(&bytes, &limits, &mut work);
    for index in [old.index, made.index] {
        assert_eq!(index.held_pages().count(), 0);
        assert!(index.fingerprint() == report.index.fingerprint() && index.page(0).is_some_and(|page| page.modelled() == 4));
    }
}
