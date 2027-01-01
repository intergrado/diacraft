//! `ParseOptions::allow_legacy_encodings`: a document that declares a name of Windows-1252, `ISO-8859-1` and `latin1` among them, is read as Windows-1252 when the caller asks for it, and is refused, as it
//! always was, when it does not. The first bytes alone decide.

use diacraft_container::Work;
use diacraft_container::XmlLimits;
use diacraft_container::xml::{
    ParseOptions, ParseSize, XmlError, XmlText, counted_bytes, declares_windows_1252, parse_size, parse_size_with, parse_with_options, text_length,
};

fn asked() -> ParseOptions {
    ParseOptions { allow_legacy_encodings: true, ..ParseOptions::default() }
}

fn document(encoding: &str, body: &[u8]) -> Vec<u8> {
    [format!("<?xml version=\"1.0\" encoding=\"{encoding}\"?><a>").as_bytes(), body, b"</a>"].concat()
}

fn text(bytes: &[u8], options: ParseOptions) -> Result<String, XmlError> {
    parse_with_options(bytes, &XmlLimits::default(), options, &mut Work::default()).map(|root| root.text())
}

#[test]
fn every_byte_is_the_character_of_windows_1252() {
    // The three kinds of byte: ASCII, those of Latin-1 by their number, and the 32 of the table, five of which it leaves open.
    let body = b"A \xe9\xdf\xff \x80\x96\x9f \x81\x8d\x8f\x90\x9d";
    let read = text(&document("windows-1252", body), asked()).unwrap();
    assert_eq!(read, "A éßÿ €–Ÿ \u{81}\u{8d}\u{8f}\u{90}\u{9d}");
    let names = "ansi_x3.4-1968 ascii cp1252 cp819 csisolatin1 ibm819 iso-8859-1 iso-ir-100 iso8859-1 iso88591 iso_8859-1 iso_8859-1:1987 l1 latin1 us-ascii x-cp1252";
    for encoding in names.split(' ').chain(["WINDOWS-1252", "ISO-8859-1", "Latin1"]) {
        assert_eq!(text(&document(encoding, body), asked()).unwrap(), read, "{encoding}");
    }
    // A byte that XML 1.0 does not allow stays refused.
    assert_eq!(text(&document("latin1", b"\x01"), asked()).unwrap_err().class(), "xml_malformed");
}

#[test]
fn it_is_read_only_when_asked_and_only_from_the_first_bytes() {
    let bytes = document("windows-1252", b"\xe9");
    assert_eq!(text(&bytes, ParseOptions::default()).unwrap_err().class(), "xml_malformed");
    assert!(declares_windows_1252(&bytes) && XmlText::new(&bytes).is_err() && XmlText::new_with(&bytes, asked()).is_ok());
    let marked = [b"\xEF\xBB\xBF".as_slice(), &document("windows-1252", b"a")].concat();
    assert!(!declares_windows_1252(&marked));
    assert_eq!(text(&marked, asked()).unwrap_err().class(), "xml_malformed", "the mark says UTF-8");
    let wide: Vec<u8> =
        [0xFF, 0xFE].into_iter().chain("<?xml version=\"1.0\" encoding=\"latin1\"?><a/>".encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert!(!declares_windows_1252(&wide) && text(&wide, asked()).is_err());
    // Names of other encodings, and a document that names none, are read as before.
    for encoding in ["latin2", "windows-1251", "ISO-8859-15"] {
        assert!(!declares_windows_1252(&document(encoding, b"a")), "{encoding}");
    }
    assert!(text(b"<a>\xe9</a>", asked()).is_err());
    assert!(text(&document("UTF-8", b"\xe9"), asked()).is_err());
    assert_eq!(text(b"<a>\xc3\xa9</a>", asked()).unwrap(), "é");
}

#[test]
fn its_length_and_the_places_in_it_are_those_of_its_text() {
    let bytes = document("latin1", b"\x80\x80");
    let longer = bytes.len() as u64 + 4;
    assert_eq!(text_length(&bytes, asked()), longer);
    assert_eq!(text_length(&bytes, ParseOptions::default()), bytes.len() as u64);
    assert_eq!(parse_size_with(&bytes, asked()), ParseSize { text_bytes: longer, copy_bytes: longer });
    assert_eq!(counted_bytes(&bytes, asked()).len() as u64, longer);
    // ASCII is read where it is.
    let ascii = document("latin1", b"a");
    assert_eq!(parse_size_with(&ascii, asked()), ParseSize { text_bytes: ascii.len() as u64, copy_bytes: 0 });
    assert_eq!(counted_bytes(&ascii, asked()).as_ref(), ascii.as_slice());
    // The place of a fault counts the bytes of the text.
    let fault = document("latin1", b"\x80\x80<");
    let XmlError::Malformed { offset, .. } = text(&fault, asked()).unwrap_err() else { panic!("malformed") };
    assert!(offset > fault.len() - 5, "{offset}");
}

#[test]
fn a_size_asked_for_with_no_options_is_never_that_of_less_text_than_is_read() {
    let bytes = document("latin1", b"\x80\x80");
    let text = text_length(&bytes, asked());
    assert_eq!(parse_size(&bytes), ParseSize { text_bytes: text, copy_bytes: text });
    let ascii = document("latin1", b"a");
    assert_eq!(parse_size(&ascii), ParseSize { text_bytes: ascii.len() as u64, copy_bytes: 0 });
}
