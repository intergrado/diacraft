use std::sync::Arc;

use super::*;
use crate::data::comments::{Comment, CommentAuthor, NewComment};
use crate::sheet::raw::RawAttrs;

fn author(id: u32, name: &str) -> CommentAuthor {
    CommentAuthor { id, name: Arc::from(name), initials: Arc::from(name), raw: RawAttrs::new() }
}

fn comment(id: u32, author: u32) -> Comment {
    Comment {
        id,
        parent: None,
        page: 1,
        shape: None,
        author,
        text: Arc::from("t"),
        date: Arc::from("d"),
        edit_date: None,
        done: false,
        raw: RawAttrs::new(),
    }
}

/// A file that lists Ann (1) and Bob (2), who have a comment each, and Dora (3), who has none.
fn read() -> Comments {
    let authors = vec![author(1, "Ann"), author(2, "Bob"), author(3, "Dora")];
    Comments::from_parts(None, RawAttrs::new(), authors, vec![comment(1, 1), comment(2, 2)]).unwrap()
}

fn ids(c: &Comments) -> Vec<u32> {
    c.authors().map(|a| a.id).collect()
}

#[test]
fn the_author_whose_last_comment_is_deleted_is_left_out_of_the_copy_and_stays_in_the_list() {
    let mut list = read();
    assert!(list.as_written().is_none(), "as its file gave it, the list is written as it is");
    assert!(Comments::new().as_written().is_none());
    let listed_alone = Comments::from_parts(None, RawAttrs::new(), vec![author(1, "Ann")], Vec::new()).unwrap();
    assert!(!listed_alone.all_deleted() && listed_alone.as_written().is_none(), "nobody deleted a comment of this list");
    list.remove(1).unwrap();
    let written = list.as_written().expect("Ann has no comment left");
    assert_eq!(ids(&written), [2, 3], "the others keep their numbers, the one listed with no comment among them");
    assert_eq!(written.iter().map(|c| c.author).collect::<Vec<_>>(), [2]);
    assert_eq!(ids(&list), [1, 2, 3], "the list itself is whole");
}

#[test]
fn an_author_added_here_who_has_no_comment_left_is_left_out_and_one_listed_without_comment_stays_after_its_own_is_deleted() {
    let mut list = read();
    let cy = list.author_for("Cy", "Cy").unwrap();
    let of_cy = list.add(NewComment { parent: None, page: 1, shape: None, author: cy, text: Arc::from("t"), date: Arc::from("d") }).unwrap();
    let of_dora = list.add(NewComment { parent: None, page: 1, shape: None, author: 3, text: Arc::from("t"), date: Arc::from("d") }).unwrap();
    list.remove(of_cy).unwrap();
    list.remove(of_dora).unwrap();
    assert_eq!(ids(&list.as_written().expect("Cy has no comment left")), [1, 2, 3]);
}

#[test]
fn with_every_comment_deleted_nothing_of_the_list_is_written_but_the_name_of_its_part() {
    let authors = vec![author(1, "Ann"), author(3, "Dora")];
    let mut list = Comments::from_parts(Some(false), RawAttrs::new(), authors, vec![comment(1, 1)]).unwrap();
    list.part = Some(Arc::from("/visio/comments.xml"));
    list.remove_page(1);
    assert!(list.all_deleted());
    let written = list.as_written().expect("no comment is left");
    assert!(written.all_deleted() && written.is_empty(), "no author, listed with no comment or not, and no setting");
    assert_eq!(written.part, list.part);
    assert_eq!((ids(&list), list.show_tags), (vec![1, 3], Some(false)), "the list itself is whole");
}
