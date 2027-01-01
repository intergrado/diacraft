//! The words of a drawing with groups: the read that tells the first save where the file puts the members of its groups tells it how the file formats the words too, so that both are stamped by one writing.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Text, TextPart, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::ext::carry::repack;
use crate::ext::tier3::{group_with_position_formulas, refit_left};
use crate::write::plan::write_core::{open_bytes, part, real};
use crate::write::shapes::write_new::{push_shape, rectangle};

/// The words of the shapes of [`drawing`]: of the two members of the group, and of the two shapes beside it.
const WORDS: [&str; 4] = ["first", "second", "third", "fourth"];

/// Gives `shape` the words `words` in the look `style` (1 is bold, 2 italic).
fn put_words(shape: &mut Shape, words: &str, style: f64) {
    let cells = [(CellName::new("Style"), Cell::constant(Value::from_number(style).unwrap()))].into_iter().collect();
    let mut character = Section::new("Character", None);
    character.rows.push(Arc::new(Row { ix: Some(0), cells, ..Row::default() }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.retain(|section| section.name.as_str() != "Character");
    sheet.sections.push(Arc::new(character));
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
}

/// The first shape of the first page.
fn group(doc: &mut Document) -> &mut Shape {
    Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap())
}

/// A page with a group, one member of which has a formula for its place, and two shapes beside it: all but the group have words.
fn drawing() -> Document {
    let mut doc = open_bytes(group_with_position_formulas().bytes()).doc;
    for (at, words) in WORDS.iter().take(2).enumerate() {
        put_words(Arc::make_mut(group(&mut doc).children.get_mut(at).unwrap()), words, 1.0);
    }
    for (id, words) in [(41, WORDS[2]), (42, WORDS[3])] {
        let mut shape = rectangle(id, words, (2.0, 7.0, 3.0, 1.0));
        put_words(&mut shape, words, 2.0);
        push_shape(&mut doc, shape);
    }
    doc
}

/// How many fingerprints of the formatting of words, and how many records of places, the file holds.
fn stamps(bytes: &[u8]) -> (usize, usize) {
    let content = part(bytes, "content.xml");
    (content.matches("diacraft:fp-format=").count(), content.matches("diacraft:member-positions=").count())
}

/// The `Style` of the first run of the words `words` of the file of `bytes`, and how many warnings of stale data the read gave.
fn look(bytes: &[u8], words: &str) -> (Option<f64>, u64) {
    let (doc, report) = read(bytes, &Limits::default()).unwrap();
    let mut shapes: Vec<&Shape> = doc.pages.get(0).unwrap().shapes.iter().map(|shape| &**shape).collect();
    let mut style = None;
    while let Some(shape) = shapes.pop() {
        let said = |text: &Arc<Text>| text.parts.iter().any(|part| matches!(part, TextPart::Chars(chars) if chars.contains(words)));
        if shape.text.as_ref().is_some_and(said) {
            let character = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Character");
            style = character.and_then(|section| section.rows.iter().next()?.cells.get("Style")?.value.as_ref()?.number());
        }
        shapes.extend(shape.children.iter().map(|child| &**child));
    }
    (style, report.warned("diacraft_stale"))
}

/// The file of `bytes`, in which another program has made the words `words` bold and italic.
fn made_bold_elsewhere(bytes: &[u8], words: &str) -> Vec<u8> {
    let style = r#"<style:style style:name="Elsewhere" style:family="text"><style:text-properties fo:font-weight="bold" fo:font-style="italic"/></style:style></office:automatic-styles>"#;
    let within = format!(r#"><text:span text:style-name="Elsewhere">{words}</text:span></"#);
    repack(bytes, "content.xml", |xml| xml.replace("</office:automatic-styles>", style).replace(&format!(">{words}</"), &within))
}

/// Holds the file of `bytes` to the words `words`: each has its look with no data stale, and a look that another program gives one afterwards is seen, which the fingerprint tells.
fn hold(bytes: &[u8], words: &[(&str, f64)]) {
    for &(words, style) in words {
        assert_eq!(look(bytes, words), (Some(style), 0), "{words}");
        assert_eq!(look(&made_bold_elsewhere(bytes, words), words), (Some(3.0), 1), "{words}");
    }
}

/// **The first save of a drawing with groups writes it once.** The file is read for the places of the members, and what that read says of the words is stamped with them: no second writing of all
/// that the save makes is asked for, which would double every count of it.
#[test]
fn a_first_save_that_measures_members_stamps_the_words_without_a_second_writing() {
    let saved = write_with(&drawing(), None, &WriteOptions::default()).unwrap();
    assert_eq!(stamps(&saved.bytes), (4, 1), "each text has its fingerprint, and the member with a formula the record of its place");
    assert_eq!((saved.work.member_reads, saved.work.format_reads), (1, 0), "the reads for the places, and for the words alone");
    hold(&saved.bytes, &[(WORDS[0], 1.0), (WORDS[1], 1.0), (WORDS[2], 2.0), (WORDS[3], 2.0)]);
}

/// Words typed in a member of an opened file have their fingerprint too, by a second writing of that save, and those of the other shapes keep theirs.
#[test]
fn words_typed_in_a_member_of_an_opened_file_are_stamped_by_a_second_writing() {
    let mut o = open_bytes(write_with(&drawing(), None, &WriteOptions::default()).unwrap().bytes);
    refit_left(group(&mut o.doc), 0.25);
    put_words(Arc::make_mut(group(&mut o.doc).children.get_mut(1).unwrap()), "typed", 1.0);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert_eq!((stamps(&saved.bytes), saved.work.format_reads), ((4, 1), 1));
    hold(&saved.bytes, &[(WORDS[0], 1.0), ("typed", 1.0), (WORDS[2], 2.0), (WORDS[3], 2.0)]);
}
