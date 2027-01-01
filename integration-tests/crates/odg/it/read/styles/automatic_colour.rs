//! `style:use-window-font-color`: each level that says the colour is automatic gives a `Color` of 0 with a mark, the nearest level that says something decides, and the
//! letters of a file in which no level says anything are automatic by the root style.

use diacraft_doc::{Cell, CellAddr, Document, Lookup, RowKey, Value};

use crate::support::drawing::{Drawing, only, row_cell};
use crate::write::text::write_runs::shape;

const AUTOMATIC: &str = r#"style:use-window-font-color="true""#;

/// What a `Color` cell says: the colour, or `automatic` for the black that has the mark.
fn said(cell: Option<&Cell>) -> Option<&str> {
    let cell = cell?;
    if cell.is_automatic_colour() { Some("automatic") } else { cell.value.as_ref().map(Value::text) }
}

/// The colour of the letters of the row `ix` of the shape: its own, else its style sheet's or the root's.
fn colour(doc: &Document, ix: u32) -> Option<String> {
    let own = said(row_cell(only(doc), "Character", None, ix, "Color")).map(str::to_owned);
    let row = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    let of = |style: u32| match doc.style(style)?.sheet.lookup(&row) {
        Lookup::Found(cell) => said(Some(cell)).map(str::to_owned),
        _ => None,
    };
    own.or_else(|| of(only(doc).sheet.links.text.unwrap_or(0))).or_else(|| of(0))
}

/// The style `name` of `family` with the text properties `attrs`, and its parent.
fn style(name: &str, family: &str, parent: &str, attrs: &str) -> String {
    let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
    format!(r#"<style:style style:name="{name}" style:family="{family}"{parent}><style:text-properties {attrs}/></style:style>"#)
}

/// A shape whose one word is a span of the style `T1` in a paragraph of the style `P1`.
fn nested(paragraph: &str, span: &str) -> Document {
    let auto = format!("{}{}", style("P1", "paragraph", "", paragraph), style("T1", "text", "", span));
    let words = r#"<text:p text:style-name="P1"><text:span text:style-name="T1">Alpha</text:span></text:p>"#;
    Drawing::a4().auto(&auto).page(&shape("x", "1cm", words)).read().0
}

fn root_colour(common: &str) -> Option<String> {
    let doc = Drawing::a4().common(common).page(&shape("x", "1cm", "<text:p>Alpha</text:p>")).read().0;
    colour(&doc, 0)
}

#[test]
fn a_span_of_the_automatic_colour_has_black_with_the_mark() {
    let doc = nested(r#"fo:font-size="12pt""#, AUTOMATIC);
    let cell = row_cell(only(&doc), "Character", None, 0, "Color");
    // The root's is automatic too, so the row need not say it.
    assert_eq!(colour(&doc, 0).as_deref(), Some("automatic"));
    assert!(cell.is_none_or(Cell::is_automatic_colour), "{cell:?}");
}

#[test]
fn the_nearest_level_that_says_something_decides() {
    let red = r##"fo:color="#ff0000""##;
    let both = format!("{red} {AUTOMATIC}");
    let nothing = r#"style:use-window-font-color="false""#;
    assert_eq!(colour(&nested(red, AUTOMATIC), 0).as_deref(), Some("automatic"));
    assert_eq!(colour(&nested(AUTOMATIC, red), 0).as_deref(), Some("#FF0000"));
    assert_eq!(colour(&nested(r#"fo:font-size="12pt""#, &both), 0).as_deref(), Some("automatic"));
    assert_eq!(colour(&nested(red, nothing), 0).as_deref(), Some("#FF0000"), "false says nothing");
    assert_eq!(colour(&nested(red, r#"style:use-window-font-color="yes""#), 0).as_deref(), Some("#FF0000"), "nor does a word that is no boolean");
}

#[test]
fn an_automatic_level_is_automatic_for_the_styles_under_it() {
    let common = style("Plain", "paragraph", "", AUTOMATIC);
    let auto = style("P1", "paragraph", "Plain", r#"fo:font-weight="bold""#);
    let d = Drawing::a4().common(&common).auto(&auto).page(&shape("x", "1cm", r#"<text:p text:style-name="P1">Alpha</text:p>"#));
    let coloured = style("Plain", "paragraph", "", r##"fo:color="#00ff00""##);
    let under = Drawing::a4().common(&coloured).auto(&auto).page(&shape("x", "1cm", r#"<text:p text:style-name="P1">Alpha</text:p>"#));
    assert_eq!(colour(&d.read().0, 0).as_deref(), Some("automatic"));
    assert_eq!(colour(&under.read().0, 0).as_deref(), Some("#00FF00"));
}

#[test]
fn the_root_is_automatic_when_the_default_styles_say_so_or_say_nothing() {
    let default = |attrs: &str| format!(r#"<style:default-style style:family="graphic"><style:text-properties {attrs}/></style:default-style>"#);
    assert_eq!(root_colour("").as_deref(), Some("automatic"));
    assert_eq!(root_colour(&default(r#"fo:font-size="18pt""#)).as_deref(), Some("automatic"));
    assert_eq!(root_colour(&default(AUTOMATIC)).as_deref(), Some("automatic"));
    assert_eq!(root_colour(&default(r##"fo:color="#ff0000""##)).as_deref(), Some("#FF0000"));
    assert_eq!(root_colour(&default(r##"fo:color="#000000""##)).as_deref(), Some("0"), "the black of the root itself");
}

#[test]
fn a_second_run_of_a_file_that_gives_no_colour_is_automatic_too() {
    let words = r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#;
    let doc = Drawing::a4().auto(&style("T1", "text", "", r#"fo:font-weight="bold""#)).page(&shape("x", "1cm", words)).read().0;
    assert_eq!(said(row_cell(only(&doc), "Character", None, 1, "Color")), Some("automatic"));
}

#[test]
fn a_run_that_goes_back_to_the_automatic_colour_has_a_row_of_its_own() {
    let auto = format!("{}{}", style("P1", "paragraph", "", r##"fo:color="#000000""##), style("T1", "text", "", AUTOMATIC));
    let words = r#"<text:p text:style-name="P1">ab<text:span text:style-name="T1">cd</text:span></text:p>"#;
    let doc = Drawing::a4().auto(&auto).page(&shape("x", "1cm", words)).read().0;
    assert_eq!((colour(&doc, 0).as_deref(), colour(&doc, 1).as_deref()), (Some("#000000"), Some("automatic")));
}
