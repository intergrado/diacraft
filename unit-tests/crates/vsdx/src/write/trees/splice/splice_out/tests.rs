//! The text of a part that is written from its bytes and from elements.

use super::*;

const PART: &str = "/a/page1.xml";

/// The element `<name/>`, whose one tag stands at the start of the part.
fn one_tag(name: &str, len: usize) -> Tags {
    Tags { head: El { name: name.to_owned(), ..El::default() }, start: 0..len, end: len..len }
}

#[test]
fn a_place_that_is_not_in_the_part_is_a_refusal_and_not_a_shorter_part() {
    let mut out = SpliceOut::begin(PART, b"<a/>").unwrap();
    out.copy(0..4).unwrap();
    for place in [0..5, 4..9, 7..7] {
        assert!(matches!(out.copy(place.clone()), Err(WriteError::Mismatch(_))), "{place:?}");
    }
    assert_eq!(out.finish(), b"<a/>");
}

#[test]
fn a_single_tag_is_opened_only_for_what_is_written_into_it() {
    let held = b"<v:a b='/' />";
    let tags = one_tag("v:a", held.len());
    for (filled, text) in [(false, "<v:a b='/' c=\"1\"/>"), (true, "<v:a b='/' c=\"1\"></v:a>")] {
        let mut out = SpliceOut::begin(PART, held).unwrap();
        out.open(&tags, "c=\"1\"", filled).unwrap();
        out.close(&tags, filled).unwrap();
        assert_eq!(String::from_utf8(out.finish()).unwrap(), text);
    }
}

#[test]
fn a_place_that_is_not_that_of_a_tag_is_a_refusal() {
    let mut out = SpliceOut::begin(PART, b"<a>text").unwrap();
    assert!(matches!(out.open(&one_tag("a", 7), "", false), Err(WriteError::Mismatch(_))));
}

#[test]
fn an_element_that_a_change_leaves_as_it_was_keeps_its_bytes() {
    let held = b"<a b='1'></a>";
    let read = El { name: "a".to_owned(), attrs: vec![("b".to_owned(), "1".to_owned())], children: Vec::new() };
    let mut out = SpliceOut::begin(PART, held).unwrap();
    out.put_changed(0..held.len(), &mut read.clone(), |_| Ok(())).unwrap();
    out.put_changed(0..held.len(), &mut read.clone(), |el| {
        el.attrs.push(("c".to_owned(), "2".to_owned()));
        Ok(())
    })
    .unwrap();
    assert_eq!(out.finish(), b"<a b='1'></a><a b=\"1\" c=\"2\"/>");
}

#[test]
fn an_element_that_cannot_be_written_is_a_refusal_that_names_the_part() {
    let mut out = SpliceOut::begin(PART, b"").unwrap();
    let refusal = out.put(&El { name: "not a name".to_owned(), ..El::default() }).expect_err("no name");
    assert!(matches!(&refusal, WriteError::Xml { part, .. } if part == PART), "{refusal}");
    assert_eq!(out.finish(), b"");
}

#[test]
fn a_part_that_grows_does_not_take_twice_its_text() {
    let held = vec![b' '; 1 << 20];
    let mut out = SpliceOut::begin(PART, &held).unwrap();
    out.copy(0..held.len()).unwrap();
    assert_eq!(out.out.capacity(), held.len(), "a part of the same size is not moved");
    out.start_tag("a").unwrap();
    assert!(out.out.capacity() <= held.len() + held.len() / 8, "{} bytes", out.out.capacity());
}
