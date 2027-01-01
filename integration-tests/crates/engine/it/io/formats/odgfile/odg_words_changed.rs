//! A heading and a list of an `.odg` keep what they are when a person changes their words, in the drawing itself and in a `.diacraft` that is made of it and saved as a new `.odg`: the paragraph is
//! a heading still, each line is in the list it was in, and a line typed in a list is an item of it. The check after the save names nothing, and a heading or a list that is lost is told.

use std::sync::Arc;

use diacraft_doc::{Document, OdfParagraph, Shape, TextPart};
use diacraft_engine::{Session, check};
use serde_json::{Value, json};

use crate::io::check::save_check_misses::named;
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, id_of, rect};

/// A list style of numbers.
const NUMBERS: &str =
    r#"<text:list-style style:name="L2"><text:list-level-style-number text:level="1" style:num-suffix="." style:num-format="1"/></text:list-style>"#;

/// A heading, and a numbered list of three items that begins at 4.
const TEXT: &str = concat!(
    r#"<text:h text:outline-level="2">Head</text:h><text:list text:style-name="L2"><text:list-item text:start-value="4"><text:p>one</text:p></text:list-item>"#,
    r#"<text:list-item><text:p>two</text:p></text:list-item><text:list-item><text:p>three</text:p></text:list-item></text:list>"#
);

/// What a person does to the text `Head`, `one`, `two`, `three`, and how its lines stand after it.
const EDITS: [(&str, usize, usize, &str, &[&str]); 7] = [
    ("a letter in the heading", 4, 4, "s", &["# Heads", "4. one", "5. two", "6. three"]),
    ("other words for the heading", 0, 4, "Other", &["# Other", "4. one", "5. two", "6. three"]),
    ("a letter in the first item", 5, 5, "X", &["# Head", "4. Xone", "5. two", "6. three"]),
    ("other words for the second item", 9, 12, "2", &["# Head", "4. one", "5. 2", "6. three"]),
    ("an item after the first", 8, 8, "\nmore", &["# Head", "4. one", "5. more", "6. two", "7. three"]),
    ("an item after the last", 18, 18, "\nmore", &["# Head", "4. one", "5. two", "6. three", "7. more"]),
    ("the second item taken out", 8, 12, "", &["# Head", "4. one", "5. three"]),
];

/// A link in a paragraph, in a heading and in an item of a list, each with words before it and after it.
const LINKED: [(&str, &str); 3] = [
    ("a paragraph", r#"<text:p>See <text:a xlink:type="simple" xlink:href="https://example.org/page">this page</text:a> first</text:p>"#),
    (
        "a heading",
        r#"<text:h text:outline-level="2">See <text:a xlink:type="simple" xlink:href="https://example.org/page">this page</text:a> first</text:h>"#,
    ),
    (
        "an item",
        r#"<text:list text:style-name="L2"><text:list-item><text:p>See <text:a xlink:type="simple" xlink:href="https://example.org/page">this page</text:a> first</text:p></text:list-item></text:list>"#,
    ),
];

/// What a person does to the text `See this page first`, and where the link is then: its first letter and the one after its last.
const LINK_EDITS: [(&str, &str, Edit, (usize, usize)); 5] = [
    ("the last word coloured", "text.format", |id| json!({ "ids": [id], "start": 14, "end": 19, "color": "#C00000" }), (4, 13)),
    ("a word of the link coloured", "text.format", |id| json!({ "ids": [id], "start": 9, "end": 13, "color": "#C00000" }), (4, 13)),
    ("a letter typed before it", "shape.set_text", |id| json!({ "id": id, "text": "X", "start": 0, "end": 0 }), (5, 14)),
    ("a letter typed after it", "shape.set_text", |id| json!({ "id": id, "text": "!", "start": 19, "end": 19 }), (4, 13)),
    ("other words after it", "shape.set_text", |id| json!({ "id": id, "text": "now", "start": 14, "end": 19 }), (4, 13)),
];

/// A loss that the check still tells, by its name.
type Loss = (&'static str, fn(&mut Document));

/// The parameters of a command for a shape.
type Edit = fn(u32) -> Value;

fn label(doc: &Document) -> &Shape {
    let id = id_of(doc, 0, "A");
    doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap()
}

/// The lines of the label as the file shows them: `#` before a heading, and its number before an item of the list.
fn lines(doc: &Document) -> Vec<String> {
    let text = label(doc).text.as_deref().unwrap();
    let mut number = 0;
    let line = |(words, para): (&str, &OdfParagraph)| {
        if para.element.as_ref().is_some_and(|element| &*element.name == "text:h") {
            return format!("# {words}");
        }
        let Some(level) = para.levels.first() else { return words.to_owned() };
        if let Some(list) = &level.list {
            assert_eq!(list.attrs.get("text:style-name"), Some("L2"), "the list that {words:?} opens");
            number = if list.attrs.get("text:continue-numbering") == Some("true") { number } else { 0 };
        }
        if let Some(item) = &level.item {
            number = item.attrs.get("text:start-value").map_or(number + 1, |start| start.parse().unwrap());
        }
        format!("{number}. {words}")
    };
    let characters: String = text.parts.iter().filter_map(|part| if let TextPart::Chars(letters) = part { Some(&**letters) } else { None }).collect();
    let paragraphs = &text.ext.get().unwrap().odf.paragraphs;
    assert_eq!(characters.split('\n').count(), paragraphs.len());
    characters.split('\n').zip(paragraphs).map(line).collect()
}

/// The drawing of the label kept as the file `kind`, opened from it.
fn kept_as(dir: &Dir, kind: &str) -> Session {
    kept_with(dir, kind, TEXT)
}

/// The drawing of a label of `text` kept as the file `kind`, opened from it.
fn kept_with(dir: &Dir, kind: &str, text: &str) -> Session {
    let mut drawing = Drawing::new().page(&rect("A", (2.0, 3.0, 6.0, 4.0), "").replace("<text:p/>", text));
    drawing.auto.push_str(NUMBERS);
    dir.write("a.odg", &drawing.bytes());
    let mut s = opened(&dir.path("a.odg"));
    if kind == "a.odg" {
        return s;
    }
    run(&mut s, "file.save_as", json!({ "path": dir.path(kind) }));
    opened(&dir.path(kind))
}

/// Types `words` over the characters from `start` to `end` of the label, and saves the drawing as the `.odg` it came from, or as a new one from a `.diacraft`.
fn typed_and_saved(dir: &Dir, s: &mut Session, kind: &str, (start, end, words): (usize, usize, &str)) -> (Value, String) {
    let id = id_of(s.document().unwrap(), 0, "A");
    run(s, "shape.set_text", json!({ "id": id, "text": words, "start": start, "end": end }));
    if kind == "a.odg" {
        return (run(s, "file.save", json!({})), dir.path(kind));
    }
    (run(s, "file.save_as", json!({ "path": dir.path("c.odg") })), dir.path("c.odg"))
}

#[test]
fn a_heading_and_a_list_stay_when_their_words_change() {
    let mut found = Vec::new();
    for kind in ["a.odg", "a.diacraft"] {
        for (what, start, end, words, after) in EDITS {
            let dir = Dir::new();
            let mut s = kept_as(&dir, kind);
            let (said, path) = typed_and_saved(&dir, &mut s, kind, (start, end, words));
            let shown = lines(opened(&path).document().unwrap());
            let told = named(&said);
            if said["checked"]["done"] != true || !told.is_empty() || shown != after {
                found.push(format!("{what}, {kind}: {told:?} {shown:?}"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The markup of the label of `doc`, changed by `change`.
fn forget(doc: &mut Document, change: fn(&mut OdfParagraph)) {
    let id = id_of(doc, 0, "A");
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    Arc::make_mut(shape.text.as_mut().unwrap()).ext.make_mut().odf.paragraphs.iter_mut().for_each(change);
}

#[test]
fn a_heading_or_a_list_that_is_lost_with_a_change_of_its_words_is_told() {
    let losses: [Loss; 2] =
        [("the heading", |doc| forget(doc, |para| para.element = None)), ("the list", |doc| forget(doc, |para| para.levels.clear()))];
    for (what, lose) in losses {
        for (edit, start, end, words, _) in [EDITS[0], EDITS[3], EDITS[4]] {
            let dir = Dir::new();
            let mut s = kept_as(&dir, "a.diacraft");
            let (said, _) = check::seams::with_tamper(lose, || typed_and_saved(&dir, &mut s, "a.diacraft", (start, end, words)));
            assert_eq!(named(&said), ["text-formatting"], "{what}, {edit}");
        }
    }
}

/// **A link stays on its words when a part of its paragraph gets another look or other words**, in the `.odg` it came in and in a `.diacraft` that is made of it and saved as a new one.
#[test]
fn a_link_stays_when_its_paragraph_is_changed() {
    let mut found = Vec::new();
    for (place, text) in LINKED {
        for kind in ["a.odg", "a.diacraft"] {
            for (what, command, params, (from, to)) in LINK_EDITS {
                let dir = Dir::new();
                let mut s = kept_with(&dir, kind, text);
                let id = id_of(s.document().unwrap(), 0, "A");
                run(&mut s, command, params(id));
                let (said, path) = if kind == "a.odg" {
                    (run(&mut s, "file.save", json!({})), dir.path(kind))
                } else {
                    (run(&mut s, "file.save_as", json!({ "path": dir.path("c.odg") })), dir.path("c.odg"))
                };
                let read = opened(&path);
                let links = diacraft_odg::links_of(label(read.document().unwrap()).text.as_deref().unwrap(), &mut 0);
                let links: Vec<_> = links.iter().map(|link| (link.at.from, link.at.to, link.element.attrs.get("xlink:href"))).collect();
                let told = named(&said);
                if links != [(from, to, Some("https://example.org/page"))] || !told.is_empty() || said["checked"]["done"] != true {
                    found.push(format!("{place}, {kind}, {what}: {told:?} {links:?}"));
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
