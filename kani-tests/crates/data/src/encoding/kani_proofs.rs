//! The Windows-1252 reading of a text file, byte by byte. The cap on the decoded text (`with_room`) is one comparison for
//! each character and is out of reach of a bounded input (16 MiB). **Not proved here:** the UTF-16 reading (`utf16`), whose harnesses ran out of memory or past 600 s on four
//! to six free bytes; the unit tests hold it.
use super::*;

/// `windows_1252` of **every** byte: exactly one character, the byte's own below 0x80 and from 0xA0; from 0x80 to 0x9F one of the five the code page leaves unassigned
/// (read as the control character of the same number) or a printable character from U+0152 on, never a control.
#[kani::proof]
#[kani::unwind(4)]
fn every_byte_of_windows_1252_is_one_character_and_a_printable_one_where_the_code_page_assigns_it() {
    let byte: u8 = kani::any();
    let read = windows_1252(&[byte], MAX_TABLE_TEXT_BYTES);
    assert!(read.is_ok());
    let Ok(text) = read else { return };
    let mut chars = text.chars();
    let first = chars.next();
    assert!(chars.next().is_none());
    let Some(c) = first else { return };
    assert!(text.len() == c.len_utf8());
    let unassigned = matches!(byte, 0x81 | 0x8D | 0x8F | 0x90 | 0x9D);
    if !(0x80..0xA0).contains(&byte) || unassigned {
        assert!(u32::from(c) == u32::from(byte));
    } else {
        assert!(u32::from(c) >= 0x152 && !c.is_control());
    }
    kani::cover!(c == '\u{20AC}', "the euro sign of byte 0x80");
    kani::cover!(unassigned, "an unassigned byte");
    kani::cover!(byte == 0xFF, "y with diaeresis");
}

/// `windows_1252` of **every** three bytes: the text of each byte read alone, one after another, so no byte changes how another is read.
#[kani::proof]
#[kani::unwind(11)]
fn three_bytes_of_windows_1252_are_read_each_on_its_own() {
    let bytes: [u8; 3] = kani::any();
    let read = windows_1252(&bytes, MAX_TABLE_TEXT_BYTES);
    assert!(read.is_ok());
    let Ok(text) = read else { return };
    let mut alone = String::new();
    for b in bytes {
        let Ok(one) = windows_1252(&[b], MAX_TABLE_TEXT_BYTES) else { return };
        alone.push_str(&one);
    }
    assert!(text == alone);
    kani::cover!(text.len() == 9, "three characters of three bytes each");
    kani::cover!(text.len() == 3, "three ASCII characters");
}
