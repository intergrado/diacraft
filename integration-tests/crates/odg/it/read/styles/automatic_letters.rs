//! Letters of the automatic colour and the share that goes with a colour (item 4). LibreOffice writes automatic letters as
//! `style:use-window-font-color="true"` with `loext:opacity="0%"` on `style:text-properties` and draws them opaque. A share belongs to the colour: the nearest level that says one gives it, but
//! none from above the level that gives the colour. Letters are automatic where the level of the colour says `true`, and where no level says a colour.

use diacraft_doc::{Cell, CellAddr, Document, Lookup, Owner, Resolver, RowKey, ShapeRef, SheetRef, Value};

use crate::read::gradient::gradient_angles::LIBREOFFICE_7;
use crate::read::text::read_old_program_words::flat;
use crate::support::drawing::{Drawing, meta, only, row_cell};
use crate::write::text::write_runs::shape;

const LOEXT: &str = r#" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0""#;

/// What LibreOffice writes for the automatic colour.
pub(crate) const AUTOMATIC: &str = r#"style:use-window-font-color="true" loext:opacity="0%""#;

/// A colour of its own at 0%: nothing to see.
const RED_AT_NOUGHT: &str = r##"fo:color="#ff0000" loext:opacity="0%""##;

const DIACRAFT_GENERATOR: &str = "DiaCraft/0.3.0";
const FIXED_BLACK: &str = r##"fo:color="#000000""##;

/// A style of the family `family` whose text properties say `attrs`, with `parent` for its parent style when it has one.
fn style(name: &str, family: &str, parent: &str, attrs: &str) -> String {
    let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
    format!(r#"<style:style style:name="{name}" style:family="{family}"{parent}><style:text-properties {attrs}/></style:style>"#)
}

/// A drawing with the automatic styles `auto`, the common styles `common` and a shape `x` that holds `inner`.
fn drawing(common: &str, auto: &str, inner: &str) -> Drawing {
    let mut d = Drawing::a4().common(common).auto(auto).page(&shape("x", "1cm", inner));
    d.ns.push_str(LOEXT);
    d
}

/// The shape `x` as it draws row `ix` of its `Character` section, by the shape's own cells and then its style sheets'.
fn drawn(doc: &Document, ix: u32) -> f64 {
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(doc.pages.get(0).expect("a page").id), 0));
    let at = CellAddr::in_row("Character", None, RowKey::Ix(ix), "ColorTrans");
    let found = Resolver::new(doc).resolve_or_root(&sheet, &at);
    found.and_then(|found| found.value.cell?.value.as_ref().and_then(Value::number)).unwrap_or(0.0)
}

/// The `ColorTrans` of the row `ix` of the shape's own sheet.
fn own(doc: &Document, ix: u32) -> Option<f64> {
    row_cell(only(doc), "Character", None, ix, "ColorTrans").and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

/// The text `ab` with the span `cd` of the automatic text style `T1`, which says `attrs`.
fn span(attrs: &str) -> Drawing {
    drawing("", &style("T1", "text", "", attrs), r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#)
}

#[test]
fn letters_of_the_automatic_colour_at_nought_are_opaque() {
    let (doc, _) = span(AUTOMATIC).read();
    assert_eq!(drawn(&doc, 1), 0.0, "{:?}", own(&doc, 1));
}

#[test]
fn letters_of_the_automatic_colour_at_a_hundred_are_opaque_and_at_fifty_half_see_through() {
    let (full, _) = span(r#"style:use-window-font-color="true" loext:opacity="100%""#).read();
    assert_eq!(drawn(&full, 1), 0.0);
    let (half, _) = span(r#"style:use-window-font-color="true" loext:opacity="50%""#).read();
    assert_eq!(drawn(&half, 1), 0.5);
}

#[test]
fn letters_of_a_colour_of_their_own_at_nought_are_not_to_be_seen() {
    let (doc, _) = span(RED_AT_NOUGHT).read();
    assert_eq!(drawn(&doc, 1), 1.0);
    let (said_false, _) = span(r##"fo:color="#ff0000" style:use-window-font-color="false" loext:opacity="0%""##).read();
    assert_eq!(drawn(&said_false, 1), 1.0, "`false` says nothing, and the colour stands");
}

#[test]
fn letters_that_no_level_gives_a_colour_are_automatic() {
    for attrs in [r#"loext:opacity="0%""#, r#"style:use-window-font-color="false" loext:opacity="0%""#] {
        let (doc, _) = span(attrs).read();
        assert_eq!(drawn(&doc, 1), 0.0, "{attrs}");
    }
}

#[test]
fn a_false_under_a_true_leaves_the_colour_automatic() {
    let (doc, _) = parents(AUTOMATIC, r#"style:use-window-font-color="false""#).read();
    assert_eq!(drawn(&doc, 0), 0.0);
}

#[test]
fn a_colour_and_the_automatic_colour_on_one_style_are_the_automatic_one() {
    let (doc, _) = span(&format!(r##"fo:color="#ff0000" {AUTOMATIC}"##)).read();
    assert_eq!(drawn(&doc, 1), 0.0);
}

/// A paragraph style `P1` and a span style `T1` over the words `cd`.
fn two_levels(paragraph: &str, run: &str) -> Drawing {
    let auto = format!("{}{}", style("P1", "paragraph", "", paragraph), style("T1", "text", "", run));
    drawing("", &auto, r#"<text:p text:style-name="P1">ab<text:span text:style-name="T1">cd</text:span></text:p>"#)
}

#[test]
fn a_span_s_colour_over_a_paragraph_s_automatic_colour_is_not_to_be_seen_at_nought() {
    let (doc, _) = two_levels(AUTOMATIC, RED_AT_NOUGHT).read();
    assert_eq!((drawn(&doc, 0), drawn(&doc, 1)), (0.0, 1.0));
}

#[test]
fn a_span_s_automatic_colour_over_a_paragraph_s_colour_at_nought_is_opaque() {
    let (doc, _) = two_levels(RED_AT_NOUGHT, r#"style:use-window-font-color="true""#).read();
    assert_eq!((drawn(&doc, 0), drawn(&doc, 1)), (1.0, 0.0));
}

#[test]
fn a_span_that_says_a_colour_and_no_share_is_opaque_under_the_paragraph_s_share() {
    for (paragraph, said) in [(AUTOMATIC, 0.0), (r#"style:use-window-font-color="true" loext:opacity="50%""#, 0.5)] {
        let (doc, _) = two_levels(paragraph, r##"fo:color="#ff0000""##).read();
        assert_eq!((drawn(&doc, 0), drawn(&doc, 1)), (said, 0.0), "{paragraph}");
        assert_eq!(own(&doc, 1), Some(0.0), "the cell is written where a level above has another value");
    }
}

#[test]
fn a_colour_of_its_own_takes_no_share_from_the_colour_above_it() {
    let red = r##"fo:color="#ff0000" loext:opacity="50%""##;
    let (blue, _) = two_levels(red, r##"fo:color="#0000ff""##).read();
    assert_eq!((drawn(&blue, 0), drawn(&blue, 1)), (0.5, 0.0));
    let (plain, _) = two_levels(red, r#"fo:font-weight="bold""#).read();
    assert_eq!((drawn(&plain, 0), drawn(&plain, 1)), (0.5, 0.5), "a span that says no colour keeps the paragraph's share");
}

/// The common paragraph style `Base` says `parent`, and the paragraph's own style `P1` says `child` over it.
fn parents(parent: &str, child: &str) -> Drawing {
    let common = style("Base", "paragraph", "", parent);
    let auto = style("P1", "paragraph", "Base", child);
    drawing(&common, &auto, r#"<text:p text:style-name="P1">ab</text:p>"#)
}

#[test]
fn a_child_style_of_the_automatic_colour_under_a_parent_of_a_colour_is_opaque_and_the_other_way_round_is_not_to_be_seen() {
    let (under_colour, _) = parents(RED_AT_NOUGHT, r#"style:use-window-font-color="true""#).read();
    assert_eq!(drawn(&under_colour, 0), 0.0);
    let (under_automatic, _) = parents(AUTOMATIC, RED_AT_NOUGHT).read();
    assert_eq!(drawn(&under_automatic, 0), 1.0);
}

/// The graphic style `standard` of LibreOffice, over the shape's own graphic style `gr1`.
fn standard(attrs: &str, inner: &str) -> Drawing {
    let common = style("standard", "graphic", "", attrs);
    let auto = style("gr1", "graphic", "standard", "");
    let custom = shape("x", "1cm", inner).replace("draw:name=\"x\"", "draw:name=\"x\" draw:style-name=\"gr1\"");
    let mut d = Drawing::a4().common(&common).auto(&auto).page(&custom);
    d.ns.push_str(LOEXT);
    d
}

#[test]
fn words_under_the_graphic_style_of_a_file_of_libreoffice_are_drawn() {
    let (doc, _) = standard(AUTOMATIC, "<text:p>abcd</text:p>").read();
    assert_eq!(drawn(&doc, 0), 0.0);
    let sheet = doc.styles.iter().find(|s| s.ext.get().and_then(|d| d.odf.name.as_deref()) == Some("standard")).expect("the style sheet");
    let row = sheet.sheet.sections.iter().filter(|s| s.name.as_str() == "Character").flat_map(|s| s.rows.iter()).find(|r| r.ix == Some(0));
    let share = row.and_then(|r| r.cells.get("ColorTrans")).and_then(|c| c.value.as_ref()).and_then(Value::number);
    assert_eq!(share.unwrap_or(0.0), 0.0, "the style sheet holds the same");
}

#[test]
fn words_under_a_default_style_of_the_automatic_colour_are_drawn() {
    let common = format!(r#"<style:default-style style:family="graphic"><style:text-properties {AUTOMATIC}/></style:default-style>"#);
    let (doc, _) = drawing(&common, "", "<text:p>abcd</text:p>").read();
    assert_eq!(drawn(&doc, 0), 0.0);
}

#[test]
fn the_words_of_a_list_level_are_drawn() {
    let bullet = format!(
        r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="&#8226;"><style:text-properties {AUTOMATIC}/></text:list-level-style-bullet><text:list-level-style-bullet text:level="2" text:bullet-char="&#8226;"><style:text-properties {AUTOMATIC}/></text:list-level-style-bullet></text:list-style>"#
    );
    let auto = format!("{}{bullet}", style("P1", "paragraph", "", AUTOMATIC));
    let list = r#"<text:list text:style-name="L1"><text:list-item><text:p text:style-name="P1">one</text:p><text:list><text:list-item><text:p text:style-name="P1">two</text:p></text:list-item></text:list></text:list-item></text:list>"#;
    let (doc, _) = drawing("", &auto, list).read();
    assert_eq!((drawn(&doc, 0), drawn(&doc, 1)), (0.0, 0.0));
}

#[test]
fn a_child_that_says_the_automatic_colour_anew_takes_no_share_from_its_parent() {
    let half = r#"style:use-window-font-color="true" loext:opacity="50%""#;
    let (anew, _) = parents(half, r#"style:use-window-font-color="true""#).read();
    assert_eq!(drawn(&anew, 0), 0.0);
    let (under, _) = parents(half, r#"fo:font-weight="bold""#).read();
    assert_eq!(drawn(&under, 0), 0.5);
}

#[test]
fn a_child_of_a_colour_under_a_graphic_style_of_the_automatic_colour_is_opaque() {
    for said in [AUTOMATIC, r#"style:use-window-font-color="true" loext:opacity="50%""#] {
        let common = format!("{}{}", style("Base", "graphic", "", said), style("Red", "graphic", "Base", r##"fo:color="#ff0000""##));
        let auto = style("gr1", "graphic", "Red", "");
        let custom = shape("x", "1cm", "<text:p>abcd</text:p>").replace("draw:name=\"x\"", "draw:name=\"x\" draw:style-name=\"gr1\"");
        let mut d = Drawing::a4().common(&common).auto(&auto).page(&custom);
        d.ns.push_str(LOEXT);
        let (doc, _) = d.read();
        assert_eq!(drawn(&doc, 0), 0.0, "{said}");
    }
}

/// The default graphic style with the given attributes on its text properties.
pub(crate) fn default_graphic_text(attrs: &str) -> String {
    format!(r#"<style:default-style style:family="graphic"><style:text-properties {attrs}/></style:default-style>"#)
}

/// A shape with a plain run followed by a styled run.
pub(crate) fn diacraft_letters(generator: Option<&str>, default_style: &str, span_attrs: &str) -> Drawing {
    let auto = style("T1", "text", "", span_attrs);
    let mut made = drawing(default_style, &auto, r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#);
    made.meta = generator.map(meta);
    made
}

fn root_colour(doc: &Document) -> &Cell {
    let addr = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    match doc.style(0).expect("the root style").sheet.lookup(&addr) {
        Lookup::Found(cell) => cell,
        _ => panic!("the root style has no text colour"),
    }
}

fn second_colour(doc: &Document) -> &Cell {
    row_cell(only(doc), "Character", None, 1, "Color").expect("the second run has a colour")
}

/// The root and the second run each state black without an automatic mark.
pub(crate) fn assert_fixed_black(doc: &Document) {
    for cell in [root_colour(doc), second_colour(doc)] {
        assert!(cell.raw.get("DiaCraftAutomaticColor").is_none(), "{cell:?}");
        assert!(matches!(cell.value.as_ref().map(Value::text), Some("0" | "#000000")), "{cell:?}");
    }
}

#[test]
fn diacraft_files_without_a_colour_keep_black_in_the_root_and_the_runs() {
    for default in ["", r#"style:use-window-font-color="false""#] {
        let made = diacraft_letters(Some(DIACRAFT_GENERATOR), &default_graphic_text(default), r#"fo:font-weight="bold""#);
        assert_fixed_black(&made.read().0);
    }
}

#[test]
fn flat_diacraft_files_without_a_colour_keep_black_in_the_root_and_the_runs() {
    let made = diacraft_letters(Some(DIACRAFT_GENERATOR), "", r#"fo:font-weight="bold""#);
    let (doc, _) = diacraft_odg::read(&flat(&made, DIACRAFT_GENERATOR), &diacraft_odg::Limits::default()).unwrap();
    assert_fixed_black(&doc);
}

#[test]
fn diacraft_files_keep_a_colour_stated_in_a_default_or_a_span() {
    let default = default_graphic_text(AUTOMATIC);
    let (doc, _) = diacraft_letters(Some(DIACRAFT_GENERATOR), &default, r#"fo:font-weight="bold""#).read();
    assert!(root_colour(&doc).is_automatic_colour());
    assert!(second_colour(&doc).is_automatic_colour());
    let (doc, _) = diacraft_letters(Some(DIACRAFT_GENERATOR), "", AUTOMATIC).read();
    assert!(second_colour(&doc).is_automatic_colour());
    let (doc, _) = diacraft_letters(Some(DIACRAFT_GENERATOR), &default_graphic_text(FIXED_BLACK), RED_AT_NOUGHT).read();
    assert!(!root_colour(&doc).is_automatic_colour());
    assert_eq!(second_colour(&doc).value.as_ref().map(Value::text), Some("#FF0000"));
}

#[test]
fn files_without_the_diacraft_generator_keep_unstated_colours_automatic() {
    for generator in [None, Some(LIBREOFFICE_7), Some("DiaCraft/0.3.1")] {
        let (doc, _) = diacraft_letters(generator, "", r#"fo:font-weight="bold""#).read();
        assert!(root_colour(&doc).is_automatic_colour(), "{generator:?}");
        assert!(second_colour(&doc).is_automatic_colour(), "{generator:?}");
    }
}
