use super::*;

#[test]
fn an_anchor_joins_a_prefix_and_numbers_with_hyphens() {
    assert_eq!(Anchor::new("r", &[3, 17]).as_str(), "r-3-17");
    assert_eq!(Anchor::new("page", &[]).as_str(), "page");
    assert_eq!(Anchor::new("x", &[u32::MAX]).as_str(), "x-4294967295");
}

#[test]
fn an_anchor_holds_lower_case_letters_digits_and_hyphens_only() {
    assert_eq!(Anchor::new("Page Ref_É\"<>!", &[]).as_str(), "pageref");
    assert_eq!(Anchor::new("R-2", &[1]).as_str(), "r-2-1");
}

#[test]
fn an_anchor_is_never_empty() {
    assert_eq!(Anchor::new("", &[]).as_str(), "a");
    assert_eq!(Anchor::new("é!", &[1]).as_str(), "a-1");
}
