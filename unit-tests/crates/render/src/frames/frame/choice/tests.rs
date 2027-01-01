use super::*;

#[test]
fn a_list_of_shapes_is_looked_up_in_any_order_and_with_repeats() {
    let only = Choice::only(&[9, 2, 9, 4]);
    let without = Choice::without(&[9, 2, 9, 4]);
    for id in 0..12 {
        let named = [2, 4, 9].contains(&id);
        assert_eq!(only.takes(id), named, "shape {id} alone");
        assert_eq!(without.takes(id), !named, "the page without shape {id}");
        assert!(Choice::All.takes(id));
    }
    assert!(!Choice::only(&[]).takes(1), "none alone is nothing");
    assert!(Choice::without(&[]).takes(1), "without none is all");
}

#[test]
fn a_background_loses_no_shape_to_a_choice_of_the_page_before_it() {
    assert_eq!(Choice::without(&[1]).of_background(), Choice::All);
    assert_eq!(Choice::only(&[1]).of_background(), Choice::only(&[1]));
    assert!(Choice::only(&[1]).is_some_alone() && !Choice::without(&[1]).is_some_alone() && !Choice::All.is_some_alone());
}
