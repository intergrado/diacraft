use super::*;

#[test]
fn the_users_of_a_master_are_counted_in_words() {
    let only = |shapes, styles, pages, masters, graphics| Use { shapes, styles, pages, masters, document: 0, graphics, by_name: false };
    assert_eq!(users(only(1, 0, 0, 0, 0)), "1 shape");
    assert_eq!(users(only(12, 0, 0, 0, 0)), "12 shapes");
    assert_eq!(users(only(0, 1, 0, 0, 0)), "1 style");
    assert_eq!(users(only(2, 3, 0, 0, 0)), "2 shapes and 3 styles");
    assert_eq!(users(only(0, 0, 1, 0, 0)), "1 page");
    assert_eq!(users(only(0, 0, 0, 2, 0)), "2 masters");
    assert_eq!(users(only(0, 0, 0, 0, 1)), "1 data graphic");
    assert_eq!(users(only(2, 1, 1, 0, 3)), "2 shapes, 1 style, 1 page and 3 data graphics");
}
