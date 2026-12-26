//! **What a text that says no size, no alignment and no line height is in another program, and in DiaCraft that reads it.**
//!
//! * LibreOffice draws text that says no size at 18 points where DiaCraft's root says 12, and takes no size from the default graphic style or from a shape's own style (measured in headless
//!   26.8.3.1), but it takes one from a span. A new shape whose text states no size on a row it is on has the characters of each paragraph in a span of one style that says the root's size, shared by every
//!   such text of the save; the reader holds that size as written and makes no row of it, so the model read back is the model saved.
//! * A text of a file whose default styles say no alignment is drawn left by LibreOffice, so the root read from it aligns left; a file that says its root's alignment on the default graphic style (the files
//!   DiaCraft writes) reads back as written.
//! * A text of a file whose default styles say no line height is drawn at a single line by LibreOffice, so the root and each later row read from it say so.
//! * A shape with only one empty paragraph has no text, and row 0 of `Paragraph` and `Character` is what that paragraph's style, its list and their parents set over the shape's own chain, so that
//!   words typed there look as another program shows them.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Lookup, Row, RowKey, Section, Shape, Text, TextPart, empty_text_as_read};
use diacraft_odg::{Limits, OriginalPackage, WriteOptions, read_partial, write_with};

use crate::support::drawing::{Drawing, cm, only, row_cell};
use crate::write::plan::write_core::{custom, open, open_bytes, part};
use crate::write::shapes::write_groups::cell;
use crate::write::shapes::write_new::{push_shape, rectangle};

// ------------------------------------------------------------------------------------------------------------------------------ the rows of an empty paragraph

/// `P1` is centred, and takes 14 points and bold from the common style `Lead`; `T1` is a run's italic; `L1` is a list of round bullets.
const LEAD: &str =
    r#"<style:style style:name="Lead" style:family="paragraph"><style:text-properties fo:font-size="14pt" fo:font-weight="bold"/></style:style>"#;

const P1: &str = concat!(
    r#"<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Lead"><style:paragraph-properties fo:text-align="center"/></style:style>"#,
    r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-style="italic"/></style:style>"#,
    r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="&#8226;"/></text:list-style>"#
);

fn words(text: &str) -> Arc<Text> {
    Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() })
}

/// A rectangle with `text`, holding no `Character` row.
fn said(id: u32, name: &str, text: &str) -> Shape {
    let mut shape = rectangle(id, name, (2.0 * f64::from(id), 3.0, 3.0, 1.5));
    shape.text = Some(words(text));
    // A shape of a drawing follows the root's text look, as the engine's copy of a new shape does.
    Arc::make_mut(&mut shape.sheet).links = diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) };
    shape
}

/// The `draw:custom-shape` elements of `content`, each with its text.
fn shapes_of(content: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = content;
    while let Some(at) = rest.find("<draw:custom-shape") {
        let tail = &rest[at..];
        let end = tail.find("</draw:custom-shape>").map_or(tail.len(), |e| e + "</draw:custom-shape>".len());
        out.push(&tail[..end]);
        rest = &tail[end..];
    }
    out
}

/// The style names the `text:span` elements of `element` name.
fn span_styles(element: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = element;
    while let Some(at) = rest.find("<text:span ") {
        let tail = &rest[at..];
        let Some(name) = tail.find("text:style-name=\"").map(|k| &tail[k + "text:style-name=\"".len()..]) else { break };
        out.push(name.split('"').next().unwrap_or_default().to_owned());
        rest = &tail[1..];
    }
    out
}

/// The definition of the automatic style `name` in `content`.
fn style_def<'c>(content: &'c str, name: &str) -> &'c str {
    let from = content.find(&format!("style:name=\"{name}\"")).unwrap_or_else(|| panic!("no style {name}: {content}"));
    let tail = &content[from..];
    &tail[..tail.find("</style:style>").map_or(tail.len(), |e| e + "</style:style>".len())]
}

fn saved(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

fn named<'d>(doc: &'d Document, name: &str) -> &'d Shape {
    doc.pages.get(0).and_then(|p| p.shapes.iter().find(|s| s.name_u.as_deref() == Some(name))).unwrap_or_else(|| panic!("no shape {name}"))
}

fn text_of(shape: &Shape) -> String {
    shape
        .text
        .as_ref()
        .map(|t| t.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect::<String>())
        .unwrap_or_default()
}

fn has_character_row(shape: &Shape) -> bool {
    shape.sheet.sections.iter().any(|s| s.name.as_str() == "Character" && !s.rows.is_empty())
}

/// New shapes whose text says no size have it in one span of one style that says the root's size, shared; the file read again holds the words and no row of the size.
#[test]
fn a_new_text_that_says_no_size_is_written_with_the_roots_size_in_one_shared_style() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    for (id, words) in [(11, "One"), (12, "Two\nlines"), (13, "Three")] {
        push_shape(&mut o.doc, said(id, &format!("R{id}"), words));
    }
    let bytes = saved(&o.doc);
    let content = part(&bytes, "content.xml");
    let shapes: Vec<&str> = shapes_of(&content).into_iter().filter(|s| s.contains("R1")).collect();
    assert_eq!(shapes.len(), 3, "{content}");
    let names: Vec<Vec<String>> = shapes.iter().map(|s| span_styles(s)).collect();
    assert_eq!(names[0].len(), 1, "one span for the paragraph of the first: {}", shapes[0]);
    assert_eq!(names[1].len(), 2, "one span for each paragraph of the second: {}", shapes[1]);
    assert!(names.iter().flatten().all(|n| *n == names[0][0]), "one style for every text: {names:?}");
    let style = style_def(&content, &names[0][0]);
    assert!(style.contains("style:family=\"text\""), "{style}");
    assert!(style.contains("fo:font-size=\"12pt\""), "the root's size, 12 points: {style}");
    assert!(style.contains("diacraft:default-size=\"true\""), "the size is marked as no row's: {style}");
    assert_eq!(content.matches("style:family=\"text\"").count(), 1, "no other text style is made: {content}");
    // The words and the shapes are what they were, and the reader makes no row of the size.
    let back = open_bytes(bytes);
    for (id, words) in [(11, "One"), (12, "Two\nlines"), (13, "Three")] {
        let shape = named(&back.doc, &format!("R{id}"));
        assert_eq!(text_of(shape).replace('\n', ""), words.replace('\n', ""), "the words of {id}");
        assert!(!has_character_row(shape), "the shape {id} holds no Character row: the size is no row's");
    }
}

/// A text whose rows all state a size is written as it was: no span of the default size is added.
#[test]
fn a_text_that_states_its_size_is_written_as_it_was() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let mut shape = said(21, "Sized", "Big words");
    let sheet = Arc::make_mut(&mut shape.sheet);
    let mut section = Section::new("Character", None);
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(diacraft_doc::CellName::new("Size"), cell(None, 0.25));
    section.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(section));
    push_shape(&mut o.doc, shape);
    let content = part(&saved(&o.doc), "content.xml");
    assert!(!content.contains("default-size"), "no size is said that the text did not need said: {content}");
    let shapes: Vec<&str> = shapes_of(&content).into_iter().filter(|s| s.contains("Sized") || s.contains("Big words")).collect();
    assert_eq!(shapes.len(), 1, "{content}");
    let spans = span_styles(shapes[0]);
    assert_eq!(spans.len(), 1, "the one span its row makes: {}", shapes[0]);
    assert!(style_def(&content, &spans[0]).contains("fo:font-size=\"18pt\""), "its own size, 18 points: {content}");
}

/// A save into an opened file writes the size for the new shape and leaves the file's shapes as they are.
#[test]
fn a_new_shape_in_an_opened_file_says_its_size_and_the_files_shapes_are_untouched() {
    let drawing = Drawing::a4().page(&format!(
        "{}<draw:custom-shape draw:name=\"Words\" svg:x=\"6cm\" svg:y=\"3cm\" svg:width=\"4cm\" svg:height=\"2.5cm\"><text:p>Left alone</text:p><draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"rectangle\"/></draw:custom-shape>",
        custom("s1", "1cm")
    ));
    let mut o = open(&drawing);
    push_shape(&mut o.doc, said(31, "Fresh", "Fresh words"));
    let written = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default()).expect("saved");
    let content = part(&written.bytes, "content.xml");
    let shapes = shapes_of(&content);
    let fresh = shapes.iter().find(|s| s.contains("Fresh words")).expect("the new shape");
    assert_eq!(span_styles(fresh).len(), 1, "{fresh}");
    let old = shapes.iter().find(|s| s.contains("Left alone")).expect("the file's shape");
    assert!(span_styles(old).is_empty(), "the file's own text is as it was: {old}");
    assert_eq!(content.matches("diacraft:default-size").count(), 1, "one shared style: {content}");
}

/// A shape the file held, written again as a new file, keeps its text as the file had it: another program's text is drawn as it draws it.
#[test]
fn a_shape_read_from_a_file_keeps_its_text_as_the_file_had_it() {
    let drawing = Drawing::a4().page(
        "<draw:custom-shape draw:name=\"Words\" svg:x=\"6cm\" svg:y=\"3cm\" svg:width=\"4cm\" svg:height=\"2.5cm\"><text:p>As read</text:p><draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"rectangle\"/></draw:custom-shape>",
    );
    let o = open(&drawing);
    let content = part(&saved(&o.doc), "content.xml");
    assert!(!content.contains("default-size"), "no size is added to a text of another program: {content}");
}

/// The size is held only when DiaCraft marks it: a span style of another program that says 12 points makes the row it always made.
#[test]
fn a_size_without_the_mark_is_a_row_and_a_size_with_it_is_not() {
    let styled = |mark: &str| {
        let drawing = Drawing::a4()
            .auto(&format!(
                "<style:style style:name=\"T9\" style:family=\"text\"><style:text-properties fo:font-size=\"12pt\"{mark}/></style:style>"
            ))
            .page(
                "<draw:custom-shape draw:name=\"Words\" svg:x=\"6cm\" svg:y=\"3cm\" svg:width=\"4cm\" svg:height=\"2.5cm\"><text:p><text:span text:style-name=\"T9\">Twelve</text:span></text:p><draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"rectangle\"/></draw:custom-shape>",
            );
        let (doc, _) = drawing.read();
        let shape = doc.pages.get(0).and_then(|p| p.shapes.get(0).cloned()).expect("the shape");
        has_character_row(&shape)
    };
    assert!(styled(""), "another program's 12 points is the size of a run");
    assert!(!styled(" diacraft:default-size=\"true\""), "DiaCraft's mark: the size is no row's");
}

/// The root's paragraph alignment as the root holds it.
fn root_alignment(doc: &Document) -> Option<f64> {
    match doc.style(0)?.sheet.lookup(&CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign")) {
        Lookup::Found(cell) => cell.value.as_ref()?.number(),
        _ => None,
    }
}

/// A file whose default styles say no alignment reads with a root that aligns left, as the program that wrote it draws such a paragraph; one that says centre reads centred.
#[test]
fn a_file_whose_default_styles_say_no_alignment_reads_left_and_one_that_says_centre_reads_centred() {
    let shape = "<draw:custom-shape draw:name=\"Words\" svg:x=\"6cm\" svg:y=\"3cm\" svg:width=\"4cm\" svg:height=\"2.5cm\"><text:p>Words</text:p><draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"rectangle\"/></draw:custom-shape>";
    let none = Drawing::a4().page(shape);
    assert_eq!(root_alignment(&none.read().0), Some(0.0), "no alignment said: left");
    let other = Drawing::a4()
        .common("<style:default-style style:family=\"graphic\"><style:text-properties fo:font-size=\"18pt\"/></style:default-style>")
        .page(shape);
    assert_eq!(root_alignment(&other.read().0), Some(0.0), "a default style that says no alignment: left");
    let centre = Drawing::a4()
        .common("<style:default-style style:family=\"graphic\"><style:paragraph-properties fo:text-align=\"center\"/></style:default-style>")
        .page(shape);
    assert_eq!(root_alignment(&centre.read().0), Some(1.0), "the default style says centre");
    let right = Drawing::a4()
        .common("<style:default-style style:family=\"graphic\"><style:paragraph-properties fo:text-align=\"end\"/></style:default-style>")
        .page(shape);
    assert_eq!(root_alignment(&right.read().0), Some(2.0), "the default style says right");
}

/// A new package says its root's alignment, so it reads back as written.
#[test]
fn a_new_package_reads_back_the_roots_alignment() {
    let back = open_bytes(saved(&Document::new_blank()));
    assert_eq!(root_alignment(&Document::new_blank()), Some(1.0), "DiaCraft's own root centres");
    assert_eq!(root_alignment(&back.doc), Some(1.0), "and reads back centred from the file it wrote");
}

/// **Every paragraph that says no alignment is left-aligned, the second of a text as the first**: a paragraph whose own style says something else (a margin) has a row of
/// its own, which states what it resolves to, the alignment the root is given among it. Without it the row reads the model's default, which centres the paragraph.
#[test]
fn a_second_paragraph_row_states_the_alignment_the_root_is_given() {
    let margin = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:margin-left="1cm"/></style:style>"#;
    let shape = r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><text:p>one</text:p><text:p text:style-name="P1">two</text:p></draw:rect>"#;
    let (doc, _) = Drawing::a4().auto(margin).page(shape).read();
    assert_eq!(root_alignment(&doc), Some(0.0));
    let read = crate::support::drawing::shape(&doc, 0, 0);
    let said = crate::support::drawing::row_cell(read, "Paragraph", None, 1, "HorzAlign").and_then(|c| c.value.as_ref()?.number());
    assert_eq!(said, Some(0.0), "the alignment the second paragraph's row states");
}

/// The root's line spacing as the root holds it: a negative number is a share of a line.
fn root_line_spacing(doc: &Document) -> Option<f64> {
    match doc.style(0)?.sheet.lookup(&CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "SpLine")) {
        Lookup::Found(cell) => cell.value.as_ref()?.number(),
        _ => None,
    }
}

/// A drawing whose default style of `family` has the paragraph properties `properties`, with one shape of words.
fn with_default(family: &str, properties: &str) -> Drawing {
    let style = format!("<style:default-style style:family=\"{family}\"><style:paragraph-properties {properties}/></style:default-style>");
    Drawing::a4().common(&style).page(r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><text:p>Words</text:p></draw:rect>"#)
}

/// **A file whose default styles say no line height reads at a single line, as the program that wrote it draws it**, and one that states a height reads as it
/// states it. `normal` sets no cell, so it reads as the root's single line too.
#[test]
fn a_file_whose_default_styles_say_no_line_height_reads_a_single_line_and_one_that_says_one_reads_as_it_says() {
    let bare = Drawing::a4().page(r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><text:p>Words</text:p></draw:rect>"#);
    assert_eq!(root_line_spacing(&bare.read().0), Some(-1.0), "no default style: a single line");
    let said = |family: &str, properties: &str| root_line_spacing(&with_default(family, properties).read().0);
    assert_eq!(said("graphic", r#"fo:text-align="center""#), Some(-1.0), "a default style that says none");
    assert_eq!(said("graphic", r#"fo:line-height="normal""#), Some(-1.0), "`normal` sets no cell: the single line");
    assert_eq!(said("graphic", r#"fo:line-height="120%""#), Some(-1.2));
    assert_eq!(said("paragraph", r#"fo:line-height="115%""#), Some(-1.15));
    let half = said("graphic", r#"fo:line-height="0.5cm""#).expect("a length");
    assert!((half - cm(0.5)).abs() < 1e-12, "{half}");
}

/// A new package says its root's line spacing on the default graphic style, so it reads back as written.
#[test]
fn a_new_package_reads_back_the_roots_line_spacing() {
    let back = open_bytes(saved(&Document::new_blank()));
    assert_eq!(root_line_spacing(&Document::new_blank()), Some(-1.2), "DiaCraft's own root spaces lines 1.2 to the line");
    assert_eq!(root_line_spacing(&back.doc), Some(-1.2), "and reads back so from the file it wrote");
}

/// The line spacing of a paragraph row from 1 where its chain says none is the root's too, as the alignment is: without it the row reads 1.2 lines.
#[test]
fn a_second_paragraph_row_states_the_line_spacing_the_root_is_given() {
    let margin = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:margin-left="1cm"/></style:style>"#;
    let shape = r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><text:p>one</text:p><text:p text:style-name="P1">two</text:p></draw:rect>"#;
    let (doc, _) = Drawing::a4().auto(margin).page(shape).read();
    assert_eq!(root_line_spacing(&doc), Some(-1.0));
    let read = crate::support::drawing::shape(&doc, 0, 0);
    let said = crate::support::drawing::row_cell(read, "Paragraph", None, 1, "SpLine").and_then(|c| c.value.as_ref()?.number());
    assert_eq!(said, Some(-1.0), "the line spacing the second paragraph's row states");
}

/// **A paragraph of a file that says no line height is written with none**: the later paragraph's row says the single line that the reader gave it, and a writer that said it would say what the
/// file did not.
#[test]
fn a_later_paragraph_of_a_file_that_says_no_line_height_is_written_with_none() {
    let margin = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:margin-left="1cm"/></style:style>"#;
    let shape = r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><text:p>one</text:p><text:p text:style-name="P1">two</text:p></draw:rect>"#;
    let (doc, _) = Drawing::a4().auto(margin).page(shape).read();
    let content = part(&saved(&doc), "content.xml");
    assert!(content.contains("fo:margin-left=\"1cm\""), "the second paragraph's own style is written: {content}");
    assert!(!content.contains("fo:line-height"), "no line height the file did not say: {content}");
}

/// The first shape of a drawing whose page holds `body`.
fn read_one(body: &str) -> Shape {
    only(&Drawing::a4().common(LEAD).auto(P1).page(body).read().0).clone()
}

fn rect_of(attrs: &str, inner: &str) -> String {
    format!(r#"<draw:rect{attrs} svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm">{inner}</draw:rect>"#)
}

fn number(shape: &Shape, section: &str, name: &str) -> Option<f64> {
    row_cell(shape, section, None, 0, name)?.value.as_ref()?.number()
}

/// How many rows the two sections of a text's look have.
fn look_rows(shape: &Shape) -> usize {
    shape.sheet.sections.iter().filter(|s| matches!(s.name.as_str(), "Paragraph" | "Character")).map(|s| s.rows.len()).sum()
}

/// Whatever element the shape is, what the style of its empty paragraph and that style's parent set is row 0, and there is no text.
#[test]
fn an_empty_paragraph_gives_the_rows_that_words_typed_there_are_on() {
    let inner = r#"<text:p text:style-name="P1"/>"#;
    let frame = r#"svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm""#;
    for (what, body) in [
        ("a rectangle", rect_of("", inner)),
        (
            "a custom shape",
            format!(
                r#"<draw:custom-shape {frame}>{inner}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#
            ),
        ),
        ("a text box", format!("<draw:frame {frame}><draw:text-box>{inner}</draw:text-box></draw:frame>")),
        ("a line", format!(r#"<draw:line svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm">{inner}</draw:line>"#)),
    ] {
        let shape = read_one(&body);
        assert!(shape.text.is_none(), "{what}: no characters, no text");
        assert_eq!(number(&shape, "Paragraph", "HorzAlign"), Some(1.0), "{what}: centred");
        assert!(number(&shape, "Character", "Size").is_some_and(|size| (size - 14.0 / 72.0).abs() < 1e-9), "{what}: 14 points");
        assert_eq!(number(&shape, "Character", "Style"), Some(1.0), "{what}: bold");
        assert_eq!(empty_text_as_read(&shape), Some(true), "{what}: the paragraph says the rows");
    }
}

/// The vector: at the right and bold by its own style, 14 points by the parent.
#[test]
fn an_empty_paragraph_at_the_right_gives_the_right() {
    let own = r#"<style:style style:name="P2" style:family="paragraph" style:parent-style-name="Size"><style:paragraph-properties fo:text-align="end"/><style:text-properties fo:font-weight="bold"/></style:style>"#;
    let parent = r#"<style:style style:name="Size" style:family="paragraph"><style:text-properties fo:font-size="14pt"/></style:style>"#;
    let shape = only(&Drawing::a4().common(parent).auto(own).page(&rect_of("", r#"<text:p text:style-name="P2"/>"#)).read().0).clone();
    assert!(shape.text.is_none());
    assert_eq!((number(&shape, "Paragraph", "HorzAlign"), number(&shape, "Character", "Style")), (Some(2.0), Some(1.0)));
    assert!(number(&shape, "Character", "Size").is_some_and(|size| (size - 14.0 / 72.0).abs() < 1e-9));
}

/// A paragraph that sets nothing over the shape's own chain changes nothing: one with no style, and one with the style that the shape names for its text.
#[test]
fn an_empty_paragraph_that_sets_nothing_over_the_shape_gives_no_row() {
    let bare = read_one(&rect_of("", "<text:p/>"));
    assert_eq!((look_rows(&bare), empty_text_as_read(&bare)), (0, None));
    let named = r#" draw:text-style-name="P1""#;
    let (own, same) = (read_one(&rect_of(named, "<text:p/>")), read_one(&rect_of(named, r#"<text:p text:style-name="P1"/>"#)));
    assert_eq!(own.sheet, same.sheet, "the shape says it already");
    assert_eq!(empty_text_as_read(&same), None);
}

/// The empty item of a list has its bullet in the row. The row of runs is the paragraph's, and an empty span has none.
#[test]
fn an_empty_item_gives_its_bullet_and_an_empty_span_gives_nothing() {
    let item = read_one(&rect_of("", r#"<text:list text:style-name="L1"><text:list-item><text:p/></text:list-item></text:list>"#));
    assert!(item.text.is_none());
    assert_eq!((number(&item, "Paragraph", "Bullet"), empty_text_as_read(&item)), (Some(1.0), Some(true)));
    let span = read_one(&rect_of("", r#"<text:p text:style-name="P1"><text:span text:style-name="T1"/></text:p>"#));
    assert!(span.text.is_none());
    assert_eq!((number(&span, "Character", "Style"), look_rows(&span)), (Some(1.0), 2), "bold and not italic, one row of each");
}

/// The rows of an empty box are charged before they are made: each costs what its cells do, and a page of 200,000 boxes on one style of forty properties ends in the refusal that so many texts end in.
#[test]
fn a_page_of_empty_boxes_on_a_style_of_many_properties_is_refused_as_one_of_texts_is() {
    let style = concat!(
        r##"<style:style style:name="P9" style:family="paragraph"><style:paragraph-properties fo:text-align="center" fo:margin-left="1mm" fo:margin-right="2mm" fo:margin-top="3mm" "##,
        r##"fo:margin-bottom="4mm" fo:text-indent="5mm" fo:line-height="130%" style:writing-mode="rl-tb" fo:text-align-last="center" fo:keep-together="always" fo:widows="2" fo:orphans="2" "##,
        r##"style:tab-stop-distance="1cm"/><style:text-properties fo:font-size="14pt" style:font-size-asian="14pt" style:font-size-complex="14pt" fo:font-weight="bold" "##,
        r##"style:font-weight-asian="bold" style:font-weight-complex="bold" fo:font-style="italic" style:font-style-asian="italic" style:font-style-complex="italic" "##,
        r##"fo:font-variant="small-caps" fo:text-transform="uppercase" fo:color="#336699" fo:letter-spacing="1pt" style:text-scale="90%" style:text-position="super 58%" "##,
        r##"style:text-underline-style="solid" style:text-underline-type="double" style:text-underline-width="auto" style:text-underline-color="font-color" "##,
        r##"style:text-line-through-style="solid" style:text-line-through-type="single" style:text-overline-style="solid" fo:font-family="Harbour" fo:language="en" fo:country="GB" "##,
        r##"style:language-asian="ja" style:country-asian="JP"/></style:style>"##
    );
    let page = |inner: &str, boxes: usize| Drawing::a4().auto(style).page(&rect_of("", inner).repeat(boxes)).bytes();
    let (empty, words) = (r#"<text:p text:style-name="P9"/>"#, r#"<text:p text:style-name="P9">x</text:p>"#);
    // What a box more costs, and how many cells its rows hold.
    let each = |inner: &str| {
        let items = |boxes: usize| read_partial(&page(inner, boxes), &Limits::default()).1.work.items;
        (items(40) - items(20)) / 20
    };
    let shape = only(&Drawing::a4().auto(style).page(&rect_of("", empty)).read().0).clone();
    let rows = shape.sheet.sections.iter().filter(|s| matches!(s.name.as_str(), "Paragraph" | "Character")).flat_map(|s| s.rows.iter());
    let cells: usize = rows.map(|row| row.cells.len()).sum();
    assert!(cells >= 18, "the style gives {cells} cells");
    assert!(each(empty) >= each("<text:p/>") + 4 * cells as u64, "{} for a box, {} for a bare one, {cells} cells", each(empty), each("<text:p/>"));
    let refused = [empty, words].map(|inner| read_partial(&page(inner, 200_000), &Limits::default()).0.err().map(|e| e.class()));
    assert_eq!(refused, [Some("too_many_items"); 2]);
}
