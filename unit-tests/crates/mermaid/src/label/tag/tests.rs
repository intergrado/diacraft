use super::{Effect, Tag, tag_at};
use crate::label::Written;
use crate::limits::{MAX_LABEL_CHARS, MAX_TAG_BYTES};
use crate::notes::{Notes, class};

fn tag(raw: &str) -> Option<Tag> {
    tag_at(raw, raw.find('<').unwrap())
}

#[test]
fn the_tags_that_mark_words_are_read_in_any_case_and_with_their_closing_forms() {
    for (raw, effect, length) in [
        ("<b>x", Effect::Format, 3),
        ("<B >x", Effect::Format, 4),
        ("<i/>", Effect::Format, 4),
        ("<strong>", Effect::Format, 8),
        ("<em>", Effect::Format, 4),
        ("<code>", Effect::Format, 6),
        ("<SMALL>", Effect::Format, 7),
        ("<span>", Effect::Format, 6),
        ("<span style='color:red' title=\"a>b\">x", Effect::Format, 36),
        ("<span a = '<b>'>", Effect::Format, 16),
        ("<font color=#f00 size=2>", Effect::Format, 24),
        ("</b>", Effect::Nothing, 4),
        ("</span >", Effect::Nothing, 8),
        ("</p>x", Effect::Nothing, 4),
        ("<p>x", Effect::Paragraph, 3),
        ("<p> \n x", Effect::Paragraph, 5),
    ] {
        assert_eq!(tag(raw), Some(Tag { effect, length }), "{raw}");
    }
}

#[test]
fn another_tag_an_unfinished_one_and_an_attribute_on_a_bare_tag_are_text() {
    for raw in [
        "<img src=x>",
        "<bb>",
        "<pre>",
        "<b",
        "<b x>y",
        "a<b and c>d",
        "<i class='x'>",
        "<spanx>",
        "<span",
        "<span a='>",
        "<span <b>",
        "< b>",
        "</>",
        "<1>",
        "<",
    ] {
        assert_eq!(tag(raw), None, "{raw}");
    }
}

/// A tag is looked for in a bounded stretch, so that a label of openings is read once.
#[test]
fn a_tag_longer_than_the_most_is_text() {
    let attributes = "x".repeat(MAX_TAG_BYTES);
    assert_eq!(tag(&format!("<span a='{attributes}'>")), None);
    let short = "x".repeat(MAX_TAG_BYTES - 16);
    assert!(tag(&format!("<span a='{short}'>")).is_some());
}

#[test]
fn a_hostile_label_of_openings_is_cut_and_holds_no_control_character() {
    for raw in [
        "<".repeat(1 << 20),
        "<span ".repeat(1 << 17),
        "<span a='".repeat(1 << 17),
        "<b".repeat(1 << 19),
        format!("<span a=\"{}\">", "y".repeat(1 << 20)),
    ] {
        let mut notes = Notes::default();
        let text = Written::plain(&raw).shown("A", &mut notes);
        assert_eq!(text.chars().count().min(MAX_LABEL_CHARS), text.chars().count());
        assert!(!text.chars().any(|c| c.is_control()), "{}", &raw[..12]);
        assert_eq!(notes.get(class::LABEL_CUT).unwrap().count, 1);
    }
    let mut notes = Notes::default();
    assert_eq!(Written::plain(&"<b>".repeat(1 << 18)).shown("A", &mut notes), "");
    assert_eq!(notes.get(class::LABEL_FORMAT_DROPPED).unwrap().count, 1, "once for a label");
}
