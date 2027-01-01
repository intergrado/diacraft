//! How an entry names its element.

use diacraft_bpsim::Key;
use proptest::prelude::*;

fn key() -> impl Strategy<Value = Key> {
    prop_oneof![
        (any::<u32>(), any::<u32>()).prop_map(|(page, id)| Key::Shape { page, id }),
        any::<u32>().prop_map(Key::Page),
        any::<u32>().prop_map(Key::Resource),
        (any::<u32>(), any::<u32>(), any::<u32>()).prop_map(|(page, id, resource)| Key::Role { page, id, resource }),
    ]
}

#[test]
fn the_keys_of_the_vector_are_told_apart() {
    let rows = [
        ("p0.s2", Some(Key::Shape { page: 0, id: 2 })),
        ("p0.s99", Some(Key::Shape { page: 0, id: 99 })),
        ("p5.s1", Some(Key::Shape { page: 5, id: 1 })),
        ("p0.s2.r9", Some(Key::Role { page: 0, id: 2, resource: 9 })),
        ("p0.s02", None),
        ("r8", Some(Key::Resource(8))),
        ("x", None),
    ];
    for (text, expected) in rows {
        assert_eq!(Key::read(text), expected, "{text}");
    }
}

proptest! {
    #[test]
    fn a_key_written_and_read_again_is_the_same(key in key()) {
        prop_assert_eq!(Key::read(&key.to_string()), Some(key));
    }

    #[test]
    fn a_text_that_is_a_key_is_the_one_spelling_of_it(text in "[pr]?[0-9]{0,11}(\\.[sr]?[0-9]{0,3}){0,3}") {
        if let Some(key) = Key::read(&text) {
            prop_assert_eq!(key.to_string(), text);
        }
    }
}
