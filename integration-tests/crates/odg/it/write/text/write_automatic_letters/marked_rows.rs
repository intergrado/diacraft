//! Letters of the automatic colour written: one that nobody coloured writes nothing and keeps its style, a colour takes the mark and its `loext:opacity` away on the level it is given
//! to, and a new automatic run says `style:use-window-font-color="true"` only where something above it gives a colour.
//!
//! LibreOffice writes `loext:opacity="0%"` beside the mark and draws the letters opaque; how that share is read is, item 4, so the rows below state the opaque `ColorTrans` themselves.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Row, RowKey, Section, TextPart, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, shape_mut};
use crate::write::text::write_runs::{chars, id_of, set_parts, shape, the_shape};

const LOEXT: &str = r#" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0""#;
const LETTERS: &str = r#"style:use-window-font-color="true" loext:opacity="0%" fo:font-size="20pt""#;

fn save(o: &Open) -> Written {
    let original = OriginalPackage { bytes: &o.bytes, index: &o.index };
    write_with(&o.doc, Some(&original), &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn style(name: &str, family: &str, attrs: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="{family}"><style:text-properties {attrs}/></style:style>"#)
}

fn drawing(common: &str, auto: &str, inner: &str) -> Drawing {
    let mut d = Drawing::a4().common(common).auto(auto).page(&shape("x", "1cm", inner));
    d.ns.push_str(LOEXT);
    d
}

/// A shape whose words `cd` are a span of the style `T1` with LibreOffice's automatic letters.
fn with_span() -> Drawing {
    drawing("", &style("T1", "text", LETTERS), r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#)
}

fn number(value: f64) -> Cell {
    Cell::constant(Value::from_number(value).unwrap())
}

/// Puts `cells` in the `Character` row `ix` of the shape's text, beside those it has.
fn put(o: &mut Open, ix: u32, cells: &[(&str, Cell)]) {
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    if !sheet.sections.iter().any(|s| s.name.as_str() == "Character") {
        sheet.sections.push(Arc::new(Section::new("Character", None)));
    }
    let section = Arc::make_mut(sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character").unwrap());
    if !section.rows.iter().any(|r| r.ix == Some(ix)) {
        section.rows.push(Arc::new(Row { ix: Some(ix), ..Row::default() }));
    }
    let row = Arc::make_mut(section.rows.iter_mut().find(|r| r.ix == Some(ix)).unwrap());
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell.clone());
    }
}

/// The start tag of the text properties of the style `name` in `text`.
fn properties(text: &str, name: &str) -> String {
    let at = text.find(&format!(r#"style:name="{name}""#)).unwrap_or_else(|| panic!("no style {name}: {text}"));
    let from = at + text[at..].find("<style:text-properties").expect("its text properties");
    text[from..].split('>').next().unwrap_or_default().to_owned()
}

/// The start tag of the text properties of the style of the span over `words`.
fn of_span(content: &str, words: &str) -> String {
    let end = content.find(&format!(">{words}</text:span>")).unwrap_or_else(|| panic!("no span over {words}: {content}"));
    let name = content[..end].rsplit('"').nth(1).expect("the name of its style");
    properties(content, name)
}

/// Whether the letters of the row that `words` stand on are automatic, by a cell of their own.
fn is_automatic(o: &Open, words: &str) -> Option<bool> {
    let shape = the_shape(&o.doc);
    let mut row = 0;
    for p in shape.text.iter().flat_map(|t| t.parts.iter()) {
        match p {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(c) if c.trim_end() == words => break,
            _ => {}
        }
    }
    match shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(row), "Color")) {
        diacraft_doc::Lookup::Found(cell) => Some(cell.is_automatic_colour()),
        _ => None,
    }
}

#[test]
fn a_file_with_automatic_letters_saved_with_no_edit_keeps_its_bytes() {
    let o = open(&with_span());
    let saved = save(&o);
    assert!(!saved.edited && saved.bytes == o.bytes);
}

#[test]
fn an_edit_of_the_words_leaves_the_style_of_automatic_letters_as_it_was() {
    let mut o = open(&with_span());
    set_parts(&mut o, vec![chars("ab"), TextPart::Cp(1), chars("cdX")]);
    let content = part(&save(&o).bytes, "content.xml");
    let style = of_span(&content, "cdX");
    assert!(style.contains(LETTERS) && !style.contains("fo:color"), "{style}");
}

#[test]
fn a_colour_given_to_automatic_letters_takes_the_mark_and_its_share_away() {
    for colour in ["#008000", "#000000"] {
        let mut o = open(&with_span());
        put(&mut o, 1, &[("Color", Cell::text_constant(colour)), ("ColorTrans", number(0.0))]);
        let saved = save(&o);
        let content = part(&saved.bytes, "content.xml");
        let style = of_span(&content, "cd");
        assert!(style.contains(&format!(r#"fo:color="{colour}""#)) && style.contains(r#"fo:font-size="20pt""#), "{style}");
        // The share beside the mark says nothing of the colour: with it the letters would be clear.
        assert!(!style.contains("use-window-font-color") && !style.contains(r#"opacity="0%""#), "{style}");
        assert_eq!(is_automatic(&open_bytes(saved.bytes), "cd"), Some(false));
    }
}

#[test]
fn a_colour_given_to_a_style_sheet_of_automatic_letters_takes_the_mark_and_its_share_away() {
    let common = format!(r#"<style:style style:name="standard" style:family="graphic"><style:text-properties {LETTERS}/></style:style>"#);
    let mut o = open(&drawing(&common, "", "<text:p>abcd</text:p>"));
    let at = o.doc.styles.iter().position(|style| style.name_u.as_deref() == Some("standard")).expect("the style sheet");
    let sheet = o.doc.styles.get_mut(at).unwrap();
    let cells = Arc::make_mut(&mut Arc::make_mut(sheet).sheet);
    for (name, cell) in [("Color", Cell::text_constant("#008000")), ("ColorTrans", number(0.0))] {
        cells.set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(0), name), cell).unwrap();
    }
    // A style sheet that changed is written with the whole drawing.
    let written = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let style = properties(&part(&written.bytes, "styles.xml"), "standard");
    assert!(style.contains(r##"fo:color="#008000""##) && style.contains(r#"fo:font-size="20pt""#), "{style}");
    assert!(!style.contains("use-window-font-color") && !style.contains("opacity"), "{style}");
}

#[test]
fn a_new_automatic_run_says_so_where_the_style_of_its_paragraph_gives_a_colour() {
    let auto = style("P1", "paragraph", r##"fo:color="#ff0000""##);
    let mut o = open(&drawing("", &auto, r#"<text:p text:style-name="P1">abcd</text:p>"#));
    set_parts(&mut o, vec![TextPart::Pp(0), chars("ab"), TextPart::Cp(1), chars("cd")]);
    put(&mut o, 1, &[("Color", Cell::automatic_colour()), ("Style", number(1.0))]);
    let saved = save(&o);
    let style = of_span(&part(&saved.bytes, "content.xml"), "cd");
    assert!(style.contains(r#"style:use-window-font-color="true""#) && !style.contains("fo:color"), "{style}");
    let back = open_bytes(saved.bytes);
    assert_eq!((is_automatic(&back, "ab"), is_automatic(&back, "cd")), (Some(false), Some(true)));
}

#[test]
fn a_part_of_automatic_words_over_a_coloured_paragraph_stays_automatic_when_it_is_made_bold() {
    let auto = format!("{}{}", style("P1", "paragraph", r##"fo:color="#ff0000""##), style("T1", "text", r#"style:use-window-font-color="true""#));
    let mut o = open(&drawing("", &auto, r#"<text:p text:style-name="P1"><text:span text:style-name="T1">abcd</text:span></text:p>"#));
    set_parts(&mut o, vec![TextPart::Pp(0), chars("ab"), TextPart::Cp(1), chars("cd")]);
    put(&mut o, 1, &[("Color", Cell::automatic_colour()), ("Style", number(1.0))]);
    let content = part(&save(&o).bytes, "content.xml");
    for words in ["ab", "cd"] {
        let style = of_span(&content, words);
        assert!(style.contains(r#"style:use-window-font-color="true""#), "{words}: {style}");
    }
}

#[test]
fn a_new_automatic_run_says_nothing_where_nothing_above_it_gives_a_colour() {
    let mut o = open(&drawing("", "", "<text:p>abcd</text:p>"));
    set_parts(&mut o, vec![chars("ab"), TextPart::Cp(1), chars("cd")]);
    put(&mut o, 1, &[("Color", Cell::automatic_colour()), ("Style", number(1.0))]);
    let content = part(&save(&o).bytes, "content.xml");
    let style = of_span(&content, "cd");
    assert!(style.contains(r#"fo:font-weight="bold""#) && !style.contains("color"), "{style}");
}

#[test]
fn an_opaque_automatic_run_under_see_through_letters_says_none_and_never_a_full_share() {
    let auto = style("P1", "paragraph", r##"fo:color="#ff0000" loext:opacity="50%""##);
    let mut o = open(&drawing("", &auto, r#"<text:p text:style-name="P1">abcd</text:p>"#));
    set_parts(&mut o, vec![TextPart::Pp(0), chars("ab"), TextPart::Cp(1), chars("cd")]);
    put(&mut o, 1, &[("Color", Cell::automatic_colour()), ("ColorTrans", number(0.0))]);
    let style = of_span(&part(&save(&o).bytes, "content.xml"), "cd");
    assert!(style.contains(r#"loext:opacity="0%""#) && style.contains(r#"use-window-font-color="true""#), "{style}");
}

#[test]
fn a_drawing_written_from_the_model_alone_keeps_the_letters_automatic() {
    let auto = format!("{}{}", style("P1", "paragraph", r##"fo:color="#ff0000""##), style("T1", "text", r#"style:use-window-font-color="true""#));
    let o = open(&drawing("", &auto, r#"<text:p text:style-name="P1">ab<text:span text:style-name="T1">cd</text:span></text:p>"#));
    let written = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let back = open_bytes(written.bytes);
    assert_eq!((is_automatic(&back, "ab"), is_automatic(&back, "cd")), (Some(false), Some(true)));
}

#[test]
fn a_new_drawing_says_black_on_the_default_graphic_style_and_reads_as_it_was() {
    let doc = diacraft_doc::Document::new_blank();
    let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let styles = part(&written.bytes, "styles.xml");
    let default = styles.split("<style:default-style").nth(1).expect("a default style");
    assert!(default.starts_with(r#" style:family="graphic""#) && default.contains(r##"fo:color="#000000""##), "{styles}");
    let colour = |doc: &diacraft_doc::Document| match doc.style(0).unwrap().sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"))
    {
        diacraft_doc::Lookup::Found(cell) => Some(cell.clone()),
        _ => None,
    };
    assert_eq!(colour(&open_bytes(written.bytes).doc), colour(&doc), "the root's own black");
}
