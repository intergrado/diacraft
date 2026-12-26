//! The words of a drawing written from the model alone are stamped by the pass that records the places of its members, and the file is the one that a second pass writes.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Text, TextPart};

use super::super::mark::follows_the_words;
use super::super::*;
use super::TWO_GROUPS;
use crate::ext::fingerprint::Key;
use crate::ext::payload::{Tier2, encode};
use crate::write::{WriteOptions, write_counted};

const PLAIN: &str = "ab";
const BOLD: &str = r#"<text:span text:style-name="bold">ab</text:span>"#;

/// Gives `shape` the words `parts`, whose colour is a formula that no markup says: the rows ride in DiaCraft's data.
fn put_words(shape: &mut Arc<Shape>, parts: Vec<TextPart>, rows: &[&str]) {
    let shape = Arc::make_mut(shape);
    let mut character = Section::new("Character", None);
    for (ix, colour) in (0..).zip(rows) {
        let mut row = Row { ix: Some(ix), ..Row::default() };
        row.cells.insert(CellName::new("Color"), Cell::read(Some("RGB(200,30,30)"), Some(colour), None, None, &mut 1_000));
        character.rows.push(Arc::new(row));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.retain(|section| section.name.as_str() != "Character");
    sheet.sections.push(Arc::new(character));
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
}

fn chars(words: &str) -> TextPart {
    TextPart::Chars(Arc::from(words))
}

/// [`TWO_GROUPS`] with words in three of the members, two of which have a formula for their place, and in four shapes beside the groups: two that are alike to the last word, one of other words, and one
/// of two colours.
fn drawing() -> Document {
    let (mut doc, _) = crate::read(TWO_GROUPS.as_bytes(), &Limits::default()).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for (group, member, words) in [(0, 0, "in the group"), (0, 1, "in the group too"), (1, 1, "in the other")] {
        put_words(Arc::make_mut(page.shapes.get_mut(group).unwrap()).children.get_mut(member).unwrap(), vec![chars(words)], &["#c81e1e"]);
    }
    let bare = Arc::clone(page.shapes.get(0).unwrap().children.get(0).unwrap());
    let two = || vec![chars("two "), TextPart::Cp(1), chars("colours")];
    for (id, parts, rows) in [
        (101, vec![chars("alike")], &["#c81e1e"][..]),
        (102, vec![chars("alike")], &["#c81e1e"]),
        (103, vec![chars("another")], &["#c81e1e"]),
        (104, two(), &["#c81e1e", "#1e1ec8"]),
    ] {
        let mut shape = Arc::clone(&bare);
        Arc::make_mut(&mut shape).id = id;
        put_words(&mut shape, parts, rows);
        page.shapes.push(shape);
    }
    doc
}

/// The first save of `doc`, and what it took: in the pass that measures the members, or in `two`.
fn first_save(doc: &Document, two: bool) -> (Vec<u8>, WriteWork) {
    crate::fault::arm_words_have_a_pass(two);
    let mut work = WriteWork::default();
    let saved = write_counted(doc, None, &WriteOptions::default(), &mut work);
    crate::fault::arm_words_have_a_pass(false);
    (saved.unwrap_or_else(|e| panic!("not saved: {e}")).bytes, work)
}

/// **The one pass gives the file that two give, byte for byte**, with about half the work: the fingerprints stand where the second pass would have written them.
#[test]
fn one_pass_writes_the_file_that_two_passes_write() {
    let doc = drawing();
    let ((one, took), (two, both)) = (first_save(&doc, false), first_save(&doc, true));
    let content = |bytes: &[u8]| {
        let package = crate::package::Package::read(bytes, &Limits::default()).unwrap();
        String::from_utf8(package.part("content.xml").unwrap().to_vec()).unwrap()
    };
    assert_eq!(content(&one), content(&two));
    assert_eq!(content(&one).matches("dcx:fp-format=").count(), 7, "{}", content(&one));
    assert!(one == two, "the packages differ in another part");
    assert_eq!(((took.format_reads, took.member_reads), (both.format_reads, both.member_reads)), ((0, 1), (1, 2)));
    for (what, one, two) in [
        ("bytes scanned", took.scan_bytes, both.scan_bytes),
        ("bytes copied", took.bytes_copied, both.bytes_copied),
        ("start tags", took.attribute_bytes, both.attribute_bytes),
        ("names", took.checked_name_bytes, both.checked_name_bytes),
        ("attributes", took.attributes_written, both.attributes_written),
    ] {
        assert!(one > 0 && one * 10 <= two * 6, "{what}: {one} in one pass, {two} in two");
    }
}

/// The attribute goes where [`encode`] puts it among all that a shape's data can hold behind it.
#[test]
fn the_fingerprint_of_the_words_stands_where_the_data_has_it() {
    let keys = ["fp-as-master", "fp-c-EndArrow", "fp-foreign", "fp-format", "fp-master", "fp-name", "fp-s-Geometry-0", "fp-text", "fp-vsdx"];
    assert!(keys.iter().all(|key| Key::parse(key).is_some()));
    let fps = keys.iter().map(|key| ((*key).to_owned(), "0123456789abcdef".to_owned())).collect();
    let data = Tier2 { id: Some(7), name: Some("a".to_owned()), block_of_markup: true, fps, ..Tier2::default() };
    let names: Vec<String> = encode(&data).unwrap().unwrap().into_iter().map(|(name, _)| name).collect();
    let at = names.iter().position(|name| *name == Key::Format.attr()).unwrap();
    let behind: Vec<bool> = names.iter().map(|name| follows_the_words(name)).collect();
    assert_eq!(behind, (0..names.len()).map(|place| place > at).collect::<Vec<_>>(), "{names:?}");
}

/// [`TWO_GROUPS`] with two rectangles after the groups, whose words are `words` in the markup: both name the style `words`, whose data holds the words, and which the part defines `times` times.
fn with_words(words: [&str; 2], times: usize) -> String {
    let style = r#"<style:style style:name="words" style:family="graphic"><style:graphic-properties dcx:version="1" dcx:text="&lt;Text>ab&lt;/Text>"/></style:style>"#;
    let bold = r#"<style:style style:name="bold" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style></office:automatic-styles>"#;
    let names = concat!(
        r#"<office:document xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" "#,
        r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#
    );
    let shape = |(y, words): (u32, &str)| {
        format!(
            r#"<draw:rect draw:style-name="words" svg:x="1in" svg:y="{y}in" svg:width="1in" svg:height="1in"><text:p>{words}</text:p></draw:rect>"#
        )
    };
    let shapes: String = [6, 8].into_iter().zip(words).map(shape).collect();
    TWO_GROUPS
        .replacen("<office:document ", names, 1)
        .replace("</office:automatic-styles>", &format!("{}{bold}", style.repeat(times)))
        .replace("</draw:page>", &format!("{shapes}</draw:page>"))
}

/// The stamping of the drawing `xml` in the one pass of the model writer, with a change of its first group and with the words of the shapes from the place `from` on the page.
fn stamp_the_words(xml: &str, from: usize, work: &mut WriteWork) -> String {
    let (doc, read) = crate::read(xml.as_bytes(), &Limits::default()).unwrap();
    let page = doc.pages.get(0).unwrap();
    (work.member_positions, work.model_path) = (true, true);
    work.texts_unstamped = page.shapes.iter().skip(from).map(|shape| (page.id, shape.id)).collect();
    work.member_group_edits.insert((0, page.shapes.get(0).unwrap().id));
    let stamped = stamp(xml.as_bytes(), true, &doc, &read.index, &[], &Limits::default(), work).unwrap();
    stamped.bytes.map_or_else(|| xml.to_owned(), |bytes| String::from_utf8(bytes).unwrap())
}

/// Two shapes of one style and one formatting of their words have its one fingerprint, and the data is not stale by it.
#[test]
fn shapes_of_one_style_and_one_formatting_share_the_fingerprint() {
    let mut work = WriteWork::default();
    let stamped = stamp_the_words(&with_words([BOLD, BOLD], 1), 2, &mut work);
    assert!(work.words_stamped);
    assert_eq!(stamped.matches("dcx:fp-format=").count(), 1, "{stamped}");
    let (_, read) = crate::read(stamped.as_bytes(), &Limits::default()).unwrap();
    assert_eq!(read.warned("diacraft_stale"), 0, "{:?}", read.warnings);
}

/// **All the words are stamped or none**: a second pass gives two styles to shapes of one style whose words the markup formats otherwise, a style that the part defines twice is given no record, a shape
/// whose words the read finds no data of has no fingerprint, and a read that the memory does not hold tells none.
#[test]
fn where_one_text_cannot_be_stamped_none_is_and_a_second_pass_is_asked_for() {
    let roomy = u64::MAX;
    for (why, xml, from, memory_room) in [
        ("two looks on one style", with_words([BOLD, PLAIN], 1), 2, roomy),
        ("a style defined twice", with_words([PLAIN, PLAIN], 2), 2, roomy),
        ("a shape with no words", with_words([PLAIN, PLAIN], 1), 1, roomy),
        ("no room for the read", with_words([PLAIN, PLAIN], 1), 2, 60_000),
    ] {
        let mut work = WriteWork { memory_room, ..WriteWork::default() };
        let stamped = stamp_the_words(&xml, from, &mut work);
        assert!(!work.words_stamped && !stamped.contains("fp-format"), "{why}: {stamped}");
    }
}
