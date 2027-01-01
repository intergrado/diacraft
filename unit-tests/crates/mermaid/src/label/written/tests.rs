use std::borrow::Cow;

use super::{Written, has_icon, has_tag, line_break};
use crate::cursor::Cursor;
use crate::label::tests::shown;
use crate::limits::MAX_LABEL_CHARS;
use crate::notes::{Notes, class};

#[test]
fn another_name_stays_as_it_is_written_and_is_counted() {
    let mut notes = Notes::default();
    assert_eq!(Written::plain("#copy; #x41; #nosuch; #x41;").shown("A", &mut notes), "\u{a9} #x41; #nosuch; #x41;");
    let noted = notes.get(class::ENTITY_UNKNOWN).unwrap();
    assert_eq!((noted.count, noted.cases.join(" ")), (3, "#x41; #nosuch;".to_owned()));
}

/// A label is shown as HTML: a reference is the character it names, and Mermaid's own code is read where no reference is.
#[test]
fn a_reference_is_a_character_before_it_is_a_code() {
    assert_eq!(shown("&lt;a&gt; &amp; &quot; &#39; &#x41; &copy; #39; &nbsp;x"), "<a> & \" ' A \u{a9} ' \u{a0}x");
    assert_eq!(shown("a & b; &nope; &amp e & &#; #38;lt;"), "a & b; &nope; &amp e & &#; &lt;");
    assert_eq!(shown("&lt;br&gt;"), "<br>", "a reference is a character and no tag");
    assert_eq!(shown("&#x110000;&#0;.&#13;&#x202e;"), "\u{fffd}.", "what no drawing's file can hold is left out");
}

#[test]
fn a_line_ends_at_a_br_and_at_a_line_end() {
    assert_eq!(shown("one<br>two<BR/>three<br />four\nfive"), "one\ntwo\nthree\nfour\nfive");
    assert_eq!(shown("  one  <br>\n  two  "), "one\ntwo", "each line without the blanks round it, and a line end after a br is the same one");
    assert_eq!(shown("<br>one<br>"), "one", "no empty line before or after the text");
    assert_eq!(shown("#lt;br#gt;"), "<br>", "a code is a character and no tag");
    assert_eq!(shown("one\\n(two)\\\\ \\N"), "one\n(two)\\\\ \\N", "a backslash and an n, and no other backslash");
    for other in ["<b", "<br", "<br x>", "<brr>", "<br/", "é<br"] {
        assert_eq!(line_break(other, other.find('<').unwrap()), None, "{other}");
    }
}

#[test]
fn other_tags_stay_and_the_label_is_counted_once() {
    let mut notes = Notes::default();
    assert_eq!(Written::plain("<div>x</div> <u>y</u>").shown("B", &mut notes), "<div>x</div> <u>y</u>");
    let noted = notes.get(class::LABEL_MARKUP_AS_TEXT).unwrap();
    assert_eq!((noted.count, noted.cases.as_slice()), (1, ["B".to_owned()].as_slice()));
    for (raw, has) in [
        ("a < b > c", false),
        ("a<b and c>d", true),
        ("<b>x</b>", false),
        ("<span title='<x>'>y</span>", false),
        ("<br>", false),
        ("</u>", true),
        ("<1>", false),
        ("<img src=x/>", true),
        ("<b", false),
        ("x>y", false),
    ] {
        assert_eq!(has_tag(raw), has, "{raw}");
    }
    assert!(!has_tag(&"<a".repeat(100_000)));
}

/// The tags that mark words are left out and their text stays; `<p>` begins a line, and a label that loses a look is counted once.
#[test]
fn the_tags_that_mark_words_are_left_out() {
    let mut notes = Notes::default();
    assert_eq!(Written::plain("<b>x</b> <i>y</i> <font color='red'>z</font>").shown("A", &mut notes), "x y z");
    assert_eq!(notes.get(class::LABEL_FORMAT_DROPPED).unwrap().count, 1);
    let mut notes = Notes::default();
    assert_eq!(Written::plain("<p>one</p><p>two</p>\n<p>\nthree</p>").shown("B", &mut notes), "one\ntwo\n\nthree");
    assert_eq!((notes.get(class::LABEL_FORMAT_DROPPED), notes.get(class::LABEL_MARKUP_AS_TEXT)), (None, None));
}

#[test]
fn an_icon_name_is_counted_and_stays() {
    for (raw, has) in [
        ("fa:fa-car Car", true),
        ("a fab:fa-truck", true),
        ("(fas:fa-x)", true),
        ("alfa:fa-x", false),
        ("fax:fa-x", false),
        ("fa:car", false),
        (":fa-x", false),
    ] {
        assert_eq!(has_icon(raw), has, "{raw}");
    }
    assert_eq!(shown("fa:fa-car Car"), "fa:fa-car Car");
}

#[test]
fn quotes_hold_anything_but_a_quote() {
    let mut cursor = Cursor::new(" \n \"a [b] (c) {d} | --> ;\" rest", 0);
    let label = Written::quoted(&mut cursor).unwrap().unwrap();
    assert_eq!((label.shown("A", &mut Notes::default()).as_str(), cursor.rest()), ("a [b] (c) {d} | --> ;", " rest"));
    assert!(Written::quoted(&mut Cursor::new("\"open", 0)).is_err());
    assert_eq!(Written::quoted(&mut Cursor::new("none", 0)).unwrap(), None);
    assert_eq!(Written::unquoted(Cow::Borrowed("`")), Written::plain("`"), "one backtick is no Markdown string");
}

#[test]
fn a_hostile_run_of_references_is_cut_and_holds_no_more_than_a_label() {
    let mut notes = Notes::default();
    assert_eq!(Written::plain(&"&amp;".repeat(200_000)).shown("A", &mut notes).len(), MAX_LABEL_CHARS);
    assert_eq!(Written::plain(&"&#0;".repeat(200_000)).shown("A", &mut notes), "");
    assert_eq!(Written::plain(&"&".repeat(200_000)).shown("A", &mut notes).len(), MAX_LABEL_CHARS);
    assert_eq!(notes.get(class::LABEL_CUT).unwrap().count, 2);
}

#[test]
fn a_long_label_is_cut_and_counted_and_no_more_of_it_is_built() {
    let mut notes = Notes::default();
    let text = Written::plain(&"x".repeat(500_000)).shown("A", &mut notes);
    assert_eq!((text.len(), text.capacity() < 4 * MAX_LABEL_CHARS), (MAX_LABEL_CHARS, true));
    assert_eq!(notes.get(class::LABEL_CUT).unwrap().count, 1);
    let mut notes = Notes::default();
    assert_eq!(Written::plain(&"é".repeat(MAX_LABEL_CHARS)).shown("A", &mut notes).chars().count(), MAX_LABEL_CHARS);
    assert_eq!(notes.get(class::LABEL_CUT), None, "a label of the most characters is whole");
}
