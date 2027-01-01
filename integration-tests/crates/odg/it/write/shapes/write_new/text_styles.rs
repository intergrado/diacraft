//! The paragraph styles that the new shapes of a file name for their texts: one for each style sheet that the texts are on.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Links, Owner, Resolver, RowKey, ShapeRef, SheetRef, Text, TextPart, Value};
use diacraft_odg::{WriteOptions, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{custom, open, open_bytes, part, real};
use crate::write::shapes::write_new::{push_shape, rectangle};

/// The common styles of the drawing: one for the lines and the fills, and two for the texts.
const COMMON: &str = r#"<style:style style:name="Box" style:family="graphic"/><style:style style:name="Lead" style:family="paragraph"/><style:style style:name="Note" style:family="paragraph"/>"#;

/// The common paragraph style `Head` says center, 14 points and red.
const HEAD: &str = r##"<style:style style:name="Head" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/><style:text-properties fo:font-size="14pt" fo:color="#ff0000"/></style:style>"##;

#[test]
fn new_shapes_whose_texts_are_on_two_style_sheets_name_two_paragraph_styles() {
    let mut o = open(&Drawing::a4().common(COMMON).page(&custom("s1", "1cm")));
    let sheet = |name: &str| o.doc.styles.iter().find(|style| [&style.name, &style.name_u].iter().any(|n| n.as_deref() == Some(name))).unwrap().id;
    let (look, sheets) = (sheet("Box"), [sheet("Lead"), sheet("Note")]);
    for (at, text) in [sheets[0], sheets[1], sheets[0], sheets[1]].into_iter().enumerate() {
        let id = o.index.next_id(0).unwrap() + u32::try_from(at).unwrap();
        let mut shape = rectangle(id, &format!("New.{at}"), (1.0 + 2.0 * at as f64, 3.0, 1.0, 1.0));
        Arc::make_mut(&mut shape.sheet).links = Links { line: Some(look), fill: Some(look), text: Some(text) };
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("words"))], ..Text::default() }));
        push_shape(&mut o.doc, shape);
    }
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let content = part(&saved.bytes, "content.xml");
    let of = |at: usize| {
        let element = content.split("<draw:").find(|element| element.contains(&format!("draw:name=\"New.{at}\""))).unwrap();
        element.split_once("draw:text-style-name=\"").unwrap().1.split('"').next().unwrap()
    };
    assert_eq!((of(0), of(1)), (of(2), of(3)), "{content}");
    assert_ne!(of(0), of(1), "{content}");
    for (name, parent) in [(of(0), "Lead"), (of(1), "Note")] {
        let style = content.split("<style:style ").find(|style| style.starts_with(&format!("style:name=\"{name}\""))).unwrap();
        assert!(style.contains(&format!("style:parent-style-name=\"{parent}\"")), "{style}");
    }
    // The paragraph style that a shape names gives no text link: read again, each is on the sheet of its line and fill.
    let back = open_bytes(saved.bytes);
    let texts: Vec<_> = back.doc.pages.get(0).unwrap().shapes.iter().filter(|s| s.name.as_deref().is_some_and(|n| n.starts_with("New."))).collect();
    assert_eq!(texts.iter().map(|shape| shape.sheet.links.text).collect::<Vec<_>>(), [Some(look); 4]);
}

/// The definition of the style that the first `tag` of `element` names in `content`.
fn named_by<'c>(content: &'c str, element: &str, tag: &str) -> &'c str {
    let name = element.split_once(&format!("<{tag} text:style-name=\"")).and_then(|(_, rest)| rest.split('"').next());
    let name = name.unwrap_or_else(|| panic!("no <{tag}> that names a style: {element}"));
    let tail = &content[content.find(&format!("style:name=\"{name}\"")).unwrap_or_else(|| panic!("no style {name}: {content}"))..];
    &tail[..tail.find("</style:style>").unwrap_or(tail.len())]
}

/// What the shape `name` shows for the cell `cell` of the first row of `section`, its own or what its style sheets give.
fn shows(doc: &Document, name: &str, section: &str, cell: &str) -> Value {
    let page = doc.pages.get(0).expect("a page");
    let at = page.shapes.iter().position(|shape| shape.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"));
    let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(page.id), path: vec![u32::try_from(at).unwrap()] });
    let found = Resolver::new(doc).resolve_or_root(&sheet, &CellAddr::in_row(section, None, RowKey::Ix(0), cell));
    found.and_then(|found| found.value.cell.and_then(|cell| cell.value.clone())).unwrap_or_else(|| panic!("no {section}.{cell}"))
}

/// A shape on a text style sheet that the file holds as a paragraph style says the sheet's look on its own paragraphs: LibreOffice gives a paragraph nothing of the style that the shape names, nor
/// of that style's parent. Saved as a new file and into the file, it reads back the same.
#[test]
fn a_new_shape_on_a_paragraph_style_sheet_says_its_look_on_its_paragraphs() {
    for new_file in [true, false] {
        let mut o = open(&Drawing::a4().common(HEAD).page(&custom("s1", "1cm")));
        let head = o.doc.styles.iter().find(|style| style.name_u.as_deref() == Some("Head")).expect("the sheet").id;
        let mut shape = rectangle(o.index.next_id(0).unwrap(), "Titled", (1.0, 3.0, 4.0, 1.0));
        Arc::make_mut(&mut shape.sheet).links = Links { line: Some(0), fill: Some(0), text: Some(head) };
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("words"))], ..Text::default() }));
        push_shape(&mut o.doc, shape);
        let bytes = if new_file {
            write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
        } else {
            real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}")).bytes
        };
        let content = part(&bytes, "content.xml");
        let element = content.split("<draw:").find(|element| element.contains("draw:name=\"Titled\"")).expect("the shape");
        let paragraph = named_by(&content, element, "text:p");
        assert!(paragraph.contains("fo:text-align=\"center\""), "new file {new_file}: {paragraph}");
        let span = named_by(&content, element, "text:span");
        assert!(span.contains("fo:font-size=\"14pt\"") && span.contains("fo:color=\"#ff0000\""), "new file {new_file}: {span}");
        let back = open_bytes(bytes);
        assert_eq!(shows(&back.doc, "Titled", "Paragraph", "HorzAlign").number(), Some(1.0), "new file {new_file}");
        assert_eq!(shows(&back.doc, "Titled", "Character", "Size").number(), Some(14.0 / 72.0), "new file {new_file}");
        assert_eq!(shows(&back.doc, "Titled", "Character", "Color").text(), "#FF0000", "new file {new_file}");
    }
}

/// A drawing written as a new file names, for each shape, the paragraph style that it named: the style stays while it has the same parent and puts the words at the same side as the shape's first
/// paragraph. Out and back, the shapes read with the same cells.
#[test]
fn a_new_file_of_a_drawing_names_the_paragraph_style_that_a_shape_named_and_reads_with_the_same_cells() {
    let p1 = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:margin-right="1cm"/><style:text-properties fo:font-size="10pt"/></style:style>"#;
    let rect = |name: &str, paragraph: &str| {
        format!(
            r#"<draw:rect draw:name="{name}" draw:text-style-name="P1" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm">{paragraph}</draw:rect>"#
        )
    };
    let shapes = rect("Bare", "<text:p>ab</text:p>") + &rect("Own", r#"<text:p text:style-name="P1">cd</text:p>"#);
    let o = open(&Drawing::a4().auto(p1).page(&shapes));
    let bytes = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes;
    let content = part(&bytes, "content.xml");
    for name in ["Bare", "Own"] {
        let element = content.split("<draw:rect").find(|element| element.contains(&format!("draw:name=\"{name}\""))).expect("the shape");
        let head = element.split('>').next().unwrap_or_default();
        assert!(head.contains("draw:text-style-name=\"P1\""), "{name}: {content}");
    }
    let back = open_bytes(bytes);
    for name in ["Bare", "Own"] {
        for (section, cell) in [("Paragraph", "HorzAlign"), ("Paragraph", "IndRight"), ("Character", "Size")] {
            assert_eq!(shows(&back.doc, name, section, cell).number(), shows(&o.doc, name, section, cell).number(), "{name}: {cell}");
        }
    }
}
