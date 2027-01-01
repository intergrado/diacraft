//! A file read back beside the drawing it was written from: the shapes it holds, what it says otherwise, and what it may hold.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Page, Row, Section, Shape, Value};

use crate::error::{LimitKind, VsdxError};
use crate::limits::Limits;
use crate::read::{Known, ReadBack, read, read_back};
use crate::test_support::work;
use crate::write::write;

/// A box whose sheet and path are of its own, by `seed`.
fn a_box(id: u32, seed: u32) -> Shape {
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("PinX", format!("{seed}.5")), ("PinY", "2".to_owned()), ("Width", "1".to_owned()), ("Height", "0.75".to_owned())] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&value)));
    }
    let mut path = Section::new("Geometry", Some(0));
    for (ix, kind, x) in [(1, "MoveTo", "0"), (2, "LineTo", "1")] {
        let y = Cell::constant(Value::from_text(&format!("0.{seed}")));
        path.append_row(Row::indexed(ix, Some(kind), vec![("X", Cell::constant(Value::from_text(x))), ("Y", y)]));
    }
    sheet.sections.push(Arc::new(path));
    shape
}

/// The file of a drawing of three pages of thirty boxes, the third a page of the shapes of the first, and the drawing it reads as.
fn a_file() -> (Vec<u8>, Document) {
    let page = |(id, name, seed): (u32, &'static str, u32)| (id, name, (1..=30).map(|id| a_box(id, seed + id)).collect());
    file_of([(1, "One", 100), (2, "Two", 200), (3, "Three", 100)].map(page))
}

/// The file of a drawing of these pages, and the drawing it reads as.
fn file_of<const N: usize>(pages: [(u32, &str, Vec<Shape>); N]) -> (Vec<u8>, Document) {
    let mut doc = Document::new_blank();
    doc.pages = pages
        .into_iter()
        .map(|(id, name, shapes)| {
            let mut page = Page::new(id, name);
            page.shapes = shapes.into_iter().map(Arc::new).collect();
            Arc::new(page)
        })
        .collect();
    let bytes = write(&doc, None).unwrap();
    let drawing = read(&bytes, &Limits::default()).unwrap().0;
    (bytes, drawing)
}

/// `drawing` as one whose shapes were made here and never read: no place of cells knows an order it was read in.
fn as_if_made_here(drawing: &Document) -> Document {
    let mut made = drawing.clone();
    for at in 0..made.pages.len() {
        let page = Arc::make_mut(made.pages.get_mut(at).unwrap());
        for place in 0..page.shapes.len() {
            let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(place).unwrap()).sheet);
            sheet.cells.set_read_order(None);
            for section in sheet.sections.iter_mut().map(Arc::make_mut) {
                section.cells.set_read_order(None);
                for row in section.rows.iter_mut() {
                    Arc::make_mut(row).cells.set_read_order(None);
                }
            }
        }
    }
    made
}

/// What the file `bytes` costs the budget of a read alone, and of one beside `drawing`, whose model is the drawing's and holds its shapes and no other.
fn costs_alone_and_beside(bytes: &[u8], drawing: &Document) -> [(u64, u64, usize, usize); 2] {
    let alone = read_back(bytes, &Limits::default(), &Known::of(drawing)).unwrap();
    let shared = beside(bytes, drawing, 0).unwrap();
    assert_eq!(shared.doc.pages, drawing.pages);
    for (page, held) in shared.doc.pages.iter().zip(drawing.pages.iter()) {
        assert!(page.shapes.is_same_list_as(&held.shapes), "page {}", page.id);
    }
    [alone.report.stats, shared.report.stats].map(|stats| (stats.memory_bytes, stats.memory_peak, stats.items, stats.cells))
}

/// The file `bytes` read back beside `drawing`, where the pages may hold `most` bytes of their own.
fn beside(bytes: &[u8], drawing: &Document, most: u64) -> Result<ReadBack, VsdxError> {
    read_back(bytes, &Limits::default(), &Known::of(drawing).written_from(drawing, most))
}

/// `drawing` with another place for the shape `id` of the page at `at`.
fn with_one_moved(drawing: &Document, at: usize, id: u32) -> Document {
    let mut moved = drawing.clone();
    let page = Arc::make_mut(moved.pages.get_mut(at).unwrap());
    let place = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    let shape = Arc::make_mut(page.shapes.get_mut(place).unwrap());
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text("77")));
    moved
}

#[test]
fn a_file_that_reads_as_the_drawing_holds_the_drawings_own_shapes_and_nothing_beside_them() {
    let (bytes, drawing) = a_file();
    let read = beside(&bytes, &drawing, 0).unwrap();
    assert_eq!(read.doc.pages, drawing.pages);
    for (page, held) in read.doc.pages.iter().zip(drawing.pages.iter()) {
        assert!(page.shapes.is_same_list_as(&held.shapes), "page {}", page.id);
    }
}

#[test]
fn a_read_beside_the_drawing_costs_its_budget_what_the_read_of_the_file_alone_does() {
    let (bytes, drawing) = a_file();
    let alone = read_back(&bytes, &Limits::default(), &Known::of(&drawing)).unwrap().report.stats;
    let shared = beside(&bytes, &drawing, u64::MAX).unwrap().report.stats;
    assert_eq!((shared.memory_bytes, shared.memory_peak, shared.items), (alone.memory_bytes, alone.memory_peak, alone.items));
}

#[test]
fn a_drawing_made_here_of_six_pages_alike_costs_its_check_what_the_read_of_the_file_alone_does() {
    // The sections and the sheets of the six pages are the same ones. The table of what was met holds the drawing's own in their place after each page, which say no order they were read in.
    let page = |id: u32| (id, "Alike", (1..=30).map(|id| a_box(id, 100 + id % 5)).collect());
    let (bytes, drawing) = file_of([1, 2, 3, 4, 5, 6].map(page));
    for (what, drawing) in [("as it was read", &drawing), ("made here", &as_if_made_here(&drawing))] {
        let [alone, beside] = costs_alone_and_beside(&bytes, drawing);
        assert_eq!(beside, alone, "a drawing {what}");
    }
}

#[test]
fn a_page_read_back_shape_by_shape_holds_the_drawings_own_shapes_and_costs_what_it_does_alone() {
    // Five whole runs of shapes and a part of one, of five sheets between them.
    let shapes = |count: u32| (1..=count).map(|id| a_box(id, 100 + id % 5)).collect();
    let (bytes, drawing) = file_of([(1, "Large", shapes(5_200)), (2, "Small", shapes(10))]);
    let streamed = work::parts_streamed();
    for (what, drawing) in [("as it was read", &drawing), ("made here", &as_if_made_here(&drawing))] {
        let [alone, beside] = work::streaming_from(0, || costs_alone_and_beside(&bytes, drawing));
        assert_eq!(beside, alone, "a drawing {what}");
    }
    assert_eq!(work::parts_streamed() - streamed, 8, "two pages, twice alone and twice beside the drawing");
}

#[test]
fn a_page_read_back_shape_by_shape_says_what_the_file_says_otherwise_wherever_it_stands() {
    let (_, drawing) = file_of([(1, "Large", (1..=3_000).map(|id| a_box(id, id)).collect())]);
    // A shape of the first run and one of the last say another place, and the last shape of the page is the first.
    let mut told = with_one_moved(&with_one_moved(&drawing, 0, 7), 0, 2_900);
    let shapes = &mut Arc::make_mut(told.pages.get_mut(0).unwrap()).shapes;
    let last = shapes.remove(2_999).unwrap();
    shapes.insert(0, last).unwrap();
    let said = write(&told, None).unwrap();
    let streamed = work::parts_streamed();
    let (alone, read) = work::streaming_from(0, || (read(&said, &Limits::default()).unwrap().0, beside(&said, &drawing, u64::MAX).unwrap().doc));
    assert_eq!(work::parts_streamed() - streamed, 2, "the page is read shape by shape, alone and beside the drawing");
    assert_eq!(read.pages, alone.pages, "the model is the one the file reads as alone");
    let held = |id: u32| drawing.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
    let own: Vec<u32> = read.pages.get(0).unwrap().shapes.iter().filter(|shape| !Arc::ptr_eq(shape, held(shape.id))).map(|shape| shape.id).collect();
    assert_eq!(own, [7, 2_900]);
}

#[test]
fn a_file_that_says_one_cell_otherwise_reads_as_it_says_and_shares_every_other_shape() {
    let (_, drawing) = a_file();
    let said = write(&with_one_moved(&drawing, 1, 7), None).unwrap();
    let alone = read(&said, &Limits::default()).unwrap().0;
    let read = beside(&said, &drawing, u64::MAX).unwrap().doc;
    assert_eq!(read.pages, alone.pages, "the model is the one the file reads as alone");
    let own: Vec<(u32, u32)> = read
        .pages
        .iter()
        .zip(drawing.pages.iter())
        .flat_map(|(page, held)| page.shapes.iter().zip(held.shapes.iter()).filter(|(a, b)| !Arc::ptr_eq(a, b)).map(|(shape, _)| (page.id, shape.id)))
        .collect();
    assert_eq!(own, [(2, 7)]);
    let moved = read.pages.get(1).unwrap().shapes.iter().find(|shape| shape.id == 7).unwrap();
    assert_eq!(moved.sheet.cell("PinX").and_then(|cell| cell.value.as_ref()).map(Value::text), Some("77"));
}

#[test]
fn a_file_whose_pages_hold_more_of_their_own_than_there_is_room_for_is_refused_for_memory() {
    let (_, drawing) = a_file();
    let said = write(&with_one_moved(&drawing, 1, 7), None).unwrap();
    let refused = beside(&said, &drawing, 100).map(|read| read.doc.pages.len()).unwrap_err();
    assert!(matches!(refused, VsdxError::Limit { kind: LimitKind::Memory, .. }), "{refused}");
    assert!(crate::write::read_back_failed(refused).is_for_the_check());
    assert!(beside(&said, &drawing, 8_192).is_ok(), "one shape is less than that");
}

#[test]
fn a_page_the_drawing_does_not_have_is_held_as_it_is_read_and_counted() {
    let (bytes, drawing) = a_file();
    let mut fewer = drawing.clone();
    fewer.pages.remove(1);
    let read = beside(&bytes, &fewer, u64::MAX).unwrap().doc;
    assert_eq!(read.pages, drawing.pages);
    assert!(beside(&bytes, &fewer, 1_000).is_err());
}
