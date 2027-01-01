//! The letters of a style of an `.odg` come through a VSDX file: the common style is written with its size, its faces,
//! its weight and its slant whatever its colour, and a colour given by its number is written as the colour that the number names. A run takes these
//! from the style's attributes, and another program reads nothing else. Every input is built here.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_fonts::FontDb;
use diacraft_render::{Renderer, View};
use serde_json::{Value, json};

use crate::run;
use crate::support::odg_build::{Dir, Drawing, part_of, rect_on};

const FACE_DECLARATIONS: &str = concat!(
    r#"<style:font-face style:name="Liberation Sans" svg:font-family="'Liberation Sans'"/>"#,
    r#"<style:font-face style:name="Noto Sans CJK SC" svg:font-family="'Noto Sans CJK SC'"/>"#,
    r#"<style:font-face style:name="FreeSans" svg:font-family="'FreeSans'"/>"#
);

/// The default style, whose size is not the one of `standard`: a run that loses the style's size shows 24 points.
const DEFAULT: &str = concat!(
    r#"<style:default-style style:family="graphic"><style:text-properties fo:font-size="24pt" fo:language="fi" fo:country="FI" "#,
    r#"style:font-size-asian="24pt" style:language-asian="zh" style:country-asian="CN" style:font-size-complex="24pt" "#,
    r#"style:language-complex="hi" style:country-complex="IN"/></style:default-style>"#
);

/// The size and the three faces of `standard`.
const SIZE_AND_FACES: [&str; 6] = [
    r#"fo:font-size="18pt""#,
    r#"style:font-size-asian="18pt""#,
    r#"style:font-size-complex="18pt""#,
    r#"style:font-name="Liberation Sans""#,
    r#"style:font-name-asian="Noto Sans CJK SC""#,
    r#"style:font-name-complex="FreeSans""#,
];

const AUTOMATIC: &str = r#"style:use-window-font-color="true""#;

/// The four ways a style that LibreOffice wrote says nothing or everything of its letters (`none`, `win`, `opac`, `allno`), and one that is bold,
/// slanted and in capitals.
const VARIANTS: [(&str, &str); 5] = [
    ("none", ""),
    ("win", AUTOMATIC),
    (
        "opac",
        r#"style:use-window-font-color="true" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" loext:opacity="0%""#,
    ),
    (
        "allno",
        r#"style:use-window-font-color="true" fo:text-transform="none" style:text-line-through-style="none" style:text-underline-style="none" fo:font-style="normal" fo:font-weight="normal""#,
    ),
    ("heavy", r#"style:use-window-font-color="true" fo:font-weight="bold" fo:font-style="italic" fo:text-transform="uppercase""#),
];

/// The cells written into a style, and what the file then holds.
type Changed = (&'static [(&'static str, &'static str)], &'static [&'static str]);

/// The common style `standard`, its text properties holding the size, the faces and `more`.
fn standard(more: &str) -> String {
    format!(
        "<style:style style:name=\"standard\" style:family=\"graphic\"><style:graphic-properties draw:stroke=\"solid\" draw:fill=\"solid\" \
         fo:wrap-option=\"wrap\"/><style:text-properties {more} {}/></style:style>",
        SIZE_AND_FACES.join(" ")
    )
}

/// What the text properties of `standard` hold after a trip through a VSDX file, beside the size and the faces.
fn also_held(variant: &str) -> &'static [&'static str] {
    match variant {
        "none" => &[],
        "heavy" => &[r##"fo:color="#000000""##, r#"fo:font-weight="bold""#, r#"fo:font-style="italic""#, r#"fo:text-transform="uppercase""#],
        "allno" => &[r##"fo:color="#000000""##, r#"fo:font-weight="normal""#, r#"fo:font-style="normal""#, r#"fo:text-transform="none""#],
        _ => &[r##"fo:color="#000000""##],
    }
}

/// A drawing whose words take their look from `standard`: `Dock`, which has no size of its own, and `platforms`, a subscript.
fn drawing(style: &str) -> Drawing {
    let mut drawing = Drawing::new().faces(FACE_DECLARATIONS).common(DEFAULT).common(style);
    drawing.auto.push_str(concat!(
        r#"<style:style style:name="gr3" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:stroke="none" "#,
        r#"draw:fill="none" draw:auto-grow-height="true" draw:auto-grow-width="false" fo:min-height="1.5cm"/></style:style>"#,
        r#"<style:style style:name="T1" style:family="text"><style:text-properties style:text-position="sub 58%"/></style:style>"#
    ));
    drawing.page(concat!(
        r#"<draw:frame draw:style-name="gr3" draw:text-style-name="P1" draw:layer="layout" svg:width="4.5cm" svg:height="1.75cm" "#,
        r#"svg:x="4cm" svg:y="3.75cm"><draw:text-box><text:p>Dock<text:span text:style-name="T1">platforms</text:span></text:p></draw:text-box></draw:frame>"#
    ))
}

pub(in crate::io::formats::odgfile) fn opened(dir: &Dir, name: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

/// The pixels of the first page, drawn with the bundled faces.
pub(in crate::io::formats::odgfile) fn picture(s: &Session) -> Vec<u8> {
    let doc = s.document().expect("a drawing");
    let page = doc.pages.get(0).expect("a page").id;
    let view = View::fit_page(doc, page, 96.0).expect("a view");
    Renderer::with_shared_fonts(Arc::new(FontDb::bundled())).render(doc, page, &view).rgba_premul
}

/// What `shape.formatting` says of the letters `start..end` of the first shape, without its ID.
fn look(s: &mut Session, (start, end): (usize, usize)) -> Value {
    let id = s.document().expect("a drawing").pages.get(0).expect("a page").shapes.iter().next().expect("a shape").id;
    let mut said = run(s, "shape.formatting", json!({ "ids": [id], "start": start, "end": end }))["shapes"][0].take();
    said.as_object_mut().expect("an entry").remove("id");
    said
}

/// The two runs of the first shape of the drawing in `name`, and the picture of its page.
fn read_as(dir: &Dir, name: &str) -> ([Value; 2], Vec<u8>) {
    let mut s = opened(dir, name);
    ([look(&mut s, (0, 4)), look(&mut s, (4, 13))], picture(&s))
}

/// Writes `bytes` as the first file of `chain` and saves each file as the next.
pub(super) fn saved_along(dir: &Dir, bytes: &[u8], chain: &[&str]) {
    dir.write(chain[0], bytes);
    for pair in chain.windows(2) {
        let mut s = opened(dir, pair[0]);
        run(&mut s, "file.save_as", json!({ "path": dir.path(pair[1]) }));
    }
}

/// Every file of `chain` reads as the first does, run by run and pixel by pixel.
fn all_read_as_the_first(dir: &Dir, chain: &[&str], label: &str) {
    let first = read_as(dir, chain[0]);
    for name in &chain[1..] {
        let now = read_as(dir, name);
        assert_eq!(now.0, first.0, "{label}: the letters of {name}");
        assert!(now.1 == first.1, "{label}: the picture of {name}");
    }
}

/// The attributes of the text properties of `standard`, as written in `styles.xml` of the file `name`.
fn text_of_standard(dir: &Dir, name: &str) -> String {
    let styles = part_of(&dir.read(name), "styles.xml");
    let from = styles.find(r#"style:name="standard""#).unwrap_or_else(|| panic!("{name}: no style standard in {styles}"));
    let style = styles[from..].split("</style:style>").next().unwrap_or_default();
    style.split("<style:text-properties").nth(1).and_then(|rest| rest.split('>').next()).unwrap_or_default().to_owned()
}

fn holds(dir: &Dir, name: &str, expected: &[&str], label: &str) {
    let written = text_of_standard(dir, name);
    for attribute in expected {
        assert!(written.contains(attribute), "{label}: {name} lacks {attribute}: <style:text-properties{written}>");
    }
}

#[test]
fn a_style_keeps_its_size_and_its_faces_through_a_vsdx_file_and_back_again() {
    let chain = ["a.odg", "a.vsdx", "b.odg", "b.vsdx", "c.odg"];
    for (variant, more) in VARIANTS {
        let dir = Dir::new();
        saved_along(&dir, &drawing(&standard(more)).bytes(), &chain);
        let at_first = read_as(&dir, "a.odg").0;
        assert_eq!(at_first[0]["size"], json!(18.0), "{variant}");
        assert_eq!(at_first[0]["font"], json!("Liberation Sans"), "{variant}");
        holds(&dir, "b.odg", &SIZE_AND_FACES, variant);
        holds(&dir, "b.odg", also_held(variant), variant);
        let written = text_of_standard(&dir, "b.odg");
        assert!(!written.contains("loext:opacity"), "{variant}: {written}");
        if variant != "none" {
            assert!(!written.contains("use-window-font-color"), "{variant}: a colour by name ends the automatic one: {written}");
        }
        assert_eq!(text_of_standard(&dir, "c.odg"), written, "{variant}: the second trip changes nothing more");
        all_read_as_the_first(&dir, &chain, variant);
    }
}

#[test]
fn a_style_keeps_its_size_and_its_faces_through_a_template_and_a_stencil_file() {
    let chains: [&[&str]; 2] = [&["a.odg", "a.vstx", "b.odg"], &["a.odg", "a.vssx", "b.vsdx", "b.odg"]];
    for chain in chains {
        let dir = Dir::new();
        saved_along(&dir, &drawing(&standard(AUTOMATIC)).bytes(), chain);
        holds(&dir, "b.odg", &SIZE_AND_FACES, chain[1]);
        holds(&dir, "b.odg", also_held("win"), chain[1]);
        all_read_as_the_first(&dir, chain, chain[1]);
    }
}

/// The ID of the style sheet `standard` of the drawing of `s`.
fn standard_id(s: &Session) -> u32 {
    s.document().expect("a drawing").styles.iter().find(|style| style.name.as_deref() == Some("standard")).expect("standard").id
}

/// The drawing of `a.vsdx` of `dir` with the cells `cells` of `standard` written by `sheet.set_cell`, saved as `b.odg`.
fn changed_then_saved(dir: &Dir, cells: &[(&str, &str)]) {
    let mut s = opened(dir, "a.vsdx");
    let id = standard_id(&s);
    for (cell, formula) in cells {
        run(&mut s, "sheet.set_cell", json!({ "style": id, "cell": cell, "formula": formula }));
    }
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
}

#[test]
fn a_style_that_a_person_changed_is_written_with_what_was_written_into_it() {
    let cases: [Changed; 3] = [
        (&[("Char.Size", "24 pt"), ("Char.Color", "2")], &[r#"fo:font-size="24pt""#, r##"fo:color="#ff0000""##]),
        (&[("Char.Size", "=12 pt+8 pt")], &[r#"fo:font-size="20pt""#, r##"fo:color="#000000""##]),
        // A number that the palette does not hold: the colour is left out, and the rest is written.
        (&[("Char.Color", "999")], &[r#"fo:font-size="18pt""#]),
    ];
    for (cells, expected) in cases {
        let dir = Dir::new();
        saved_along(&dir, &drawing(&standard(AUTOMATIC)).bytes(), &["a.odg", "a.vsdx"]);
        changed_then_saved(&dir, cells);
        holds(&dir, "b.odg", expected, &format!("{cells:?}"));
        holds(&dir, "b.odg", &SIZE_AND_FACES[3..], &format!("{cells:?}"));
    }
}

#[test]
fn a_style_whose_colour_is_a_formula_is_written_with_its_size_and_its_faces() {
    for (formula, colour) in [("THEMEVAL(\"TextColor\")", None), ("RGB(38,38,38)", Some(r##"fo:color="#262626""##))] {
        let dir = Dir::new();
        saved_along(&dir, &drawing(&standard(AUTOMATIC)).bytes(), &["a.odg", "a.vsdx"]);
        changed_then_saved(&dir, &[("Char.Color", formula)]);
        holds(&dir, "b.odg", &SIZE_AND_FACES, formula);
        if let Some(colour) = colour {
            holds(&dir, "b.odg", &[colour], formula);
        }
    }
}

/// A white word on a dark shape and a black word on a light one, both of the automatic colour: each is drawn as it was at every stage.
#[test]
fn a_white_word_on_a_dark_shape_and_a_black_word_on_a_light_one_keep_their_colour() {
    let filled = |name: &str, colour: &str| {
        format!(
            "<style:style style:name=\"{name}\" style:family=\"graphic\" style:parent-style-name=\"standard\"><style:graphic-properties \
             draw:fill=\"solid\" draw:fill-color=\"{colour}\" draw:stroke=\"none\"/></style:style>"
        )
    };
    let mut two = Drawing::new().faces(FACE_DECLARATIONS).common(DEFAULT).common(&standard(AUTOMATIC));
    two.auto.push_str(&filled("navy", "#000080"));
    two.auto.push_str(&filled("cream", "#ffffcc"));
    let shapes = format!("{}{}", rect_on("navy", "Navy", (2.0, 2.0, 6.0, 3.0), "Alpha"), rect_on("cream", "Cream", (2.0, 8.0, 6.0, 3.0), "Alpha"));
    let two = two.page(&shapes);
    let chain = ["a.odg", "a.vsdx", "b.odg", "b.vsdx", "c.odg"];
    let dir = Dir::new();
    saved_along(&dir, &two.bytes(), &chain);
    let colours = |name: &str| {
        let mut s = opened(&dir, name);
        let ids: Vec<u32> = s.document().expect("a drawing").pages.get(0).expect("a page").shapes.iter().map(|shape| shape.id).collect();
        let said = run(&mut s, "shape.formatting", json!({ "ids": ids }));
        (said["shapes"].as_array().expect("shapes").iter().map(|shape| shape["color"].clone()).collect::<Vec<_>>(), picture(&s))
    };
    let first = colours("a.odg");
    assert_eq!(first.0, [json!("#ffffff"), json!("#000000")], "white on the dark one, black on the light one");
    for name in &chain[1..] {
        let now = colours(name);
        assert_eq!(now.0, first.0, "{name}");
        assert!(now.1 == first.1, "{name}: the picture");
    }
}

/// A drawing that never left the `.odg` keeps its style as the file had it, after a save without an edit and after one with an edit of a shape.
#[test]
fn a_style_of_a_drawing_that_never_left_the_odg_keeps_its_element() {
    let dir = Dir::new();
    let mut s = {
        dir.write("a.odg", &drawing(&standard(AUTOMATIC)).bytes());
        opened(&dir, "a.odg")
    };
    let before = text_of_standard(&dir, "a.odg");
    let bytes = dir.read("a.odg");
    run(&mut s, "file.save", json!({}));
    assert!(dir.read("a.odg") == bytes, "a save with no edit keeps the bytes");
    let id = s.document().expect("a drawing").pages.get(0).expect("a page").shapes.iter().next().expect("a shape").id;
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 0.5, "dy": 0.0 }));
    run(&mut s, "file.save", json!({}));
    assert_eq!(text_of_standard(&dir, "a.odg"), before);
}

/// One percent style under paragraphs of 24 and of 12 points: each word has its own share, a save that edits another shape leaves the percentage in the style,
/// and the words read the same after a VSDX file and back.
#[test]
fn a_percent_style_under_two_sizes_keeps_its_percentage_and_its_sizes_through_vsdx() {
    let paragraph = |name: &str, size: &str| {
        format!("<style:style style:name=\"{name}\" style:family=\"paragraph\"><style:text-properties fo:font-size=\"{size}\"/></style:style>")
    };
    let mut two = Drawing::new().common(&format!("{}{}", paragraph("Big", "24pt"), paragraph("Small", "12pt")));
    two.auto.push_str(r#"<style:style style:name="T75" style:family="text"><style:text-properties fo:font-size="75%"/></style:style>"#);
    let word = |name: &str, paragraph: &str, top: f64| {
        format!(
            "<draw:frame draw:name=\"{name}\" svg:width=\"6cm\" svg:height=\"2cm\" svg:x=\"2cm\" svg:y=\"{top}cm\"><draw:text-box>\
             <text:p text:style-name=\"{paragraph}\"><text:span text:style-name=\"T75\">word</text:span></text:p></draw:text-box></draw:frame>"
        )
    };
    let other = rect_on("gr1", "Other", (10.0, 10.0, 3.0, 2.0), "");
    let two = two.page(&format!("{}{}{other}", word("First", "Big", 2.0), word("Second", "Small", 6.0)));
    let dir = Dir::new();
    dir.write("a.odg", &two.bytes());
    let sizes = |name: &str| {
        let mut s = opened(&dir, name);
        let ids: Vec<u32> = s.document().expect("a drawing").pages.get(0).expect("a page").shapes.iter().take(2).map(|shape| shape.id).collect();
        let said = run(&mut s, "shape.formatting", json!({ "ids": ids }));
        (said["shapes"].as_array().expect("shapes").iter().map(|shape| shape["size"].clone()).collect::<Vec<_>>(), picture(&s))
    };
    assert_eq!(sizes("a.odg").0, [json!(18.0), json!(9.0)], "three quarters of 24 and of 12 points");
    let mut s = opened(&dir, "a.odg");
    let id = s.document().expect("a drawing").pages.get(0).expect("a page").shapes.iter().nth(2).expect("the other shape").id;
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 0.5, "dy": 0.0 }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    let content = part_of(&dir.read("b.odg"), "content.xml");
    let style = content.split(r#"style:name="T75""#).nth(1).and_then(|rest| rest.split("</style:style>").next());
    assert!(style.is_some_and(|style| style.contains(r#"fo:font-size="75%""#)), "{content}");
    let first = sizes("b.odg");
    assert_eq!(first.0, [json!(18.0), json!(9.0)]);
    for (from, to) in [("b.odg", "c.vsdx"), ("c.vsdx", "d.odg")] {
        let mut s = opened(&dir, from);
        run(&mut s, "file.save_as", json!({ "path": dir.path(to) }));
        let now = sizes(to);
        assert_eq!(now.0, first.0, "{to}");
        assert!(now.1 == first.1, "{to}: the picture");
    }
}
