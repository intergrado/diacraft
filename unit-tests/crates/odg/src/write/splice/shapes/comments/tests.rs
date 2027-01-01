//! The count of a page's annotation elements, taken when one of them is to be taken out.

use super::{CommentEdit, check_count};
use crate::write::WriteError;

fn edit(remove: Vec<u32>, total: u32) -> CommentEdit {
    CommentEdit { remove, total, list: Vec::new() }
}

#[test]
fn a_page_with_one_annotation_too_few_and_one_to_take_out_is_refused() {
    let checked = check_count(1, &edit(vec![0], 2));
    assert!(matches!(checked, Err(WriteError::Mismatch(_))), "{checked:?}");
}

#[test]
fn a_page_with_nothing_to_take_out_needs_no_count() {
    assert!(check_count(0, &edit(Vec::new(), 1)).is_ok());
}
