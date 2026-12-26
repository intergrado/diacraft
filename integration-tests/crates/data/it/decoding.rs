//! The text of a file whatever its bytes: what a table refuses, a script reads with U+FFFD in the place.

use std::borrow::Cow;

use diacraft_data::{Decoded, Encoding, Error, Format, Source, decode_text};

fn decoded(bytes: &[u8], chosen: Option<Encoding>) -> Decoded<'_> {
    decode_text(bytes, chosen, 1 << 20).unwrap()
}

#[test]
fn the_encoding_is_the_one_chosen_or_the_one_the_bytes_say() {
    let told = |bytes: &[u8]| (decoded(bytes, None).text.into_owned(), decoded(bytes, None).encoding, decoded(bytes, None).guessed);
    assert_eq!(told(b"\xEF\xBB\xBFa"), ("a".to_owned(), Encoding::Utf8, false));
    assert_eq!(told(b"\xFF\xFEa\0"), ("a".to_owned(), Encoding::Utf16, false));
    assert_eq!(told(b"\xFE\xFF\0a"), ("a".to_owned(), Encoding::Utf16, false));
    assert_eq!(told("\u{e9}".as_bytes()), ("\u{e9}".to_owned(), Encoding::Utf8, false));
    assert_eq!(told(b"caf\xE9 \x80"), ("caf\u{e9} \u{20ac}".to_owned(), Encoding::Windows1252, true));
    let chosen = decoded(b"caf\xE9", Some(Encoding::Windows1252));
    assert_eq!((chosen.text.as_ref(), chosen.guessed), ("caf\u{e9}", false));
    assert!(matches!(decoded(b"plain", None).text, Cow::Borrowed("plain")), "text that is there already is not copied");
}

#[test]
fn bytes_that_are_not_valid_are_counted_with_their_places() {
    let of = |bytes: &[u8], chosen| {
        let found = decoded(bytes, chosen);
        (found.text.into_owned(), found.invalid, found.invalid_at)
    };
    assert_eq!(of(b"a\xE9b\xFF\xFF\xC3", Some(Encoding::Utf8)), ("a\u{fffd}b\u{fffd}\u{fffd}\u{fffd}".to_owned(), 4, vec![1, 5, 8, 11]));
    assert_eq!(of(b"\xEF\xBB\xBF\xE2\x82", None), ("\u{fffd}".to_owned(), 1, vec![0]), "a sequence cut short is one place");
    assert_eq!(of(b"\x00\xD8x\0y", Some(Encoding::Utf16)), ("\u{fffd}x\u{fffd}".to_owned(), 2, vec![0, 4]));
    assert_eq!(of("\u{fffd}".as_bytes(), None), ("\u{fffd}".to_owned(), 0, vec![]), "one that the file holds is no fault");
    let many = of(&[0xFF; 100], Some(Encoding::Utf8));
    assert_eq!((many.1, many.2.len()), (100, Decoded::PLACES_KEPT));
}

#[test]
fn a_text_longer_than_the_limit_is_refused_before_its_memory_is_taken() {
    let limit = |bytes: &[u8], chosen, limit| decode_text(bytes, Some(chosen), limit).map(|found| found.text.len());
    assert_eq!(limit(b"four", Encoding::Utf8, 4).unwrap(), 4);
    assert!(matches!(limit(b"four", Encoding::Utf8, 3), Err(Error::Limit("decoded text bytes"))));
    assert_eq!(limit(b"\x80\x80", Encoding::Windows1252, 6).unwrap(), 6);
    assert!(matches!(limit(b"\x80\x80", Encoding::Windows1252, 5), Err(Error::Limit("decoded text bytes"))));
    assert_eq!(limit(b"\xFFa", Encoding::Utf8, 4).unwrap(), 4);
    assert!(matches!(limit(b"\xFFa", Encoding::Utf8, 3), Err(Error::Limit("decoded text bytes"))));
}

#[test]
fn a_table_that_is_not_valid_is_refused_in_the_words_of_its_encoding() {
    let words = |bytes: &[u8]| Source::open(Format::Csv, bytes).err().map(|error| error.to_string());
    assert_eq!(words(b"\xEF\xBB\xBFa\n\xE9\n").as_deref(), Some("invalid table: the file is not UTF-8 text"));
    assert_eq!(words(b"\xFF\xFEa\0\n").as_deref(), Some("invalid table: incomplete UTF-16 code unit"));
    assert_eq!(words(b"\xFF\xFEa\0\n\0\x00\xD8").as_deref(), Some("invalid table: invalid UTF-16 text"));
    assert_eq!(words(b"\xFF\xFEa\0\n\0b\0"), None);
}
