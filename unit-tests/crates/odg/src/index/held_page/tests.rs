use super::*;

/// Two pages as saved are one page or are not equal. What a page as read holds is no part of the comparison, and which of the two a page is always is.
#[test]
fn pages_as_saved_are_compared_by_pointer_and_pages_as_read_are_left_out() {
    let (page, other) = (Arc::new(Page::new(0, "a")), Arc::new(Page::new(0, "a")));
    let (read, saved) = (|page: &Arc<Page>| HeldPage::AsRead(Arc::clone(page)), |page: &Arc<Page>| HeldPage::AsSaved(Arc::clone(page)));
    assert_eq!(saved(&page), saved(&page));
    assert_ne!(saved(&page), saved(&other), "another page that reads alike");
    assert_eq!(read(&page), read(&Arc::new(Page::new(1, "b"))), "the drawings of the two reads are compared for that");
    assert_ne!(read(&page), saved(&page));
    assert_ne!(saved(&page), read(&page));
}

#[test]
fn a_held_page_gives_its_page_and_says_whether_a_save_had_it() {
    let page = Arc::new(Page::new(0, "a"));
    let (read, saved) = (HeldPage::AsRead(Arc::clone(&page)), HeldPage::AsSaved(Arc::clone(&page)));
    assert!(Arc::ptr_eq(read.page(), &page) && Arc::ptr_eq(saved.page(), &page));
    assert!(read.as_saved().is_none() && saved.as_saved().is_some_and(|held| Arc::ptr_eq(held, &page)));
}

/// A report prints which page it holds and not what is on it, which may be a large drawing.
#[test]
fn a_held_page_is_printed_by_its_id() {
    let page = Arc::new(Page::new(7, "words of the page"));
    assert_eq!(format!("{:?} {:?}", HeldPage::AsRead(Arc::clone(&page)), HeldPage::AsSaved(page)), "AsRead(7) AsSaved(7)");
}
