//! **The words of a group of the file keep their paragraphs as the file has them until the words are changed**: a group that is moved, resized, turned, flipped, filled,
//! put behind its members or into another group has its face written again, and what its words hold that the model has no cell for (a link, a bookmark, a style of a run) is in the file still.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Section, Shape, Text, TextPart, Value};

use crate::package::flat::Flat;
use crate::package::flat_write::text_of;
use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{Open, custom, move_by, num_of, open, open_bytes, part, real, set_num};
use crate::write::shapes::write_new::push_shape;
use crate::write::splice::write_regroup;

/// The paragraphs of the file's face: a link round a styled run, a bookmark, and a second paragraph, laid out as a program that indents its markup does.
const WORDS: &str = concat!(
    r#"<text:p text:style-name="P2">See <text:a xlink:type="simple" xlink:href="https://example.org/plan">the <text:span text:style-name="T1">plan</text:span></text:a>"#,
    "<text:bookmark text:name=\"here\"/></text:p>\n      ",
    r#"<text:p text:style-name="P2">Second</text:p>"#
);

/// What the words read as.
const PLAIN: &str = "See the plan\nSecond";

/// The styles of the words: the face's paragraph style, the paragraphs' own, and the run's, which says a thing DiaCraft reads (bold) and one it does not (an outline).
const WORD_STYLES: &str = concat!(
    r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#,
    r#"<style:style style:name="P2" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"#,
    r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold" style:text-outline="true"/></style:style>"#,
);

const MEMBER: &str = r#"<draw:rect draw:name="m" svg:x="2cm" svg:y="2cm" svg:width="2cm" svg:height="1cm"/>"#;

/// The edits of a group that reach none of its words.
const EDITS: [(&str, Edit); 6] = [
    ("moved", |doc| {
        let id = group_of(doc, "G").id;
        move_by(doc, 0, id, 3.0, -2.0);
    }),
    ("resized", |doc| {
        // A resize leaves the local pin its formula, and only its value is another. (One set as a number is an edit of the pin, which is refused.)
        let g = group_mut(doc, "G");
        for (cell, value) in [("Width", 9.0), ("Height", 5.0), ("LocPinX", 4.5), ("LocPinY", 2.5)] {
            set_num(g, cell, cm(value));
        }
    }),
    ("turned", |doc| put(group_mut(doc, "G"), "Angle", number(0.5))),
    ("flipped", |doc| put(group_mut(doc, "G"), "FlipX", number(1.0))),
    ("filled", |doc| put(group_mut(doc, "G"), "FillForegnd", Cell::constant(Value::from_text("#336699")))),
    ("put into a group", |doc| write_regroup::add(doc, "H", "G")),
];

type Edit = fn(&mut Document);

/// The face's own style: one that holds the words alone, or the group's figure too. It has a parent and a size for its words, as LibreOffice writes one.
fn face_style(mark: &str) -> String {
    let look = if mark == "text" { r#"draw:fill="none" draw:stroke="none""# } else { r##"draw:fill="solid" draw:fill-color="#ffcc00""## };
    format!(
        r#"<style:style style:name="gr8" style:family="graphic" style:parent-style-name="Plain"><style:graphic-properties {look} diacraft:face="{mark}"/><style:text-properties fo:font-size="14pt"/></style:style>"#
    )
}

/// A face of the file, 6 by 4 cm at (1, 1), holding `words`, with the attributes `more` on its start tag.
fn face(words: &str, more: &str) -> String {
    format!(
        r#"<draw:custom-shape{more} draw:style-name="gr8" draw:text-style-name="P1" svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="4cm">
      {words}
      <draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
    )
}

/// The drawing of a group `G` of a member and its face, which stands `behind` it or over it, and a group `H` beside it.
fn drawing(mark: &str, behind: bool, words: &str) -> Drawing {
    let (face, member) = (face(words, ""), MEMBER);
    let inside = if behind { format!("{face}{member}") } else { format!("{member}{face}") };
    let beside = r#"<draw:g draw:name="H"><draw:rect draw:name="n" svg:x="12cm" svg:y="2cm" svg:width="2cm" svg:height="1cm"/><draw:rect draw:name="o" svg:x="15cm" svg:y="4cm" svg:width="2cm" svg:height="1cm"/></draw:g>"#;
    Drawing::a4()
        .common(r#"<style:style style:name="Plain" style:family="graphic"/>"#)
        .auto(&format!("{}{WORD_STYLES}", face_style(mark)))
        .page(&format!(r#"<draw:g draw:name="G">{inside}</draw:g>{beside}"#))
}

/// The group called `name`, at any depth.
fn named<'s>(shapes: impl IntoIterator<Item = &'s Arc<Shape>>, name: &str) -> Option<&'s Shape> {
    shapes.into_iter().find_map(|s| if s.name_u.as_deref() == Some(name) { Some(&**s) } else { named(s.children.iter(), name) })
}

fn group_of<'d>(doc: &'d Document, name: &str) -> &'d Shape {
    named(doc.pages.get(0).unwrap().shapes.iter(), name).unwrap_or_else(|| panic!("no group {name}"))
}

fn group_mut<'d>(doc: &'d mut Document, name: &str) -> &'d mut Shape {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no group {name}"));
    Arc::make_mut(page.shapes.get_mut(at).unwrap())
}

fn put(shape: &mut Shape, name: &str, cell: Cell) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell);
}

fn number(value: f64) -> Cell {
    Cell::constant(Value::from_number(value).unwrap())
}

/// The characters the text of `shape` shows.
fn plain(shape: &Shape) -> String {
    let shown = |part: &TextPart| match part {
        TextPart::Chars(c) | TextPart::Fld { text: c, .. } => c.to_string(),
        _ => String::new(),
    };
    shape.text.iter().flat_map(|text| text.parts.iter()).map(shown).collect()
}

/// What the rows of a text say of its look: the size and the style of each `Character` row and the side of each `Paragraph` row.
fn rows(shape: &Shape) -> Vec<(String, Option<u32>, [Option<f64>; 3])> {
    let texts = shape.sheet.sections.iter().filter(|s| matches!(s.name.as_str(), "Character" | "Paragraph"));
    let cell = |row: &diacraft_doc::Row, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()?.number()).map(|n| (n * 1e6).round() / 1e6);
    texts
        .flat_map(|s: &Arc<Section>| {
            s.rows.iter().map(move |row| (s.name.as_str().to_owned(), row.ix, ["Size", "Style", "HorzAlign"].map(|name| cell(row, name))))
        })
        .collect()
}

/// The markup that a save of `doc` over `o` wrote, and the drawing it reads back as, whose save with no edit is its own bytes.
#[track_caller]
fn saved(what: &str, o: &Open, doc: &Document) -> (Open, String) {
    let written = real(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
    assert!(written.edited, "{what}: an edit");
    let content = part(&written.bytes, "content.xml");
    let back = open_bytes(written.bytes.clone());
    let again = real(&back.doc, &back.bytes, &back.index).unwrap_or_else(|e| panic!("{what}: saved again: {e}"));
    assert!(!again.edited && again.bytes == written.bytes, "{what}: what was read is saved as no edit");
    (back, content)
}

/// The words of the group are in the markup `content` once, as the file had them, with the styles they name, each once; and they read as they did in `was`.
#[track_caller]
fn assert_kept(what: &str, content: &str, was: &Document, back: &Document) {
    assert_eq!(content.matches(WORDS).count(), 1, "{what}: the paragraphs byte for byte: {content}");
    for style in ["P1", "P2", "T1"] {
        assert_eq!(content.matches(&format!("style:name=\"{style}\"")).count(), 1, "{what}: the style {style}, once: {content}");
    }
    assert_eq!(content.matches("diacraft:face=").count(), 1, "{what}: one face, and its old style gone: {content}");
    let (was, back) = (group_of(was, "G"), group_of(back, "G"));
    assert_eq!(plain(back), PLAIN, "{what}: the words");
    assert_eq!(rows(back), rows(was), "{what}: the rows of the words");
    assert_eq!(back.children.len(), 1, "{what}: one member, and no shape of the face");
}

/// Each edit that reaches no word leaves the paragraphs as the file has them, for a face that holds the words alone and for one that holds the group's figure too.
#[test]
fn an_edit_that_reaches_no_word_of_a_group_leaves_its_paragraphs_byte_for_byte() {
    for mark in ["text", "1"] {
        for (edit, apply) in EDITS {
            // A text face draws no fill, so that edit writes nothing there.
            if (mark, edit) == ("text", "filled") {
                continue;
            }
            let what = format!("face {mark} {edit}");
            let o = open(&drawing(mark, false, WORDS));
            assert_eq!(plain(group_of(&o.doc, "G")), PLAIN, "{what}: what the file reads as");
            let mut doc = o.doc.clone();
            apply(&mut doc);
            let (back, content) = saved(&what, &o, &doc);
            assert_kept(&what, &content, &o.doc, &back.doc);
        }
    }
}

/// The face is written anew at the other end of its group when the group's `DisplayMode` changes, with the paragraphs of the one taken out.
#[test]
fn a_figure_put_behind_or_before_the_members_takes_its_paragraphs_along() {
    for (behind, mode) in [(false, 1.0), (true, 2.0)] {
        let what = format!("DisplayMode {mode}");
        let o = open(&drawing("1", behind, WORDS));
        let mut doc = o.doc.clone();
        put(group_mut(&mut doc, "G"), "DisplayMode", number(mode));
        let (back, content) = saved(&what, &o, &doc);
        assert_kept(&what, &content, &o.doc, &back.doc);
        let (face, member) = (content.find("<draw:custom-shape").unwrap(), content.find("draw:name=\"m\"").unwrap());
        assert_eq!(face < member, mode == 1.0, "{what}: the face's place: {content}");
    }
}

/// Two saves with a move before each, and the move undone after a save, leave the paragraphs as they were: the second save of a session takes them from the file the first one wrote.
#[test]
fn a_second_save_and_an_undone_move_keep_the_paragraphs_too() {
    let o = open(&drawing("text", false, WORDS));
    let id = group_of(&o.doc, "G").id;
    let mut doc = o.doc.clone();
    move_by(&mut doc, 0, id, 3.0, -2.0);
    let first = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the first save: {e}"));
    for (what, by) in [("moved again", (1.0, 1.0)), ("undone", (-3.0, 2.0))] {
        let mut next = doc.clone();
        move_by(&mut next, 0, id, by.0, by.1);
        let second = real(&next, &first.bytes, &first.index).unwrap_or_else(|e| panic!("{what}: {e}"));
        let back = open_bytes(second.bytes.clone());
        assert_kept(what, &part(&second.bytes, "content.xml"), &o.doc, &back.doc);
    }
}

/// A flat drawing keeps the paragraphs as a package does.
#[test]
fn the_group_of_a_flat_drawing_keeps_its_paragraphs() {
    let o = open_bytes(Flat::of(&drawing("text", false, WORDS)).bytes());
    let mut doc = o.doc.clone();
    let id = group_of(&doc, "G").id;
    move_by(&mut doc, 0, id, 3.0, -2.0);
    let written = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let back = open_bytes(written.bytes.clone());
    assert_kept("flat", &text_of(&written.bytes), &o.doc, &back.doc);
}

/// **DiaCraft's data of the words stays with them**: a face DiaCraft wrote, whose first paragraph another program put a link and a bookmark into, keeps both when the group moves, and the group
/// reads back with its text and its rows as the data says them, the marker of its second row included.
#[test]
fn words_with_diacrafts_data_keep_the_markup_another_program_put_into_them() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let mut g = crate::write::shapes::write_groups::pair(o.index.next_id(0).unwrap(), 10.0, Some("G"));
    let mut characters = Section::new("Character", None);
    for (ix, size) in [(0, 12.0), (1, 18.0)] {
        let mut row = diacraft_doc::Row { ix: Some(ix), ..diacraft_doc::Row::default() };
        row.cells.insert(CellName::new("Size"), Cell::read(None, Some(&(size / 72.0).to_string()), Some("PT"), None, &mut 1_000));
        characters.rows.push(Arc::new(row));
    }
    Arc::make_mut(&mut g.sheet).sections.push(Arc::new(characters));
    let parts = vec![TextPart::Chars(Arc::from("Ann Lee\n")), TextPart::Cp(1), TextPart::Chars(Arc::from("Chief"))];
    g.text = Some(Arc::new(Text { parts: parts.clone(), ..Text::default() }));
    push_shape(&mut o.doc, g);
    let made = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let linked = r#"<text:a xlink:type="simple" xlink:href="https://example.org/ann">Ann Lee</text:a><text:bookmark text:name="ann"/>"#;
    let other = crate::ext::carry::repack(&made.bytes, "content.xml", |content| {
        assert_eq!(content.matches("Ann Lee</").count(), 1, "{content}");
        content.replace("Ann Lee</", &format!("{linked}</"))
    });
    let o = open_bytes(other);
    let was = group_of(&o.doc, "G").clone();
    assert_eq!(was.text.as_ref().map(|t| t.parts.clone()), Some(parts), "the data of the words stands");
    let mut doc = o.doc.clone();
    move_by(&mut doc, 0, was.id, 1.0, -1.0);
    let (back, content) = saved("data", &o, &doc);
    assert_eq!(content.matches(linked).count(), 1, "the link and the bookmark: {content}");
    let read = group_of(&back.doc, "G");
    assert_eq!(read.text.as_ref().map(|t| &t.parts), was.text.as_ref().map(|t| &t.parts));
    assert_eq!(rows(read), rows(&was));
    assert_eq!(read.children.len(), 2);
}

/// Words that an edit changed are written from the model, and so is the face of a group whose words are set otherwise; the styles of the old ones that nothing names go with them.
#[test]
fn changed_words_are_written_from_the_model() {
    let o = open(&drawing("text", false, WORDS));
    let mut doc = o.doc.clone();
    group_mut(&mut doc, "G").text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("New words"))], ..Text::default() }));
    let (back, content) = saved("changed", &o, &doc);
    assert_eq!(plain(group_of(&back.doc, "G")), "New words");
    assert!(!content.contains("plan") && !content.contains("Second"), "{content}");
    assert_eq!(content.matches("diacraft:face=").count(), 1, "{content}");
    let mut doc = o.doc.clone();
    let sheet = Arc::make_mut(&mut group_mut(&mut doc, "G").sheet);
    let at = sheet.sections.iter().position(|s| s.name.as_str() == "Character").expect("the rows of the words");
    let section = Arc::make_mut(&mut sheet.sections[at]);
    Arc::make_mut(section.rows.get_mut(0).unwrap()).cells.insert(CellName::new("Size"), number(0.5));
    let (back, _) = saved("set otherwise", &o, &doc);
    assert_eq!(plain(group_of(&back.doc, "G")), PLAIN);
    assert!(rows(group_of(&back.doc, "G")).iter().any(|(_, _, cells)| cells[0] == Some(0.5)), "the new size: {:?}", rows(group_of(&back.doc, "G")));
}

/// A member that moves inside its group leaves the face as it is, its start tag included.
#[test]
fn a_member_moved_in_its_group_leaves_the_face_alone() {
    let o = open(&drawing("text", false, WORDS));
    let mut doc = o.doc.clone();
    let g = group_mut(&mut doc, "G");
    let mut member = g.remove_member(0).unwrap();
    let x = num_of(&member, "PinX");
    set_num(Arc::make_mut(&mut member), "PinX", x + cm(1.0));
    g.push_member(member);
    let (_, content) = saved("a member", &o, &doc);
    assert!(content.contains(&face(WORDS, "")), "{content}");
}

/// **What the file's element declares on its own start tag is declared for its paragraphs still**, and a face that declares ODF's own prefixes there is written again under prefixes that are
/// bound where it stands. Where the paragraphs' prefix would mean another thing, the words are written from the model.
#[test]
fn a_prefix_the_face_declares_is_bound_in_the_element_written_again() {
    let own = r#"<text:p>See <text:span x:mark="1">plan</text:span></text:p>"#;
    let page = |tag: &str, words: &str| {
        let styled = format!("{}{WORD_STYLES}", face_style("text"));
        Drawing::a4()
            .common(r#"<style:style style:name="Plain" style:family="graphic"/>"#)
            .auto(&styled)
            .page(&format!(r#"<draw:g draw:name="G">{MEMBER}{}</draw:g>"#, face(words, tag)))
    };
    let moved = |what: &str, drawing: &Drawing| {
        let o = open(drawing);
        let mut doc = o.doc.clone();
        let id = group_of(&doc, "G").id;
        move_by(&mut doc, 0, id, 1.0, 0.0);
        let (back, content) = saved(what, &o, &doc);
        assert_eq!(plain(group_of(&back.doc, "G")), "See plan", "{what}");
        content
    };
    let content = moved("a prefix of its own", &page(r#" xmlns:x="urn:example:marks""#, own));
    assert!(content.contains(own), "{content}");
    assert_eq!(content.matches(r#"xmlns:x="urn:example:marks""#).count(), 1, "{content}");
    // The element's own prefix of the text namespace is the only one its paragraphs name.
    let text = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
    let own = "<t:p>See plan</t:p>";
    let content = moved("the text namespace under a prefix of its own", &page(&format!(r#" xmlns:t="{text}""#), own));
    assert!(content.contains(own) && content.contains(&format!(r#"xmlns:t="{text}""#)), "{content}");
}
