use diacraft_doc::{Cell, CellName, ShapeList, Value};

use super::*;
use crate::{Limits, ReadReport};

const BOX: &str = r#"<draw:rect svg:x="1cm" svg:y="2cm" svg:width="3cm" svg:height="4cm"/>"#;

/// A flat drawing with `pages`, the markup of each.
fn read(pages: &[&str]) -> (Document, ReadReport) {
    let pages: String = pages.iter().map(|page| format!("<draw:page>{page}</draw:page>")).collect();
    let file = format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
            r#"<office:body><office:drawing>{}</office:drawing></office:body></office:document>"#
        ),
        pages
    );
    crate::read(file.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}"))
}

/// What is asked of the first `count` shapes of the first page.
fn scopes(asked: &Asked<'_>, count: u32) -> Vec<Scope> {
    (1..=count).map(|ordinal| asked.scope(PageSource::Page(0), ordinal)).collect()
}

/// Moves the shape at `at` of the first page.
fn move_one(doc: &mut Document, at: usize) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let sheet = &mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet;
    Arc::make_mut(sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_number(9.0).unwrap()));
}

/// A shape that the drawing shares with the page that was read is passed over. One that was changed, and one that was taken out, is built for the index.
#[test]
fn the_shapes_that_the_drawing_shares_are_passed_over() {
    let (doc, report) = read(&[&BOX.repeat(4)]);
    let asked = Asked::of(&doc, &report.index);
    assert!(!asked.is_whole());
    assert_eq!(scopes(&asked, 4), [Scope::Skip; 4]);
    let mut edited = doc.clone();
    move_one(&mut edited, 1);
    Arc::make_mut(edited.pages.get_mut(0).unwrap()).shapes.remove(3);
    assert_eq!(scopes(&Asked::of(&edited, &report.index), 4), [Scope::Skip, Scope::Note, Scope::Skip, Scope::Note]);
    let mut none = doc;
    none.pages.remove(0);
    assert_eq!(scopes(&Asked::of(&none, &report.index), 4), [Scope::Note; 4], "the page was taken out of the drawing");
}

/// Little is kept of the shapes of a page that a save made or changed, whatever the drawing shares with it.
#[test]
fn little_is_kept_of_a_page_as_it_was_saved() {
    let (doc, mut report) = read(&[&BOX.repeat(2), BOX]);
    let page = Arc::clone(doc.pages.get(0).unwrap());
    let entry = report.index.pages_mut().get_mut(0).unwrap();
    *entry = entry.clone().with_saved(page);
    let asked = Asked::of(&doc, &report.index);
    assert_eq!(scopes(&asked, 2), [Scope::Bare { places: false }; 2]);
    assert_eq!(asked.scope(PageSource::Page(1), 1), Scope::Skip);
}

/// Where the shapes of a saved page stand is asked for as soon as the page has a group or a connection, in the file or in the drawing that is saved now.
#[test]
fn the_places_of_a_saved_page_are_asked_for_once_something_ties_its_shapes() {
    let (plain, mut report) = read(&[&BOX.repeat(2)]);
    let grouped = read(&[&format!("{BOX}<draw:g>{BOX}{BOX}</draw:g>")]).0;
    let mut glued = plain.clone();
    let page = Arc::make_mut(glued.pages.get_mut(0).unwrap());
    let ends = (page.shapes.get(0).unwrap().id, page.shapes.get(1).unwrap().id);
    page.connects.push(diacraft_doc::Connect { from_sheet: ends.0, to_sheet: ends.1, ..Default::default() });
    let entry = report.index.page(0).unwrap().clone();
    let id = entry.page_id().unwrap();
    for (what, saved, now, places) in [
        ("plain shapes", &plain, &plain, false),
        ("a group in the file", &grouped, &plain, true),
        ("a group made since", &plain, &grouped, true),
        ("a connection made since", &plain, &glued, true),
        ("a connection taken away since", &glued, &plain, true),
    ] {
        *report.index.pages_mut().get_mut(0).unwrap() = entry.clone().with_saved(Arc::clone(saved.pages.get(0).unwrap()));
        let mut now = now.clone();
        Arc::make_mut(now.pages.get_mut(0).unwrap()).id = id;
        assert_eq!(scopes(&Asked::of(&now, &report.index), 1), [Scope::Bare { places }], "{what}");
    }
}

/// No shape is passed over once a save changed a style or a layer that it is read by, nor one of two shapes with one `ID`.
#[test]
fn a_shape_that_the_index_cannot_tell_is_built() {
    let (mut doc, mut report) = read(&[&BOX.repeat(3)]);
    let entry = report.index.pages_mut().get_mut(0).unwrap();
    entry.read_mut().beside_changed = true;
    assert_eq!(scopes(&Asked::of(&doc, &report.index), 3), [Scope::Note; 3]);
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let twin = page.shapes.get(0).unwrap().id;
    Arc::make_mut(page.shapes.get_mut(1).unwrap()).id = twin;
    let page: &Page = page;
    let entry = PageShapes::from_parts(PageSource::Page(0), report.index.page(0).unwrap().ordinal_map().clone(), Vec::new(), 3, 3);
    let last = entry.ordinal(page.shapes.get(2).unwrap().id).unwrap();
    assert_eq!(shared_shapes(&entry, page, Some(page)), HashSet::from([last]));
}

/// The file is read whole where the index does not go with its bytes or does not hold a page of it, and where a test asks for it.
#[test]
fn a_file_whose_pages_are_not_held_is_read_whole() {
    let (doc, report) = read(&[BOX, BOX]);
    assert!(holds_every_page(&report.index));
    let mut index = report.index.clone();
    index.let_go_of_pages_as_read();
    assert!(!holds_every_page(&index) && Asked::of(&doc, &index).is_whole());
    assert_eq!(scopes(&Asked::of(&doc, &index), 1), [Scope::Keep]);
    let unnamed = ShapeIndex::from_pages((0..2).filter_map(|at| report.index.page(at).cloned()).collect(), *report.index.read_cost());
    assert!(!holds_every_page(&unnamed), "an index that goes with no bytes");
    assert!(crate::test_support::whole_reads::of(|| Asked::of(&doc, &report.index).is_whole()));
    assert!(!Asked::of(&doc, &report.index).is_whole());
}

/// Two entries are of one page when each element has the same number, is kept or not in both, and is the figure of the same group.
#[test]
fn an_entry_of_other_elements_is_not_alike() {
    let entry =
        |ids: &[(u32, u32)], kept: Vec<u32>, elements| PageShapes::from_parts(PageSource::Page(0), ids.iter().copied().collect(), kept, elements, 9);
    let one = entry(&[(1, 1), (2, 2)], vec![3], 3);
    assert!(are_alike(&one, &one.clone()));
    for other in [
        entry(&[(1, 1), (2, 2)], vec![3], 4),
        entry(&[(1, 1), (2, 2)], vec![], 3),
        entry(&[(1, 2), (2, 1)], vec![3], 3),
        entry(&[(1, 1), (5, 2)], vec![3], 3),
        entry(&[(1, 1), (2, 2)], vec![3], 3).with_faces(vec![(3, 1)]),
    ] {
        assert!(!are_alike(&one, &other), "{other:?}");
    }
}

/// The figures of a page take the place of what this read of it cost, and the largest shape and the most nodes of trees held at once are the larger of the two.
#[test]
fn a_page_costs_what_the_read_of_the_whole_of_it_did() {
    let cost =
        ReadCost { items: 100, media_bytes: 50, tree_nodes: 70, shape_items: 60, largest_shape_items: 9, inflated_bytes: 5, ..ReadCost::default() };
    let read = PageRead { items: 30, let_go: 20, largest: 9, tree_nodes: 60, media_bytes: 0, beside_changed: false };
    let whole = PageRead { items: 90, let_go: 70, largest: 40, tree_nodes: 105, media_bytes: 25, beside_changed: false };
    let wanted = ReadCost { items: 160, media_bytes: 75, tree_nodes: 105, shape_items: 110, largest_shape_items: 40, ..cost };
    assert_eq!(with_page(cost, read, whole), wanted);
    assert_eq!(with_page(cost, whole, whole), ReadCost { largest_shape_items: 40, tree_nodes: 105, ..cost });
    let most = PageRead { items: u64::MAX, let_go: u64::MAX, ..whole };
    assert!(with_page(cost, read, most).items >= u64::MAX - 30, "a sum past the largest number does not start again");
}

/// What this read paid for a shape of a page as it was read is not what a read of the whole file pays: the largest shape is one of the other pages, or of none.
#[test]
fn the_largest_shape_is_not_one_of_a_page_as_it_was_read() {
    let (doc, report) = read(&[BOX, BOX]);
    let mut index = report.index.clone();
    let mut asked = Asked::of(&doc, &report.index);
    for (entry, largest) in index.pages_mut().iter_mut().zip([9, 4]) {
        entry.read_mut().largest = largest;
    }
    assert_eq!([12, 9].map(|largest| asked.largest_beside_the_pages_as_read(&index, largest)), [12, 0], "both pages are as they were read");
    asked.pages.insert(PageSource::Page(1), OfPage::Saved { page: doc.pages.get(1).unwrap(), places: false });
    assert_eq!([12, 9].map(|largest| asked.largest_beside_the_pages_as_read(&index, largest)), [12, 4], "the second was saved");
}

/// A read that put markers among the shapes of a page walked them, one item each, and one that passed over the shapes walked none.
#[test]
fn the_walk_that_puts_markers_back_is_charged_for_the_shapes_passed_over() {
    let (doc, _) = read(&[&BOX.repeat(4)]);
    let whole = Page::clone(doc.pages.get(0).unwrap());
    let mut passed_over = whole.clone();
    passed_over.shapes = ShapeList::new();
    assert_eq!(items_of_the_markers(&passed_over, &whole), 0, "no marker was put back");
    let mut marker = Shape::clone(whole.shapes.get(0).unwrap());
    marker.del = true;
    let marked = |page: &Page| {
        let mut page = page.clone();
        page.push_shape(Arc::new(marker.clone()));
        page
    };
    assert_eq!(items_of_the_markers(&marked(&passed_over), &marked(&whole)), 4);
    assert_eq!(items_of_the_markers(&marked(&whole), &marked(&whole)), 0, "a read of the whole page");
}
