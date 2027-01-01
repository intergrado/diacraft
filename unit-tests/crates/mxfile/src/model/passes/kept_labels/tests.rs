use super::{KeptLabels, says_html};
use crate::limits::{MAX_KEPT_LABEL_BYTES, MAX_KEPT_LABELS_BYTES};

#[test]
fn a_label_past_its_own_limit_takes_nothing() {
    let mut kept = KeptLabels::default();
    assert!(!kept.take(MAX_KEPT_LABEL_BYTES + 1));
    assert!(kept.take(MAX_KEPT_LABEL_BYTES));
}

#[test]
fn past_the_limit_of_the_drawing_no_label_is_kept() {
    let mut kept = KeptLabels::default();
    for _ in 0..MAX_KEPT_LABELS_BYTES / MAX_KEPT_LABEL_BYTES {
        assert!(kept.take(MAX_KEPT_LABEL_BYTES));
    }
    assert!(!kept.take(1), "the drawing is full");
    assert!(!kept.take(0), "and stays so");
}

#[test]
fn the_last_html_key_of_a_style_says_what_the_label_is() {
    assert!(says_html("rounded=0;html=1;"));
    assert!(!says_html("html=1;html=0;"));
    assert!(!says_html("html=none;"));
    assert!(!says_html("rounded=0;xhtml=1;"));
}
