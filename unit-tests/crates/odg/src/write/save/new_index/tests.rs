use super::*;

/// A background page that the file lacks has no place to be moved from: what is put in and taken out moves it neither way.
#[test]
fn a_background_page_that_the_file_lacks_is_moved_by_no_master_page() {
    for (inserted, removed) in [(vec![0, 0], vec![]), (vec![], vec![1]), (vec![2], vec![0, 1])] {
        let new = PageShapes::new(PageSource::MasterPage(usize::MAX));
        assert_eq!(shifted(new, &inserted, &removed).source, PageSource::MasterPage(usize::MAX), "{inserted:?} {removed:?}");
    }
}
