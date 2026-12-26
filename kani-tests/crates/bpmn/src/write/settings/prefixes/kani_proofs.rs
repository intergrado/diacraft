//! Which prefixes count as made for an attribute.

use super::is_made;

/// Any prefix of up to four bytes: `ns1` to `ns7` are made, and nothing else is.
#[kani::proof]
#[kani::unwind(6)]
fn the_made_prefixes_are_ns1_to_ns7() {
    let raw: [u8; 4] = kani::any();
    let length: usize = kani::any_where(|length: &usize| *length <= 4);
    let Ok(prefix) = std::str::from_utf8(&raw[..length]) else { return };
    let is_one = matches!(&raw[..length], [b'n', b's', b'1'..=b'7']);
    assert!(is_made(prefix) == is_one);
    kani::cover!(is_one && raw[2] == b'7', "the last");
    kani::cover!(length == 4 && raw[0] == b'n' && raw[1] == b's' && raw[2] == b'1' && raw[3] == b'0', "one more");
}
