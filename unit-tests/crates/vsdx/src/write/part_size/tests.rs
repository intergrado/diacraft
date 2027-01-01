//! What the largest page of a drawing is said to have, beside what the file that is written has.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, Document, ForeignData, Master, Media, Page, RawAttrs, Row, Section, Shape, ShapeType, Value};

use super::{content_sizes, largest_part};
use crate::limits::Limits;
use crate::read::read;
use crate::test_support::caps::with_part_items;
use crate::write::write;

/// The longest id a relationship can be given.
const LONGEST_REL: &str = "rId4294967295";

/// A line of `rows` rows of two cells each, a group of it when `grouped`.
fn a_line(id: u32, rows: u32, grouped: bool) -> Shape {
    let mut path = Section::new("Geometry", Some(0));
    for ix in 1..=rows {
        let kind = if ix == 1 { "MoveTo" } else { "LineTo" };
        let at = |n: u32| Cell::constant(Value::from_text(&n.to_string())).with_unit("IN");
        path.append_row(Row::indexed(ix, Some(kind), vec![("X", at(ix)), ("Y", at(1))]));
    }
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text("1")));
    sheet.sections.push(Arc::new(path));
    if !grouped {
        return shape;
    }
    let mut group = Shape::new(id + 1);
    group.kind = ShapeType::Group;
    group.children = std::iter::once(Arc::new(shape)).collect();
    group
}

#[test]
fn the_largest_page_is_said_to_have_what_the_file_has_of_it_and_a_few_items_more_at_the_most() {
    let mut doc = Document::new_blank();
    let mut small = Page::new(1, "Small");
    small.shapes = std::iter::once(Arc::new(a_line(1, 3, false))).collect();
    let mut large = Page::new(2, "Large");
    large.shapes = vec![Arc::new(a_line(1, 400, false)), Arc::new(a_line(2, 200, true))].into_iter().collect();
    large.connects = std::iter::once(Connect { from_sheet: 1, to_sheet: 2, ..Connect::default() }).collect();
    doc.pages = [small, large].into_iter().map(Arc::new).collect();
    let (items, bytes) = largest_part(&doc, Some(false)).expect("small pages");
    let file = write(&doc, None).unwrap();
    let stats = read(&file, &Limits::default()).unwrap().1.stats;
    let of_the_file = stats.max_xml_items as u64;
    assert!((of_the_file..=of_the_file + 16).contains(&items), "{items} said, and the file has {of_the_file}");
    assert!(bytes > items, "{bytes} bytes");
}

/// Shapes that share one sheet are written out whole, each of them, and so are they counted.
#[test]
fn every_page_and_then_every_master_is_said_with_its_largest_shape_whatever_the_shapes_share() {
    let line = a_line(1, 50, false);
    let alike = |ids: std::ops::RangeInclusive<u32>| ids.map(|id| Arc::new(Shape { id, ..line.clone() })).collect();
    let page = |id: u32, name: &str, shapes| Arc::new(Page { shapes, ..Page::new(id, name) });
    let mut doc = Document::new_blank();
    doc.pages = [page(1, "One", alike(11..=11)), page(2, "Ten", alike(11..=20)), page(3, "None", Default::default())].into_iter().collect();
    doc.masters = std::iter::once(Arc::new(Master { id: 1, shapes: alike(11..=15), ..Master::default() })).collect();
    let sizes = content_sizes(&doc, Some(false)).expect("small pages");
    let [one, ten, none, five] = sizes.as_slice() else { panic!("three pages and a master: {sizes:?}") };
    assert!(one.row_items > 50 * 10 && one.row_bytes > 50 * 40, "{one:?}");
    for (many, times) in [(ten, 10), (five, 5)] {
        assert_eq!((many.row_items, many.row_bytes), (one.row_items, one.row_bytes), "the largest shape of {times}");
        assert_eq!(many.items - one.items, (times - 1) * one.row_items, "{times} shapes");
        assert_eq!(many.bytes / one.row_bytes, times, "{times} shapes");
    }
    assert_eq!((none.row_items, none.row_bytes), (0, 0));
}

#[test]
fn a_master_counts_as_a_page_does() {
    let mut doc = Document::new_blank();
    let of_the_page = largest_part(&doc, Some(false)).unwrap();
    let shapes = std::iter::once(Arc::new(a_line(1, 100, false))).collect();
    doc.masters = std::iter::once(Arc::new(Master { id: 1, shapes, ..Master::default() })).collect();
    assert!(largest_part(&doc, Some(false)).unwrap().0 > of_the_page.0 + 1_000);
}

#[test]
fn a_page_of_more_than_a_part_may_have_is_too_large_though_its_shapes_share_one_sheet() {
    let mut doc = Document::new_blank();
    let line = a_line(1, 2_000, false);
    let mut page = Page::new(1, "Page");
    // Each shape is 22,000 items and more: together they are more than one tree may have, and fewer than a part may.
    page.shapes = (1..=300)
        .map(|id| {
            let mut one = line.clone();
            one.id = id;
            Arc::new(one)
        })
        .collect();
    doc.pages = std::iter::once(Arc::new(page)).collect();
    let (items, _) = largest_part(&doc, Some(false)).expect("a page that is read shape by shape");
    assert!(items > 6_600_000, "{items} items");
    let most = usize::try_from(items).unwrap();
    assert_eq!(with_part_items(most - 1, || largest_part(&doc, Some(false))), None);
}

/// A picture shape that names `rel`, or no relationship.
fn a_picture(id: u32, media: &Arc<Media>, rel: Option<&str>) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Foreign;
    shape.foreign = Some(Arc::new(ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]),
        rel_id: rel.map(Arc::from),
        picture: Some(Arc::clone(media)),
        ..ForeignData::default()
    }));
    shape
}

/// A drawing of one page with `pictures` pictures, each naming `rel` or no relationship.
fn a_page_of_pictures(pictures: u32, rel: Option<&str>) -> Document {
    let mut doc = Document::new_blank();
    let media = Arc::new(Media { part: Arc::from("image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"\x89PNG\r\n\x1a\n"[..]) });
    let mut page = Page::new(1, "Page");
    page.shapes = (1..=pictures).map(|id| Arc::new(a_picture(id, &media, rel))).collect();
    doc.pages = std::iter::once(Arc::new(page)).collect();
    doc
}

/// The bytes of the page part that `doc` is written as.
fn page_part_bytes(doc: &Document) -> u64 {
    let file = write(doc, None).unwrap();
    let package = diacraft_opc::Package::read(&file, &diacraft_opc::Limits::default()).unwrap();
    package.part("/visio/pages/page1.xml").expect("the page part").len() as u64
}

#[test]
fn the_bytes_said_of_a_part_are_not_fewer_than_the_part_has_its_root_among_them() {
    let doc = a_page_of_pictures(0, None);
    let (_, said) = largest_part(&doc, Some(false)).unwrap();
    let written = page_part_bytes(&doc);
    assert!(said >= written, "{said} said, and the part has {written}");
    let doc = a_page_of_pictures(10, None);
    let (_, said) = largest_part(&doc, Some(false)).unwrap();
    let written = page_part_bytes(&doc);
    assert!(said >= written, "{said} said, and the part of ten pictures has {written}");
}

#[test]
fn a_picture_with_no_relationship_yet_is_said_to_be_as_large_as_one_with_the_longest_number() {
    let (items, bytes) = largest_part(&a_page_of_pictures(10, None), Some(false)).unwrap();
    let (items_named, bytes_named) = largest_part(&a_page_of_pictures(10, Some(LONGEST_REL)), Some(false)).unwrap();
    assert!(bytes >= bytes_named, "{bytes} bytes with no number, {bytes_named} with the longest");
    assert!(items >= items_named, "{items} items with no number, {items_named} with one");
}

/// The items of the largest XML part of the file that `doc` is written as, as a read of it counts them.
fn items_read(doc: &Document) -> u64 {
    read(&write(doc, None).unwrap(), &Limits::default()).unwrap().1.stats.max_xml_items as u64
}

#[test]
fn the_items_said_are_the_items_that_a_read_counts() {
    let mut page = Page::new(1, "Page");
    page.shapes = vec![Arc::new(a_line(1, 400, false)), Arc::new(a_line(2, 200, true))].into_iter().collect();
    page.connects = std::iter::once(Connect { from_sheet: 1, to_sheet: 2, ..Connect::default() }).collect();
    let mut of_lines = Document::new_blank();
    of_lines.pages = std::iter::once(Arc::new(page)).collect();
    let mut of_a_master = Document::new_blank();
    let shapes = std::iter::once(Arc::new(a_line(1, 500, true))).collect();
    let name = || Some(Arc::from("M"));
    of_a_master.masters = std::iter::once(Arc::new(Master { id: 1, name: name(), name_u: name(), shapes, ..Master::default() })).collect();
    let named = a_page_of_pictures(1_000, Some(LONGEST_REL));
    for (doc, what) in
        [(of_lines, "lines"), (of_a_master, "a master"), (a_page_of_pictures(1_000, None), "pictures"), (named, "pictures that name a row")]
    {
        assert_eq!(largest_part(&doc, Some(false)).unwrap().0, items_read(&doc), "{what}");
    }
}
