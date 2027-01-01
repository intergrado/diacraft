use diacraft_container::xml::El;
use diacraft_doc::CellName;

use super::*;
use crate::Limits;
use crate::read::values::cells;

/// A file may have any number of entries for one page, and no one else holds the page's sheet after the first of them: each entry after it must change the sheet where it is.
#[test]
fn an_entry_read_over_a_sheet_no_one_else_holds_copies_nothing() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let entry = El { name: "diacraft:page".to_owned(), attrs: Vec::new(), children: Vec::new() };
    let mut sheet = Arc::new(Sheet::default());
    Arc::make_mut(&mut sheet).cells.insert(CellName::new(CODE), cells::plain(0.0));
    let held = Arc::as_ptr(&sheet);
    sheet_for_entry(&mut r, &entry, &mut sheet, false).unwrap();
    assert_eq!(Arc::as_ptr(&sheet), held, "the sheet is changed where it is");
    assert!(sheet.cells.get(CODE).is_none());
}

/// The sheet the writer compares a page with is another one where it has the code, and the same one where it has none: the markup's own sheet keeps what a read of the markup gives.
#[test]
fn the_sheet_an_entry_is_made_against_leaves_the_markups_as_it_is() {
    let mut markup = Arc::new(Sheet::default());
    assert!(Arc::ptr_eq(&under_entry(&markup, &Sheet::default(), false), &markup), "nothing to take off");
    Arc::make_mut(&mut markup).cells.insert(CellName::new(CODE), cells::plain(0.0));
    let under = under_entry(&markup, &Sheet::default(), false);
    assert!(under.cells.get(CODE).is_none() && markup.cells.get(CODE).is_some());
}

/// The entry of a page says the way its paper is held, also where the layout names the same, and of a page that has none it says so where the layout names one.
#[test]
fn an_entry_says_the_way_of_a_page_and_that_one_is_gone() {
    let (mut markup, mut page) = (Arc::new(Sheet::default()), Sheet::default());
    Arc::make_mut(&mut markup).cells.insert(CellName::new(WAY), cells::plain(2.0));
    let has_way = |page: &Sheet, layout_way: bool| under_entry(&markup, page, layout_way).cells.get(WAY).is_some();
    assert!(has_way(&page, true), "the page has none: the entry is made against the layout's, and says that it is gone");
    assert!(!has_way(&page, false), "a way that the reader worked out of the size is nobody's word");
    page.cells.insert(CellName::new(WAY), cells::plain(2.0));
    assert!(!has_way(&page, true) && !has_way(&page, false), "the page has one: the entry says it, as ever");
}
