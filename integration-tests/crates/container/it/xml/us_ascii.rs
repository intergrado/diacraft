//! `US-ASCII` under `ParseOptions::allow_legacy_encodings`: a document that declares it is read when the caller asks for it, as browsers read it, and is
//! refused, as every encoding but UTF-8 and UTF-16 always was, when the caller does not.

use diacraft_container::xml::{ParseOptions, PullLimits, XmlError, XmlText, parse_with_options};
use diacraft_container::{Work, XmlLimits};

fn asked() -> ParseOptions {
    ParseOptions { allow_legacy_encodings: true, ..ParseOptions::default() }
}

fn parsed(bytes: &[u8], options: ParseOptions) -> Result<String, XmlError> {
    parse_with_options(bytes, &XmlLimits::default(), options, &mut Work::default()).map(|root| root.name)
}

fn message(e: &XmlError) -> String {
    e.to_string()
}

#[test]
fn us_ascii_is_read_only_when_asked_and_as_windows_1252() {
    let ascii = b"<?xml version=\"1.0\" encoding=\"US-ASCII\"?><a b=\"c\">text &amp; more</a>";
    // Off by default: the declaration is refused as it always was.
    let refused = parsed(ascii, ParseOptions::default()).unwrap_err();
    assert_eq!(refused.class(), "xml_malformed");
    assert!(message(&refused).contains("declared encoding"), "{}", message(&refused));
    assert_eq!(parsed(ascii, ParseOptions { allow_external_doctype: true, ..ParseOptions::default() }).unwrap_err().class(), "xml_malformed");
    assert_eq!(parsed(ascii, asked()).unwrap(), "a");
    // The name of the encoding is matched as every other is: in any case, with the space the declaration may hold.
    for declared in ["us-ascii", "Us-AsCii", "US-ASCII", "ASCII", "ANSI_X3.4-1968"] {
        let doc = format!("<?xml version=\"1.0\" encoding=\"{declared}\"?><a/>");
        assert_eq!(parsed(doc.as_bytes(), asked()).unwrap(), "a", "{declared}");
        assert!(parsed(doc.as_bytes(), ParseOptions::default()).is_err(), "{declared}: off by default");
    }
    // A byte at or above 0x80 is read as Windows-1252 reads it.
    let with_a_byte = b"<?xml version=\"1.0\" encoding=\"US-ASCII\"?><a>caf\xe9 \x80</a>";
    let root = parse_with_options(with_a_byte, &XmlLimits::default(), asked(), &mut Work::default()).unwrap();
    assert_eq!(root.text(), "caf\u{e9} \u{20ac}");
}

#[test]
fn asking_for_us_ascii_changes_no_other_refusal() {
    // Names that only look like one, and encodings whose lower half is not ASCII, are refused. `US-ASCII-X` is a name that only starts with an accepted one; its tail is a
    // letter, as a tail of digits in a string of a test is taken for an id by the tool that makes the public tree, which cuts it off.
    for declared in ["US-ASCII-X", "UTF-7", "UTF-32", "ISO-2022-JP", "utf8"] {
        let doc = format!("<?xml version=\"1.0\" encoding=\"{declared}\"?><a/>");
        assert_eq!(parsed(doc.as_bytes(), asked()).unwrap_err().class(), "xml_malformed", "{declared}");
    }
    assert_eq!(parsed(b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><a>\xc3\xa9</a>", asked()).unwrap(), "a");
    assert_eq!(parsed(b"<a>\xc3\xa9</a>", asked()).unwrap(), "a");
    // Behind a byte order mark, plain ASCII that says it is US-ASCII is read, and any other byte is not.
    let marked = [b"\xEF\xBB\xBF".as_slice(), b"<?xml version=\"1.0\" encoding=\"US-ASCII\"?><a/>"].concat();
    assert_eq!(parsed(&marked, asked()).unwrap(), "a");
    let marked = [b"\xEF\xBB\xBF".as_slice(), b"<?xml version=\"1.0\" encoding=\"US-ASCII\"?><a>\xc3\xa9</a>"].concat();
    assert_eq!(parsed(&marked, asked()).unwrap_err().class(), "xml_malformed");
    // UTF-16 bytes that declare US-ASCII are not US-ASCII.
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend("<?xml version=\"1.0\" encoding=\"US-ASCII\"?><a/>".encode_utf16().flat_map(u16::to_le_bytes));
    assert_eq!(parsed(&utf16, asked()).unwrap_err().class(), "xml_malformed");
    // A DTD is refused whatever else was asked for.
    let dtd = b"<?xml version=\"1.0\" encoding=\"US-ASCII\"?><!DOCTYPE a [<!ENTITY x \"y\">]><a/>";
    assert_eq!(parsed(dtd, asked()).unwrap_err().class(), "xml_entity_refused");
}

#[test]
fn a_stream_reads_us_ascii_as_a_tree_does() {
    let doc = b"<?xml version=\"1.0\" encoding=\"US-ASCII\"?><a><b/></a>";
    let limits = PullLimits { xml: XmlLimits::default(), max_document_nodes: usize::MAX };
    let text = XmlText::new(doc).unwrap();
    assert!(text.pull(&limits, ParseOptions::default()).is_err());
    let (mut pull, head) = text.pull(&limits, asked()).unwrap();
    assert_eq!(head.name, "a");
    assert_eq!(pull.next_child().unwrap().map(|e| e.name), Some("b".to_owned()));
    let non_ascii = XmlText::new("<?xml version=\"1.0\" encoding=\"US-ASCII\"?><a>\u{e9}</a>".as_bytes()).unwrap();
    assert!(non_ascii.pull(&limits, asked()).is_err());
}
