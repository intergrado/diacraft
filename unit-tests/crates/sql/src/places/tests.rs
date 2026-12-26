//! The line and the character of a byte.

use super::*;

#[test]
fn lines_and_characters_are_counted_from_one() {
    let text = "a\u{e9}b\r\nc\rd\n";
    let of: Vec<(usize, usize)> = places(text, [0, 1, 3, 6, 7, 8, 9, 99]);
    assert_eq!(of, [(1, 1), (1, 2), (1, 3), (2, 1), (2, 2), (3, 1), (3, 2), (4, 1)]);
    assert_eq!(places("", [0, 0]), [(1, 1), (1, 1)]);
}
