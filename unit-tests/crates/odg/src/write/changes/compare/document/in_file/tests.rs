use super::*;
use crate::index::PageSource;

/// An entry whose shapes have the numbers `ids`, in the order of their elements.
fn page(ids: &[u32]) -> PageShapes {
    let ordinals = (1..).zip(ids).map(|(ordinal, id)| (*id, ordinal)).collect();
    PageShapes::from_parts(PageSource::Page(0), ordinals, Vec::new(), u32::try_from(ids.len()).unwrap(), 9)
}

/// The numbers that the read has for the shapes `saved` of the page compared with.
fn read_as(read: &PageShapes, saved: &[u32]) -> Vec<Option<u32>> {
    let found = InFile::of_saved(read, &page(saved), &mut WriteWork::default());
    saved.iter().map(|id| found.read_as(*id)).collect()
}

#[test]
fn a_shape_is_found_by_its_element() {
    let read = page(&[1, 2, 3]);
    assert_eq!(read_as(&read, &[1, 2, 3]), [Some(1), Some(2), Some(3)]);
    assert_eq!(read_as(&read, &[2, 3, 7]), [Some(1), Some(2), Some(3)]);
    assert_eq!(read_as(&read, &[3, 1, 2]), [Some(1), Some(2), Some(3)]);
    // The read has no shape for the last element.
    assert_eq!(read_as(&read, &[2, 3, 7, 1]), [Some(1), Some(2), Some(3), None]);
}

#[test]
fn what_the_read_says_is_said_of_the_shape_and_of_no_other() {
    let mut read = page(&[1, 2]);
    read.note_tier2(1);
    read.note_top_words(1);
    read.note_default_margins(2, 5);
    read.note_stale(2, vec![Key::Text], None);
    let saved = page(&[2, 3]);
    let found = InFile::of_saved(&read, &saved, &mut WriteWork::default());
    assert_eq!([2, 3].map(|id| (found.has_tier2(id), found.has_top_words(id))), [(true, true), (false, false)]);
    assert_eq!([2, 3].map(|id| (found.default_margins(id), found.stale(id).len())), [(0, 0), (5, 1)]);
    let as_read = InFile::as_read(&read);
    assert_eq!([1, 2].map(|id| (as_read.has_tier2(id), as_read.default_margins(id))), [(true, 0), (false, 5)]);
}
