use std::sync::Arc;

use super::*;
use crate::PageSource;

/// A page of the file with a shape and a group of one, numbered 1 to 3 as their elements stand, and the index of its reading.
fn page() -> (Page, PageShapes) {
    let mut group = Shape::new(20);
    group.children = [Arc::new(Shape::new(30))].into_iter().collect();
    let mut page = Page::new(0, "p");
    page.shapes = [Arc::new(Shape::new(10)), Arc::new(group)].into_iter().collect();
    let mut index = PageShapes::new(PageSource::Page(0));
    for (ordinal, id) in [(1, 10), (2, 20), (3, 30)] {
        index.note(ordinal, id);
    }
    (page, index)
}

#[test]
fn a_shape_of_the_file_is_found_by_the_ordinal_of_its_element_in_a_group_too() {
    let (page, index) = page();
    let mut work = WriteWork { step_cap: 100, ..WriteWork::default() };
    let mut files = FileShapes::of_page(Some(&page));
    let ids: Vec<Option<u32>> = (1..=4).map(|ordinal| files.at(ordinal, &index, &mut work).unwrap().map(|shape| shape.id)).collect();
    assert_eq!(ids, [Some(10), Some(20), Some(30), None]);
    assert_eq!(work.cells_compared, 3, "the shapes of the page are looked at once");
}

#[test]
fn a_page_that_is_its_own_baseline_is_not_looked_through() {
    let (_, index) = page();
    let mut work = WriteWork::default();
    assert!(FileShapes::of_page(None).at(1, &index, &mut work).unwrap().is_none());
    assert_eq!(work.cells_compared, 0);
}

#[test]
fn a_page_of_more_shapes_than_a_save_may_look_at_is_refused() {
    let (page, index) = page();
    let mut work = WriteWork { step_cap: 2, ..WriteWork::default() };
    let words = FileShapes::of_page(Some(&page)).at(1, &index, &mut work).unwrap_err();
    assert!(matches!(words, WriteError::Limit { .. }), "{words:?}");
}
