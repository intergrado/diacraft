use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Page, Shape, ShapeList, Value};

use super::{HeldByPart, held_by_part, without_shapes};
use crate::model::held_bytes_of;

/// What `doc` holds, for a caller that holds a whole page at a time.
fn by_page(doc: &Document) -> HeldByPart {
    held_by_part(doc, |_| None)
}

/// The most of one page or master.
fn largest(held: &HeldByPart) -> u64 {
    held.at_once.iter().copied().max().unwrap()
}

/// `count` shapes, each with a sheet of its own.
fn shapes(count: u32) -> ShapeList {
    (1..=count)
        .map(|id| {
            let mut shape = Shape::new(id);
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text(&format!("{id}.5"))));
            Arc::new(shape)
        })
        .collect()
}

#[test]
fn a_drawing_is_counted_whole_and_by_its_largest_page_in_one_walk() {
    let mut doc = Document::empty();
    for (id, count) in [(1, 100), (2, 300), (3, 50)] {
        let mut page = Page::new(id, "Page");
        page.shapes = shapes(count);
        doc.pages.push(Arc::new(page));
    }
    let mut master = Master { id: 1, ..Master::default() };
    master.shapes = shapes(10);
    doc.masters.push(Arc::new(master));
    let whole = held_bytes_of([&doc], u64::MAX);
    let held = by_page(&doc);
    // (The heads of the pages are counted once more: a copy of each is what the walk of the shapes stands on.)
    assert!(held.whole >= whole && held.whole < whole + 8_192, "{held:?}, {whole} whole");
    let shapes = held.whole - held.but_shapes;
    assert!(largest(&held) > shapes / 2 && largest(&held) < shapes * 3 / 4, "300 of the 460 shapes are on one page: {held:?}");
}

#[test]
fn a_page_that_holds_the_shapes_of_another_adds_nothing_to_it() {
    let mut doc = Document::empty();
    let list = shapes(200);
    for id in 1..=3 {
        let mut page = Page::new(id, "Page");
        page.shapes = list.clone();
        doc.pages.push(Arc::new(page));
    }
    let held = by_page(&doc);
    assert!(held.whole - held.but_shapes < largest(&held) + 4_096, "the three pages hold one list: {held:?}");
}

/// A caller that holds a run of shapes at a time holds as much of a page of ten runs as of a page of one.
#[test]
fn a_page_held_a_run_at_a_time_holds_its_largest_run() {
    let mut doc = Document::empty();
    for (id, count) in [(1, 1_000), (2, 100), (3, 0)] {
        let mut page = Page::new(id, "Page");
        page.shapes = shapes(count);
        doc.pages.push(Arc::new(page));
    }
    let (whole, runs) = (by_page(&doc), held_by_part(&doc, |at| (at == 0).then_some(100)));
    let [all, second, none] = whole.at_once[..] else { panic!("a figure for each page: {whole:?}") };
    let [run, of_the_second, of_none] = runs.at_once[..] else { panic!("a figure for each page: {runs:?}") };
    assert_eq!((second, none), (of_the_second, of_none), "a page that is held whole");
    assert_eq!(none, 0);
    assert!(run.abs_diff(second) < second / 10 && run * 9 < all, "a run of {run} bytes, a page as large of {second}, and ten runs of {all}");
    // What the drawing holds is the same, but for the page that each run is walked on.
    assert!(runs.whole >= whole.whole && runs.whole < whole.whole + whole.whole / 10, "{} and {}", runs.whole, whole.whole);
    assert!(runs.chars.abs_diff(whole.chars) < 1_024 && whole.chars > 0);
}

/// What the caller holds is a copy of its own, whatever the pages of the drawing share.
#[test]
fn a_run_of_shapes_that_the_drawing_holds_elsewhere_is_counted_whole() {
    let mut doc = Document::empty();
    let list = shapes(200);
    for id in 1..=2 {
        let mut page = Page::new(id, "Page");
        page.shapes = list.clone();
        doc.pages.push(Arc::new(page));
    }
    let held = held_by_part(&doc, |_| Some(50));
    assert_eq!(held.at_once[0], held.at_once[1]);
    assert!(held.at_once[0] * 3 < held.whole - held.but_shapes, "{held:?}");
}

#[test]
fn a_drawing_without_its_shapes_has_its_pages_and_masters() {
    let mut doc = Document::empty();
    let mut page = Page::new(1, "Page");
    page.shapes = shapes(3);
    doc.pages.push(Arc::new(page));
    let mut master = Master { id: 4, ..Master::default() };
    master.shapes = shapes(2);
    doc.masters.push(Arc::new(master));
    let heads = without_shapes(&doc);
    assert_eq!((heads.pages.len(), heads.masters.len()), (1, 1));
    assert!(heads.pages.get(0).unwrap().shapes.is_empty() && heads.masters.get(0).unwrap().shapes.is_empty());
    assert_eq!(doc.pages.get(0).unwrap().shapes.len(), 3, "the drawing keeps its own");
}
