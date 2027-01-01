use super::*;

fn row(id: u32, parent: Option<u32>, author: &str) -> Row {
    Row {
        id,
        parent,
        page: 1,
        shape: None,
        author: author.to_owned(),
        initials: author.to_owned(),
        text: "t".to_owned(),
        date: String::new(),
        edited: false,
        done: false,
        anchor: (0.0, 0.0),
        head: None,
        gone: false,
    }
}

#[test]
fn collapsed_shows_the_comment_that_has_had_expand_comment_and_expanded_every_other() {
    let (one, re) = (row(1, None, "A"), row(3, Some(1), "B"));
    assert!(Filter::Collapsed.shows(&one, Some(1)));
    assert!(!Filter::Collapsed.shows(&re, Some(1)), "a reply counts on its own");
    assert!(!Filter::Collapsed.shows(&one, None));
    assert!(!Filter::Expanded.shows(&one, Some(1)));
    assert!(Filter::Expanded.shows(&re, Some(1)) && Filter::Expanded.shows(&one, None));
    for every in [Filter::All, Filter::Page, Filter::Recent] {
        assert!(every.shows(&one, Some(1)), "{every:?}");
    }
}

#[test]
fn an_authors_entry_shows_that_authors_comments_and_replies_alone() {
    let by_b = Filter::By(Author { name: "B".to_owned(), initials: "B".to_owned() });
    assert!(!by_b.shows(&row(1, None, "A"), None), "not the comment a reply of B answers");
    assert!(by_b.shows(&row(3, Some(1), "B"), None));
}

#[test]
fn page_lists_the_threads_of_the_page_on_view_and_the_others_those_they_show_something_of() {
    let one = row(1, None, "A");
    assert!(Filter::Page.lists(&one, false, Some(1)) && !Filter::Page.lists(&one, true, Some(2)));
    assert!(Filter::Collapsed.lists(&one, true, Some(2)), "whatever page shows");
    assert!(!Filter::Collapsed.lists(&one, false, Some(1)));
}
