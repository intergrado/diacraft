//! Words of a shape whose file names no place for them along the height: they stand at the top, by a cell of the shape's own.

use diacraft_doc::{Document, Shape, Style};

use crate::support::drawing::{Drawing, cell, close, num, only, shape};

/// The graphic properties of the `B`, which say no place.
const B: &str = r#"draw:stroke="none" draw:fill="none" fo:wrap-option="wrap" fo:padding-top="0.5cm" fo:padding-bottom="0.2cm" fo:padding-left="0.3cm" fo:padding-right="0.4cm" draw:auto-grow-height="false" draw:auto-grow-width="false""#;

/// A default graphic style that says nothing.
const SILENT: &str = r#"<style:default-style style:family="graphic"><style:graphic-properties/></style:default-style>"#;

const AT: &str = r#"draw:style-name="B" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="6cm""#;
const BOX: &str = r#"svg:viewBox="0 0 4000 6000""#;

const WORDS: &str = "<text:p>Alpha beta</text:p>";

/// The automatic graphic style `B` with `parent` (an attribute or nothing), its graphic properties and its paragraph properties.
fn style(parent: &str, graphic: &str, paragraph: &str) -> String {
    format!(
        r#"<style:style style:name="B" style:family="graphic"{parent}><style:graphic-properties {graphic}/><style:paragraph-properties {paragraph}/></style:style>"#
    )
}

/// The six kinds of shape that have words and a place for them, each holding `body`.
fn every_kind(body: &str) -> [String; 6] {
    [
        format!(r#"<draw:frame {AT}><draw:text-box>{body}</draw:text-box></draw:frame>"#),
        format!(
            r#"<draw:custom-shape {AT}>{body}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
        ),
        format!(r#"<draw:rect {AT}>{body}</draw:rect>"#),
        format!(r#"<draw:ellipse {AT}>{body}</draw:ellipse>"#),
        format!(r#"<draw:path {AT} {BOX} svg:d="M0 0L4000 0 4000 6000Z">{body}</draw:path>"#),
        format!(r#"<draw:polygon {AT} {BOX} draw:points="0,0 4000,0 4000,6000">{body}</draw:polygon>"#),
    ]
}

fn read(common: &str, s: &str, shapes: &str) -> Document {
    Drawing::a4().common(common).auto(s).page(shapes).read().0
}

/// The shape's own `VerticalAlign`, -1 for no cell.
fn own(shape: &Shape) -> f64 {
    cell(shape, "VerticalAlign").map_or(-1.0, |c| num(Some(c)))
}

fn root(doc: &Document) -> &Style {
    doc.styles.iter().map(|s| s.as_ref()).find(|s| s.id == 0).expect("no root")
}

#[test]
fn odg_unplaced_words_stand_at_the_top_by_a_cell_of_the_shapes_own() {
    for common in [SILENT, ""] {
        for shape_xml in every_kind(WORDS) {
            let doc = read(common, &style("", B, ""), &shape_xml);
            assert_eq!(own(only(&doc)), 0.0, "{common} {shape_xml}");
            // The root keeps the middle, which a shape that a person draws afterwards shows.
            close(num(root(&doc).sheet.cell("VerticalAlign")), 1.0);
        }
    }
}

#[test]
fn odg_unplaced_words_of_many_paragraphs_stand_at_the_top_too() {
    let body = "<text:p>Alpha</text:p>".repeat(16);
    let doc = read(SILENT, &style("", B, ""), &every_kind(&body)[0]);
    assert_eq!(own(only(&doc)), 0.0);
}

#[test]
fn odg_unplaced_words_take_a_place_that_any_style_of_the_chain_says() {
    let middle =
        r#"<style:default-style style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="middle"/></style:default-style>"#;
    let rect = |s: &str, common: &str| read(common, s, &every_kind(WORDS)[2]);
    let doc = rect(&style("", B, ""), middle);
    assert_eq!(own(only(&doc)), -1.0, "the default style says it");
    close(num(root(&doc).sheet.cell("VerticalAlign")), 1.0);
    let base = format!(
        r#"{SILENT}<style:style style:name="Base" style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="bottom"/></style:style>"#
    );
    let doc = rect(&style(r#" style:parent-style-name="Base""#, B, ""), &base);
    assert_eq!(own(only(&doc)), -1.0, "the parent says it");
    let sheet = doc.styles.iter().find(|s| s.ext.get().and_then(|d| d.odf.name.as_deref()) == Some("Base")).expect("the style sheet");
    close(num(sheet.sheet.cell("VerticalAlign")), 2.0);
    let doc = rect(&style("", &format!(r#"{B} draw:textarea-vertical-align="justify""#), ""), SILENT);
    assert_eq!(own(only(&doc)), 0.0, "LibreOffice draws justify at the top");
    let doc = rect(&style("", B, r#"style:writing-mode="tb-rl""#), SILENT);
    assert_eq!(own(only(&doc)), 0.0, "words that run down start at the right");
}

#[test]
fn odg_unplaced_words_leave_alone_what_has_no_words_to_place() {
    let line = r#"<draw:line draw:style-name="B" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"><text:p>Alpha</text:p></draw:line>"#;
    let connector = r#"<draw:connector draw:style-name="B" draw:type="line" svg:x1="1cm" svg:y1="3cm" svg:x2="5cm" svg:y2="3cm"><text:p>Alpha</text:p></draw:connector>"#;
    let empty = format!(r#"<draw:rect {AT}><text:p/></draw:rect>"#);
    let silent = format!(r#"<draw:rect {AT}/>"#);
    let doc = read(SILENT, &style("", B, ""), &format!("{line}{connector}{empty}{silent}"));
    for at in 0..4 {
        assert_eq!(own(shape(&doc, 0, at)), -1.0, "shape {at}");
    }
    let fitted = style("", &format!(r#"{B} draw:fit-to-size="true""#), "");
    let doc = read(SILENT, &fitted, &every_kind(WORDS)[2]);
    assert_eq!(own(only(&doc)), -1.0, "words that fill the area");
}

/// **A style that holds the data of a shape that DiaCraft drew and names no place is of a build that showed such words in the middle**: they stay there. Any
/// other data, a unit or a cell, is no sign of it, and such words stand at the top.
#[test]
fn odg_unplaced_words_of_a_shape_that_we_drew_stay_in_the_middle() {
    let data = |more: &str| format!(r#"{B} diacraft:version="1" diacraft:id="1" {more}"#);
    let path = &every_kind(WORDS)[4];
    for drawn in [r#"diacraft:master="Rectangle""#, r#"diacraft:s-Geometry-0="&lt;Section N=&quot;Geometry&quot; IX=&quot;0&quot;/&gt;""#] {
        let doc = read(SILENT, &style("", &data(drawn), ""), path);
        assert_eq!(own(only(&doc)), -1.0, "{drawn}");
    }
    for other in [r#"diacraft:units="CM""#, r#"diacraft:cells="&lt;Sheet/&gt;""#] {
        let doc = read(SILENT, &style("", &data(other), ""), path);
        assert_eq!(own(only(&doc)), 0.0, "{other}");
    }
}

/// The common style `standard`, saying the place `place`.
fn standard(place: &str) -> String {
    format!(
        r#"<style:style style:name="standard" style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="{place}"/></style:style>"#
    )
}

/// A default graphic style that says the place `place`.
fn default_place(place: &str) -> String {
    format!(r#"<style:default-style style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="{place}"/></style:default-style>"#)
}

/// The three ways a shape comes to `standard` with no style that names it: each kind with no style at all, with a style with no parent, and with one whose parent is not in the file.
fn by_the_chain_alone() -> [(String, String); 3] {
    let every = every_kind(WORDS).join("");
    [
        (String::new(), every.replace(r#"draw:style-name="B" "#, "")),
        (style("", B, ""), every.clone()),
        (style(r#" style:parent-style-name="Lost""#, B, ""), every),
    ]
}

#[test]
fn odg_unplaced_words_take_the_place_that_standard_says_where_the_chain_alone_comes_to_it() {
    for (place, wanted) in [("top", 0.0), ("bottom", 2.0), ("justify", 0.0), ("middle", -1.0)] {
        for (auto, shapes) in by_the_chain_alone() {
            let doc = read(&format!("{SILENT}{}", standard(place)), &auto, &shapes);
            for at in 0..6 {
                assert_eq!(own(shape(&doc, 0, at)), wanted, "{place} {auto} shape {at}");
            }
        }
    }
}

/// **`standard` is nearer than the default graphic style**, so the shape stands as `standard` says, by a cell of its own where the root shows another place.
#[test]
fn odg_unplaced_words_follow_standard_past_the_default_style() {
    for (default, place, wanted) in [("top", "bottom", 2.0), ("bottom", "middle", 1.0), ("bottom", "top", 0.0), ("top", "top", -1.0)] {
        let common = format!("{}{}", default_place(default), standard(place));
        let (auto, shapes) = &by_the_chain_alone()[1];
        let doc = read(&common, auto, shapes);
        assert_eq!(own(shape(&doc, 0, 0)), wanted, "the default says {default}, standard says {place}");
    }
}

#[test]
fn odg_unplaced_words_are_as_before_where_standard_says_nothing_or_is_not_reached() {
    let silent_standard = r#"<style:style style:name="standard" style:family="graphic"><style:graphic-properties/></style:style>"#;
    let doc = read(&format!("{SILENT}{silent_standard}"), &style("", B, ""), &every_kind(WORDS)[2]);
    assert_eq!(own(only(&doc)), 0.0, "standard says no place");
    let base = r#"<style:style style:name="Base" style:family="graphic"><style:graphic-properties/></style:style>"#;
    let doc = read(&format!("{SILENT}{base}{}", standard("bottom")), &style(r#" style:parent-style-name="Base""#, B, ""), &every_kind(WORDS)[2]);
    assert_eq!(own(only(&doc)), 0.0, "a chain that ends in a common style of another name does not pass standard");
    let named = every_kind(WORDS)[2].replace(r#"draw:style-name="B""#, r#"draw:style-name="standard""#);
    let doc = read(&format!("{SILENT}{}", standard("bottom")), "", &named);
    assert_eq!(own(only(&doc)), -1.0, "the style sheet of standard says it");
    let own_middle = style("", &format!(r#"{B} draw:textarea-vertical-align="middle""#), "");
    let doc = read(&format!("{SILENT}{}", standard("bottom")), &own_middle, &every_kind(WORDS)[2]);
    assert_eq!(own(only(&doc)), 1.0, "the shape's own style says its place");
}
