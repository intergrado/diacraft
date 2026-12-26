use super::*;

/// The pictures that show nothing are counted in the words that are said for none, one, two and a thousand.
#[test]
fn the_pictures_with_no_visible_pixels_are_said_for_each_count() {
    let many = |n: u64| format!("{n} pictures have no visible pixels and show nothing: every pixel is see-through");
    assert_eq!(no_visible_pixels_words(0), many(0));
    assert_eq!(no_visible_pixels_words(1), "1 picture has no visible pixels and shows nothing: every pixel is see-through");
    assert_eq!(no_visible_pixels_words(2), many(2));
    assert_eq!(no_visible_pixels_words(1_000), many(1_000));
}
