use super::*;

fn text_of(out: Out) -> String {
    let bytes = out.finish().unwrap().bytes;
    let text = String::from_utf8(bytes).unwrap();
    text.strip_prefix("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n").unwrap().to_owned()
}

#[test]
fn each_element_has_a_line_and_one_with_text_has_no_blank_in_it() {
    let mut out = Out::new();
    out.begin("a");
    out.attribute("b", "1");
    out.said("none", "");
    out.begin("c");
    out.leaf("d", " two\nlines ");
    out.leaf("none", "");
    out.end();
    out.begin("e");
    out.text("");
    out.end();
    out.end();
    assert_eq!(text_of(out), "<a b=\"1\">\n  <c>\n    <d> two\nlines </d>\n  </c>\n  <e/>\n</a>\n");
}

#[test]
fn an_attribute_as_large_as_the_reader_takes_is_written_and_a_larger_one_is_refused() {
    let with = |value: &str| {
        let mut out = Out::new();
        out.begin("a");
        out.attribute("b", value);
        out.end();
        out.finish()
    };
    // Each of these takes six bytes.
    let most = MAX_ATTRIBUTE_BYTES / 6;
    assert!(with(&"\"".repeat(most)).unwrap().bytes.len() > MAX_ATTRIBUTE_BYTES - 6);
    let words = "a text of this drawing takes more than 256 KiB in a process model, the most that DiaCraft writes into one";
    assert_eq!(with(&"\"".repeat(most + 1)).unwrap_err(), Refusal::Limit(words.to_owned()));
}

#[test]
fn a_file_never_grows_past_what_the_reader_takes() {
    let mut out = Out::new();
    out.begin("a");
    let text = "&".repeat(1 << 16);
    for _ in 0..200 {
        out.leaf("b", &text);
        assert!(out.bytes.len() <= MAX_FILE_BYTES);
    }
    out.end();
    let words = "the process model of this drawing takes more than 16 MiB, the most that DiaCraft writes into one file";
    assert_eq!(out.finish().unwrap_err(), Refusal::Limit(words.to_owned()));
}

#[test]
fn the_first_refusal_is_the_one_that_is_told() {
    let mut out = Out::new();
    out.begin("a");
    out.refuse(Refusal::Fault("one".to_owned()));
    let length = out.bytes.len();
    out.refuse(Refusal::Fault("two".to_owned()));
    out.leaf("b", "more");
    out.element(&El { name: "c".to_owned(), ..El::default() });
    out.end();
    assert_eq!(out.bytes.len(), length);
    assert_eq!(out.finish().unwrap_err(), Refusal::Fault("one".to_owned()));
}
