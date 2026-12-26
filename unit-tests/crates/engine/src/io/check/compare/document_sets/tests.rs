//! The check after a save on the properties of the validation: a `ShowIgnored` left out is 0, and a time that ends in `Z` is the time with no zone, as the writer of a `.vsdx` writes both.

use std::sync::Arc;

use diacraft_doc::{Document, Properties};

use crate::io::check::{Class, Outcome, compare};

fn with(show_ignored: Option<bool>, time: &str) -> Document {
    let mut doc = Document::new_blank();
    Arc::make_mut(&mut doc.validation).properties = Some(Properties { last_validated: Some(Arc::from(time)), show_ignored });
    doc
}

/// How many losses of data kept beside the cells the check tells of.
fn kept_losses(before: &Document, after: &Document) -> u64 {
    match compare(before, after, false) {
        Outcome::Checked(checked) => checked.classes.iter().filter(|d| d.class == Class::KeptData).map(|d| d.count).sum(),
        Outcome::Unchecked(why) => panic!("the check did not finish: {why}"),
    }
}

#[test]
fn a_file_that_says_show_ignored_0_and_a_time_with_no_zone_holds_what_the_drawing_says() {
    assert_eq!(kept_losses(&with(None, "2026-12-24T17:29:58Z"), &with(Some(false), "2026-12-24T17:29:58")), 0);
}

#[test]
fn another_time_and_show_ignored_1_are_still_told() {
    let before = with(None, "2026-12-24T17:29:58");
    assert_eq!(kept_losses(&before, &with(Some(true), "2026-12-24T17:29:58")), 1);
    assert_eq!(kept_losses(&before, &with(Some(false), "2026-12-24T17:30:00")), 1);
}
