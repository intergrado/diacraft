//! The encodings other than Windows-1252 whose lower half is ASCII, under `ParseOptions::allow_legacy_encodings`: a document that declares one is read where every byte is plain
//! ASCII, and is refused in words that name the encoding where one is not.

use diacraft_container::xml::{ParseOptions, XmlError, is_legacy_encoding, parse_with_options, unread_encoding};
use diacraft_container::{Work, XmlLimits};

/// A label of each family, and the name that is said of it.
const LABELS: [(&str, &str); 14] = [
    ("iso-8859-2", "ISO-8859-2"),
    ("latin2", "ISO-8859-2"),
    ("ISO-8859-15", "ISO-8859-15"),
    ("Windows-1251", "windows-1251"),
    ("cp1250", "windows-1250"),
    ("KOI8-R", "KOI8-R"),
    ("koi8-u", "KOI8-U"),
    ("GB2312", "GBK"),
    ("gbk", "GBK"),
    ("GB18030", "gb18030"),
    ("Big5", "Big5"),
    ("Shift_JIS", "Shift_JIS"),
    ("EUC-JP", "EUC-JP"),
    ("euc-kr", "EUC-KR"),
];

fn asked() -> ParseOptions {
    ParseOptions { allow_legacy_encodings: true, ..ParseOptions::default() }
}

fn document(encoding: &str, body: &[u8]) -> Vec<u8> {
    [format!("<?xml version=\"1.0\" encoding=\"{encoding}\"?><a>").as_bytes(), body, b"</a>"].concat()
}

fn parsed(bytes: &[u8], options: ParseOptions) -> Result<String, XmlError> {
    parse_with_options(bytes, &XmlLimits::default(), options, &mut Work::default()).map(|root| root.text())
}

#[test]
fn a_file_of_plain_ascii_that_declares_one_is_read() {
    for (label, _) in LABELS {
        let bytes = document(label, b"plain");
        assert_eq!(parsed(&bytes, asked()).unwrap(), "plain", "{label}");
        assert!(parsed(&bytes, ParseOptions::default()).is_err(), "{label}: off by default");
        assert!(unread_encoding(&bytes, asked()).is_none(), "{label}");
        assert!(is_legacy_encoding(label), "{label}");
    }
}

#[test]
fn a_file_with_a_letter_past_ascii_is_refused_in_words_that_name_the_encoding() {
    for (label, name) in LABELS {
        let bytes = document(label, b"\xc0\xc1");
        assert_eq!(unread_encoding(&bytes, asked()), Some(name), "{label}");
        let error = parsed(&bytes, asked()).unwrap_err();
        assert_eq!(error.class(), "xml_malformed", "{label}");
        let words = error.to_string();
        assert!(words.contains(&format!("written in {name},")) && words.contains("save it as UTF-8"), "{label}: {words}");
        // Bytes that happen to be UTF-8 are no better: the file says they are something else.
        assert!(parsed(&document(label, "\u{e9}".as_bytes()), asked()).is_err(), "{label}");
    }
}

#[test]
fn only_a_name_of_the_list_is_repeated() {
    let bytes = document("x-my-own-encoding", b"\xc0");
    assert!(unread_encoding(&bytes, asked()).is_none());
    assert!(!parsed(&bytes, asked()).unwrap_err().to_string().contains("x-my-own"), "a stranger's name is not said");
    // Nothing is said where nothing was asked for.
    assert!(unread_encoding(&document("latin2", b"\xc0"), ParseOptions::default()).is_none());
}

#[test]
fn what_is_no_such_encoding_stays_refused() {
    for label in ["UTF-7", "ISO-2022-JP", "ISO-2022-KR", "IBM037", "UTF-32", "UTF-16", "hz-gb-2312"] {
        assert!(parsed(&document(label, b"plain"), asked()).is_err(), "{label}");
        assert!(!is_legacy_encoding(label), "{label}");
    }
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend("<?xml version=\"1.0\" encoding=\"latin2\"?><a/>".encode_utf16().flat_map(u16::to_le_bytes));
    assert!(parsed(&utf16, asked()).is_err());
    let marked = [b"\xEF\xBB\xBF".as_slice(), &document("latin2", b"plain")].concat();
    assert!(parsed(&marked, asked()).is_err(), "the mark says UTF-8");
}
