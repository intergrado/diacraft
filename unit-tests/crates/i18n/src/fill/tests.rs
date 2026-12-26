use super::filled;

#[test]
fn each_place_takes_its_words() {
    assert_eq!(filled("{name} was not printed to {to}.", &[("name", "plan"), ("to", "Office")]), "plan was not printed to Office.");
}

#[test]
fn a_place_may_be_used_twice_and_another_order_is_fine() {
    assert_eq!(filled("{b}{a}{b}", &[("a", "1"), ("b", "2")]), "212");
}

#[test]
fn what_looks_like_a_place_in_the_words_is_left_as_it_is() {
    assert_eq!(filled("{name}: {why}", &[("name", "{why}"), ("why", "locked")]), "{why}: locked");
}

#[test]
fn a_place_with_no_words_stays() {
    assert_eq!(filled("{a} {b}", &[("a", "1")]), "1 {b}");
}

#[test]
fn a_brace_with_no_end_stays() {
    assert_eq!(filled("a { b", &[("b", "1")]), "a { b");
}
