//! The limits of the settings of other programs: each is tested at its number and one past it, and the copies are charged to the memory of the open.

use diacraft_bpmn::ErrorKind;
use diacraft_bpmn::model::{Of, Settings};
use diacraft_bpmn::notes::class;

use super::{ACME, node, only, part, process, read, said, settings};

/// The characters of an `acme:big` that is as large as one setting may be: its name has 8 bytes.
const MOST_CHARS: usize = (1 << 20) - 8;

fn task(id: &str, content: &str) -> String {
    format!(r#"<task id="{id}"><extensionElements>{content}</extensionElements></task>"#)
}

fn big(chars: usize) -> String {
    format!("<acme:big>{}</acme:big>", "x".repeat(chars))
}

/// `count` elements, each in the one before.
fn chain(count: usize) -> String {
    format!("{}{}", "<acme:n>".repeat(count), "</acme:n>".repeat(count))
}

/// An element with `count` empty ones in it.
fn wide(count: usize) -> String {
    format!("<acme:w>{}</acme:w>", "<acme:c/>".repeat(count))
}

/// The names of the settings that the task `id` holds.
fn held(drawing: &diacraft_bpmn::Drawing, id: &str) -> Vec<String> {
    let parts = &node(only(drawing), id).settings.parts;
    let content = parts.iter().flat_map(|part| &part.content);
    content.map(|node| if let diacraft_container::xml::Node::El(el) = node { el.name.clone() } else { "none".to_owned() }).collect()
}

/// A setting at each limit of one is kept whole, and one past it is left out alone.
#[test]
fn v10_one_setting_is_kept_at_its_limit_and_left_out_past_it() {
    let cases =
        [("acme:big", big(MOST_CHARS), big(MOST_CHARS.saturating_add(1))), ("acme:n", chain(64), chain(65)), ("acme:w", wide(49_999), wide(50_000))];
    let plain = read(&process(r#"<task id="T"/>"#));
    for (name, most, more) in cases {
        let drawing = read(&process(&task("T", &most)));
        assert_eq!((held(&drawing, "T"), said(&drawing)), (vec![name.to_owned()], vec![(class::SETTINGS_KEPT, 1, vec![ACME])]));
        let expected = most.replacen('>', r#" xmlns:acme="urn:example:acme">"#, 1);
        assert!(node(only(&drawing), "T").settings == settings([part(Of::Element, "", &expected)]), "{name} is kept as it is");
        let drawing = read(&process(&task("T", &more)));
        assert_eq!(said(&drawing), [(class::SETTINGS_TOO_LARGE, 1, vec![ACME])], "{name}");
        assert_eq!(drawing.pages, plain.pages, "the task as in a file without it");
        // The next setting is kept, before it and behind it.
        let drawing = read(&process(&task("T", &format!("<acme:a/>{more}<acme:b/>"))));
        assert_eq!(held(&drawing, "T"), ["acme:a", "acme:b"]);
        assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME]), (class::SETTINGS_TOO_LARGE, 1, vec![ACME])]);
    }
}

/// Past what all settings may have together, the one that does not fit and every later one is left out.
#[test]
fn v10_all_settings_together_have_a_limit_and_no_later_one_is_kept() {
    let tasks: String = (1..=9).map(|n| task(&format!("T{n}"), &big(1_000_000))).collect();
    let drawing = read(&process(&format!(r#"{tasks}{}<task id="T11" acme:late="1"/>"#, task("T10", "<acme:retry/>"))));
    for n in 1..=8 {
        assert_eq!(held(&drawing, &format!("T{n}")), ["acme:big"], "{n}");
    }
    for n in 9..=11 {
        assert_eq!(node(only(&drawing), &format!("T{n}")).settings, Settings::default(), "{n}");
    }
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME]), (class::SETTINGS_TOO_LARGE, 1, vec![ACME])]);
}

#[test]
fn the_items_of_all_settings_together_have_a_limit() {
    let tasks: String = (1..=5).map(|n| task(&format!("T{n}"), &wide(49_999))).collect();
    let drawing = read(&process(&tasks));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME])]);
    let drawing = read(&process(&format!("{tasks}{}", task("T6", "<acme:retry/>"))));
    assert_eq!((held(&drawing, "T5"), held(&drawing, "T6")), (vec!["acme:w".to_owned()], Vec::new()));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME]), (class::SETTINGS_TOO_LARGE, 1, vec![ACME])]);
}

/// A comment beside a setting is no setting: one that is too large goes without a word, and the setting stays.
#[test]
fn a_comment_that_is_too_large_is_left_out_alone() {
    let comment = "c".repeat((1 << 20) + 1);
    let drawing = read(&process(&task("T", &format!("<!--{comment}--><!--small--><acme:a/>"))));
    let expected = settings([part(Of::Element, "", r#"<!--small--><acme:a xmlns:acme="urn:example:acme"/>"#)]);
    assert!(node(only(&drawing), "T").settings == expected);
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME])]);
}

/// Each copy of a setting is charged to the memory of the open before it is made: the one that is read and one for each shape. A file that needs more is refused, and in no word of the setting.
#[test]
fn the_copies_of_a_setting_are_charged_to_the_memory_of_the_open() {
    const CHARS: usize = 1_000_000;
    let file = process(&task("T", &big(CHARS)));
    // The file, its tree and what is read of it: three times its bytes, and what its few items take.
    let whole = file.len() * 3;
    let read = |room: usize| diacraft_bpmn::read(file.as_bytes(), whole + room);
    for room in [CHARS / 2, CHARS * 3 / 2] {
        let error = read(room).map(drop).unwrap_err();
        assert_eq!((error.kind, error.words.as_str()), (ErrorKind::OutOfMemory, "the model needs more memory than is left"), "{room}");
    }
    let drawing = read(CHARS * 5 / 2).unwrap();
    assert_eq!(held(&drawing, "T"), ["acme:big"]);
    // The same bytes in a text of the standard take none of it.
    let plain = file.replace("<extensionElements><acme:big>", "<documentation>").replace("</acme:big></extensionElements>", "</documentation>");
    assert!(diacraft_bpmn::read(plain.as_bytes(), plain.len() * 3 + CHARS / 2).is_ok());
}
