//! Saving letters of the automatic colour (item 4, R48 items 1 to 3). A save without a change keeps `style:use-window-font-color="true"` and
//! `loext:opacity="0%"` as the file wrote them. A level given a colour takes neither with it, and a share is written with a colour: the words come back as the drawing shows them.

mod fixed_black;
pub(crate) mod marked_rows;

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, shape_mut};
use crate::write::text::write_runs::{chars, id_of, set_parts, shape, the_shape};

const LOEXT: &str = r#" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0""#;

const AUTOMATIC: &str = r#"style:use-window-font-color="true" loext:opacity="0%""#;

fn save(o: &Open) -> Written {
    let original = OriginalPackage { bytes: &o.bytes, index: &o.index };
    write_with(&o.doc, Some(&original), &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"))
}

/// The drawing written from the model alone, as a drawing with no file behind it is.
fn save_new(o: &Open) -> Written {
    write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn text_style(name: &str, family: &str, parent: &str, attrs: &str) -> String {
    let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
    format!(r#"<style:style style:name="{name}" style:family="{family}"{parent}><style:text-properties {attrs}/></style:style>"#)
}

/// `ab` and a span `cd` of the automatic text style `T1`, which says the automatic colour.
fn spanned() -> Drawing {
    let mut d = Drawing::a4().auto(&text_style("T1", "text", "", AUTOMATIC)).page(&shape(
        "x",
        "1cm",
        r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#,
    ));
    d.ns.push_str(LOEXT);
    d
}

/// `abcd` with no style of its own, under the graphic style `standard` of the shape's style `gr1`, as LibreOffice writes a shape with words.
fn under_standard() -> Drawing {
    let custom = shape("x", "1cm", "<text:p>abcd</text:p>").replace("draw:name=\"x\"", "draw:name=\"x\" draw:style-name=\"gr1\"");
    let mut d =
        Drawing::a4().common(&text_style("standard", "graphic", "", AUTOMATIC)).auto(&text_style("gr1", "graphic", "standard", "")).page(&custom);
    d.ns.push_str(LOEXT);
    d
}

/// Puts the cell `name` of the `Character` row `ix` of the shape's own sheet to `value`, with the row's other cells left as they are.
fn set_cell(o: &mut Open, ix: u32, name: &str, value: Value) {
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    if !sheet.sections.iter().any(|s| s.name.as_str() == "Character") {
        sheet.sections.push(Arc::new(Section::new("Character", None)));
    }
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character").expect("a Character section");
    let rows = &mut Arc::make_mut(section).rows;
    if !rows.iter().any(|r| r.ix == Some(ix)) {
        rows.push(Arc::new(Row { ix: Some(ix), ..Row::default() }));
    }
    let row = rows.iter_mut().find(|r| r.ix == Some(ix)).expect("the row");
    Arc::make_mut(row).cells.insert(CellName::new(name), Cell::constant(value));
}

fn red() -> Value {
    Value::from_text("#ff0000")
}

/// The text properties of the style that the span or paragraph holding `words` names, in `content`.
fn properties_of(content: &str, words: &str) -> String {
    let at = content.find(&format!(">{words}<")).unwrap_or_else(|| panic!("no {words}: {content}"));
    let tag = &content[content[..at].rfind('<').expect("a tag")..at];
    let name =
        tag.split("text:style-name=\"").nth(1).and_then(|s| s.split('"').next()).unwrap_or_else(|| panic!("{words} names no style: {content}"));
    let style = content.split(&format!("style:name=\"{name}\"")).nth(1).unwrap_or_else(|| panic!("no style {name}: {content}"));
    let style = style.split("</style:style>").next().unwrap_or_default();
    let from = style.find("<style:text-properties").unwrap_or_else(|| panic!("{name} has no text properties: {content}"));
    style[from..].split('>').next().unwrap_or_default().to_owned()
}

/// The `ColorTrans` and `Color` the shape draws row `ix` with.
fn drawn(o: &Open, ix: u32) -> (f64, String) {
    use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, ShapeRef, SheetRef};
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(o.doc.pages.get(0).expect("a page").id), 0));
    let resolver = Resolver::new(&o.doc);
    let cell = |name: &str| resolver.resolve_or_root(&at, &CellAddr::in_row("Character", None, RowKey::Ix(ix), name)).and_then(|r| r.value.cell);
    let share = cell("ColorTrans").and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(0.0);
    let colour = cell("Color").and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase()).unwrap_or_default();
    (share, colour)
}

#[test]
fn a_save_without_a_change_keeps_the_automatic_colour_and_its_nought() {
    for d in [spanned(), under_standard()] {
        let o = open(&d);
        let saved = save(&o);
        assert!(!saved.edited && saved.bytes == o.bytes);
        let both = part(&saved.bytes, "content.xml") + &part(&saved.bytes, "styles.xml");
        assert_eq!(both.matches(AUTOMATIC).count(), 1, "{both}");
        assert_eq!(drawn(&o, 0).0, 0.0, "the open shows the words");
    }
}

#[test]
fn a_new_colour_of_a_run_of_the_automatic_colour_is_written_with_its_own_opacity() {
    let mut o = open(&spanned());
    set_cell(&mut o, 1, "Color", red());
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    let said = properties_of(&content, "cd");
    assert!(said.contains(r##"fo:color="#ff0000""##), "{said}");
    assert!(!said.contains("loext:opacity") && !said.contains("use-window-font-color"), "{said}");
    let back = open_bytes(saved.bytes);
    assert_eq!(drawn(&back, 1).0, 0.0);
    assert!(drawn(&back, 1).1.contains("#ff0000"), "{:?}", drawn(&back, 1));
}

#[test]
fn a_new_colour_of_words_under_the_automatic_colour_of_a_style_is_written_with_its_own_opacity() {
    let mut o = open(&under_standard());
    set_cell(&mut o, 0, "Color", red());
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains(r##"fo:color="#ff0000""##), "{content}");
    let back = open_bytes(saved.bytes);
    assert_eq!(drawn(&back, 0).0, 0.0, "{content}");
    assert!(drawn(&back, 0).1.contains("#ff0000"), "{:?}", drawn(&back, 0));
}

#[test]
fn a_run_of_the_automatic_colour_made_see_through_is_written_with_a_colour() {
    for (share, written) in [(0.5, r#"loext:opacity="50%""#), (1.0, r#"loext:opacity="0%""#)] {
        let mut o = open(&spanned());
        set_cell(&mut o, 1, "ColorTrans", Value::from_number(share).expect("a number"));
        let saved = save(&o);
        let content = part(&saved.bytes, "content.xml");
        let said = properties_of(&content, "cd");
        assert!(said.contains(written) && said.contains(r##"fo:color="#000000""##), "{said}");
        assert!(!said.contains("use-window-font-color"), "{said}");
        assert_eq!(drawn(&open_bytes(saved.bytes), 1).0, share, "{said}");
    }
}

#[test]
fn a_new_colour_of_a_run_under_a_see_through_paragraph_says_its_share() {
    let auto = format!(
        "{}{}",
        text_style("P1", "paragraph", "", r#"style:use-window-font-color="true" loext:opacity="50%""#),
        text_style("T1", "text", "", r#"fo:font-weight="bold""#)
    );
    let mut d = Drawing::a4().auto(&auto).page(&shape(
        "x",
        "1cm",
        r#"<text:p text:style-name="P1">ab<text:span text:style-name="T1">cd</text:span></text:p>"#,
    ));
    d.ns.push_str(LOEXT);
    let mut o = open(&d);
    assert_eq!(drawn(&o, 1).0, 0.5);
    set_cell(&mut o, 1, "Color", red());
    let saved = save(&o);
    let said = properties_of(&part(&saved.bytes, "content.xml"), "cd");
    assert!(said.contains(r#"loext:opacity="50%""#), "{said}");
    assert_eq!(drawn(&open_bytes(saved.bytes), 1).0, 0.5, "{said}");
}

#[test]
fn a_new_colour_is_not_hidden_in_a_drawing_written_from_the_model_alone() {
    for (d, ix) in [(spanned(), 1), (under_standard(), 0)] {
        let mut o = open(&d);
        set_cell(&mut o, ix, "Color", red());
        let saved = save_new(&o);
        let back = open_bytes(saved.bytes.clone());
        let content = part(&saved.bytes, "content.xml");
        assert_eq!(drawn(&back, ix).0, 0.0, "{content}");
        assert!(drawn(&back, ix).1.contains("#ff0000"), "{:?} {content}", drawn(&back, ix));
    }
}

/// The style sheet of the common graphic style `standard`, put to the colour red.
fn redden_standard(o: &mut Open) {
    let at = o.doc.styles.iter().position(|s| s.ext.get().and_then(|d| d.odf.name.as_deref()) == Some("standard")).expect("the style sheet");
    let style = o.doc.styles.get_mut(at).expect("the style sheet");
    let sheet = Arc::make_mut(&mut Arc::make_mut(style).sheet);
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character").expect("a Character section");
    let row = Arc::make_mut(section).rows.iter_mut().find(|r| r.ix == Some(0)).expect("the row");
    Arc::make_mut(row).cells.insert(CellName::new("Color"), Cell::constant(red()));
}

#[test]
fn a_new_colour_of_a_style_is_not_said_beside_the_automatic_colour() {
    let mut o = open(&under_standard());
    redden_standard(&mut o);
    let saved = save_new(&o);
    let styles = part(&saved.bytes, "styles.xml");
    let said: Vec<&str> =
        styles.split("<style:text-properties").skip(1).map(|s| s.split('>').next().unwrap_or_default()).filter(|s| s.contains("#ff0000")).collect();
    assert!(!said.is_empty(), "{styles}");
    for properties in said {
        assert!(!properties.contains("use-window-font-color") && !properties.contains(r#"loext:opacity="0%""#), "{properties}");
    }
    assert_eq!(drawn(&open_bytes(saved.bytes), 0).0, 0.0);
}

#[test]
fn an_edit_of_the_words_leaves_them_of_the_automatic_colour() {
    let mut o = open(&spanned());
    set_parts(&mut o, vec![chars("ab"), diacraft_doc::TextPart::Cp(1), chars("cde")]);
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    let said = properties_of(&content, "cde");
    assert!(said.contains(AUTOMATIC), "{said}");
    let back = open_bytes(saved.bytes);
    assert_eq!(drawn(&back, 1).0, 0.0);
    assert_eq!(the_shape(&back.doc).text.as_ref().map(|t| t.parts.len()), the_shape(&o.doc).text.as_ref().map(|t| t.parts.len()));
}

#[test]
fn a_new_graphic_style_of_a_shape_with_no_words_keeps_the_automatic_colour_and_its_nought() {
    let gr1 = format!(
        r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4"/><style:text-properties {AUTOMATIC}/></style:style>"##
    );
    let custom = shape("x", "1cm", "").replace("draw:name=\"x\"", "draw:name=\"x\" draw:style-name=\"gr1\"");
    let mut d = Drawing::a4().auto(&gr1).page(&custom);
    d.ns.push_str(LOEXT);
    let mut o = open(&d);
    let id = id_of(&o.doc);
    Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).cells.insert(CellName::new("FillForegnd"), Cell::constant(Value::from_text("#336699")));
    let content = part(&save(&o).bytes, "content.xml");
    assert!(content.contains("#336699"), "{content}");
    let said: Vec<&str> = content.split("<style:text-properties").skip(1).map(|s| s.split('>').next().unwrap_or_default()).collect();
    assert!(!said.is_empty(), "the new style says the text properties too: {content}");
    for properties in said {
        assert!(properties.contains(AUTOMATIC), "{properties}");
    }
}
