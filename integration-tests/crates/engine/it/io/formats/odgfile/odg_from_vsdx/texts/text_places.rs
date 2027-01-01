//! **Where a text stands and how large it is, as other programs show it**: the outline says the block a text has of its own, and the words of a group say the size
//! they have when they state none, as a shape's do.

use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use diacraft_testkit::theme::ThemeXml;
use serde_json::json;

use super::super::{Trip, cells, drawing, lines, page, rect, root_style, shape, text, value};
use crate::support::odg_build::{content_of, part_of};

/// The block of a name below its box of 2 by 1 inches: 3 inches wide, half an inch high, its upper edge on the lower edge of the box.
const BELOW: [(&str, f64, &str); 6] = [
    ("TxtPinX", 1.0, "Width*0.5"),
    ("TxtPinY", -0.25, "TxtHeight*-0.5"),
    ("TxtWidth", 3.0, "Width*1.5"),
    ("TxtHeight", 0.5, ""),
    ("TxtLocPinX", 1.5, "TxtWidth*0.5"),
    ("TxtLocPinY", 0.25, "TxtHeight*0.5"),
];

/// Twelve points for the words of every script.
const TWELVE: &str = r#"fo:font-size="12pt" style:font-size-asian="12pt" style:font-size-complex="12pt""#;

/// The `draw:text-areas` of the outlines in the pages of `content`, in the order of the file.
fn areas(content: &str) -> Vec<Option<String>> {
    let pages = &content[content.find("<draw:page").expect("the file has a page")..];
    let attribute = |tag: &str| Some(tag.split_once("draw:text-areas=\"")?.1.split_once('"')?.0.to_owned());
    pages.split("<draw:enhanced-geometry").skip(1).map(|rest| attribute(rest.split_once('>').expect("a tag is closed").0)).collect()
}

/// The box with `more` before its geometry.
fn boxed(id: u32, x: f64, more: &str) -> String {
    rect(id, x, 5.0).replacen("<Section", &format!("{more}<Section"), 1)
}

/// A group of 3 by 1 inches with the content `own` beside its frame, and one small member with no text.
fn group(own: &str) -> String {
    let frame = |x: f64, y: f64, w: f64, h: f64| {
        cells(&[
            ("PinX", x, ""),
            ("PinY", y, ""),
            ("Width", w, ""),
            ("Height", h, ""),
            ("LocPinX", w / 2.0, "Width*0.5"),
            ("LocPinY", h / 2.0, "Height*0.5"),
        ])
    };
    let outline = lines(&[(0.0, 0.0), (0.2, 0.0), (0.2, 0.2), (0.0, 0.0)]);
    let member = shape(2, r#"Type="Shape""#, &format!("{}{outline}", frame(0.2, 0.2, 0.2, 0.2)));
    shape(1, r#"Type="Group""#, &format!("{}{own}<Shapes>{member}</Shapes>", frame(3.0, 5.0, 3.0, 1.0)))
}

/// The drawing of `shapes` on a root of 12 points.
fn sized(shapes: &str) -> Vec<u8> {
    let root = root_style(r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1666666666666667"/></Row></Section>"#);
    VsdxBuilder::new().styles(&root).page(page("", shapes)).build()
}

/// The paragraph with the words `words` in `content`, with the attributes of the style its outermost span names.
fn paragraph(content: &str, words: &str) -> (String, String) {
    let pages = content.find("<draw:page").expect("the file has a page");
    let at = pages + content[pages..].find(words).unwrap_or_else(|| panic!("{words} in {content}"));
    let from = content[..at].rfind("<text:p").expect("a paragraph");
    let to = at + content[at..].find("</text:p>").expect("its end");
    let paragraph = &content[from..to];
    let name = paragraph.split_once("<text:span text:style-name=\"").and_then(|(_, rest)| rest.split_once('"')).map_or("", |(name, _)| name);
    let style = content
        .split_once(&format!("<style:style style:name=\"{name}\""))
        .map_or("", |(_, rest)| rest.split_once("</style:style>").map_or("", |(style, _)| style));
    (paragraph.to_owned(), style.to_owned())
}

/// The block of a shape's text is said in its outline, with a turn or without, and wherever its local pin is; one that is the shape's frame needs no word.
#[test]
fn a_text_with_a_block_of_its_own_says_it_in_the_outline() {
    let below_by_its_upper_edge = [("TxtPinY", 0.0, ""), ("TxtHeight", 0.5, ""), ("TxtLocPinY", 0.5, "TxtHeight*1")];
    let frame = [("TxtPinX", 1.0, "Width*0.5"), ("TxtPinY", 0.5, "Height*0.5"), ("TxtWidth", 2.0, "Width*1"), ("TxtHeight", 1.0, "Height*1")];
    let turned = [&BELOW[..], &[("TxtAngle", 0.5, "")]].concat();
    for (what, block, wanted) in [
        ("below the box", &BELOW[..], Some("-5400 21600 27000 32400")),
        ("below the box and turned", &turned[..], Some("-5400 21600 27000 32400")),
        ("hung by its upper edge", &below_by_its_upper_edge[..], Some("0 21600 21600 32400")),
        ("the frame, said", &frame[..], None),
        ("the frame, unsaid", &[][..], None),
    ] {
        let trip = Trip::of(&drawing(&boxed(1, 3.0, &cells(block))));
        assert_eq!(areas(&content_of(&trip.bytes())), [wanted.map(str::to_owned)], "{what}");
        trip.same();
        let after = trip.after();
        for (name, at, _) in block {
            assert!((value(&after, 1, name) - at).abs() < 1e-9, "{what}: {name}");
        }
    }
}

/// A shape whose block is its master's says it too.
#[test]
fn a_text_whose_block_is_its_masters_says_it_in_the_outline() {
    let master = boxed(5, 1.0, &cells(&BELOW)).replace("<Text>hello</Text>", "");
    let own = shape(1, r#"Type="Shape" Master="1""#, &format!("{}<Text>made words</Text>", cells(&[("PinX", 3.0, ""), ("PinY", 5.0, "")])));
    let bytes = VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "Made").shapes(&master)).page(page("", &own)).build();
    let trip = Trip::of(&bytes);
    assert_eq!(areas(&content_of(&trip.bytes())), [Some("-5400 21600 27000 32400".to_owned())]);
    trip.same();
}

/// The words of a group that state no size say the one they have, marked as no row's, as a shape's words do; a size of their own is said as it is.
#[test]
fn the_words_of_a_group_say_the_size_that_they_have() {
    let trip = Trip::of(&sized(&(group("<Text>made words</Text>") + &boxed(3, 6.5, "").replace("hello", "other words"))));
    let content = content_of(&trip.bytes());
    for words in ["made words", "other words"] {
        let (paragraph, style) = paragraph(&content, words);
        assert!(style.contains(TWELVE) && style.contains(r#"diacraft:default-size="true""#), "{words}: {paragraph} on {style}");
    }
    trip.same();
    let rows =
        |doc: &diacraft_doc::Document| doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.sections.iter().any(|s| s.name.as_str() == "Character");
    assert!(!rows(&trip.after()), "the size is not the group's own");
    // Words typed in the file, and words with a size of their own.
    let typed = trip.holds_after("shape.set_text", json!({ "id": 1, "text": "typed words" }));
    assert_eq!(text(&typed, 1), "typed words");
    let own = r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.125"/></Row></Section><Text>made words</Text>"#;
    let trip = Trip::of(&sized(&group(own)));
    let content = content_of(&trip.bytes());
    let (paragraph, style) = paragraph(&content, "made words");
    assert!(style.contains(r#"fo:font-size="9pt""#) && !style.contains("default-size"), "{paragraph} on {style}");
    trip.same();
}

/// Asian and right-to-left words have the size of the others, where their row states one and where nothing does: a program that finds none for a script draws its words at a size of its own.
#[test]
fn words_of_every_script_say_their_size() {
    let own = r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.5"/><Cell N="Style" V="1"/></Row></Section>"#;
    let words = "Test \u{8A66}\u{9A13} \u{5E9}\u{5DC}\u{5D5}\u{5DD}";
    let trip = Trip::of(&sized(&(boxed(1, 3.0, own) + &boxed(3, 6.5, "")).replace("hello", words)));
    let content = content_of(&trip.bytes());
    let large = r#"fo:font-size="36pt" style:font-size-asian="36pt" style:font-size-complex="36pt""#;
    assert!(content.contains(large) && content.contains(TWELVE), "{content}");
    assert!(content.contains(r#"style:font-weight-asian="bold""#), "{content}");
    trip.same();
    let typed = trip.holds_after("shape.set_text", json!({ "id": 3, "text": "typed \u{8A66}" }));
    assert_eq!(text(&typed, 3), "typed \u{8A66}");
}

/// Words that neither their shape nor a style aligns are drawn in the middle: the default graphic style says so, which other programs draw them by. What the root states is said as it is, and a root
/// that states nothing reads back as one that states nothing.
#[test]
fn words_that_nothing_aligns_are_said_to_stand_in_the_middle() {
    let spaced = r#"<Section N="Paragraph"><Row IX="0"><Cell N="SpLine" V="-1.5"/></Row></Section>"#;
    let right = r#"<Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="2"/></Row></Section>"#;
    let (low, middle) = (r#"<Cell N="VerticalAlign" V="2"/>"#, r#"<style:graphic-properties draw:textarea-vertical-align="middle"/>"#);
    for (what, root, own, graphic, align) in [
        ("nothing", String::new(), "", Some(middle), "center"),
        ("a line spacing", spaced.to_owned(), "", Some(middle), "center"),
        ("a line spacing of the shape", String::new(), spaced, Some(middle), "center"),
        ("an alignment of the shape", String::new(), right, Some(middle), "center"),
        ("a height", low.to_owned(), "", None, "center"),
        ("both", format!("{low}{right}"), "", None, "right"),
    ] {
        let trip = Trip::of(&VsdxBuilder::new().styles(&root_style(&root)).page(page("", &boxed(1, 3.0, own))).build());
        let styles = part_of(&trip.bytes(), "styles.xml");
        let said = styles.split_once(r#"<style:default-style style:family="graphic">"#).expect("the file has a default style").1;
        let said = said.split_once("</style:default-style>").expect("its end").0;
        assert_eq!(said.split_once("<style:paragraph-properties").expect("its words").0, graphic.unwrap_or_default(), "{what}");
        assert!(said.contains(&format!(r#"fo:text-align="{align}""#)), "{what}: {said}");
        trip.same();
        let typed = trip.holds_after("shape.set_text", json!({ "id": 1, "text": "typed words" }));
        assert_eq!(text(&typed, 1), "typed words", "{what}");
    }
}

/// Words whose face is that of the root style, of a theme or of a master are written in it, marked as no row's: other programs draw them in a face of their own otherwise, and break the lines at
/// other words. A face of the shape's own is said as it is. The word that stands for the theme's is no name of a face: in a row of the shape's own it is written as the face it stands for, with no mark, and DiaCraft's
/// data has the word, which comes back.
#[test]
fn words_name_the_face_that_a_style_or_a_theme_gives_them() {
    let row = |font: &str| format!(r#"<Section N="Character"><Row IX="0">{font}</Row></Section>"#);
    let plain = row(r#"<Cell N="Font" V="Made Face"/>"#);
    let themed = row(r#"<Cell N="Font" V="Themed" F="THEMEVAL()"/>"#);
    let theme = ThemeXml { minor_font: "Made Face", ..ThemeXml::default() }.xml();
    let other = row(r#"<Cell N="Font" V="Other Face"/>"#);
    let colored = row(r##"<Cell N="Color" V="#ff0000"/>"##);
    let face = |name: &str| format!(r#"style:font-name="{name}""#);
    // The page has the theme of the part, and the shape the page's.
    let schemes = |of: &str| {
        let cell = |name: &str| format!(r#"<Cell N="{name}" V="{of}"/>"#);
        ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"].map(cell).concat()
    };
    for (what, root, own, made, marked) in [
        ("the root's", &plain, "", true, true),
        ("the root's, under a row that says a color", &plain, colored.as_str(), true, true),
        ("the theme's", &themed, "", true, true),
        ("the theme's, by the shape's own row", &plain, themed.as_str(), true, false),
        ("its own", &plain, other.as_str(), false, false),
    ] {
        let bytes = VsdxBuilder::new()
            .theme(theme.as_bytes())
            .styles(&root_style(root))
            .page(page(&schemes("40"), &boxed(1, 3.0, &(schemes("65534") + own))))
            .build();
        let trip = Trip::of(&bytes);
        let content = content_of(&trip.bytes());
        let (paragraph, style) = paragraph(&content, "hello");
        assert_eq!(style.contains(r#"diacraft:default-font="true""#), marked, "{what}: {paragraph} on {style}");
        assert_eq!(style.contains(&face("Made Face")), made, "{what}: {paragraph} on {style}");
        assert_eq!(content.contains(&face("Other Face")), !made, "{what}");
        assert!(!content.contains("Themed\""), "{what}: no face has the name of the marker");
        trip.same();
        let typed = trip.holds_after("shape.set_text", json!({ "id": 1, "text": "typed words" }));
        assert_eq!(text(&typed, 1), "typed words", "{what}");
    }
    // A master's words in the root's face, and a group's.
    let master = boxed(5, 1.0, "");
    let own = shape(1, r#"Type="Shape" Master="1""#, &cells(&[("PinX", 3.0, ""), ("PinY", 5.0, "")]));
    let of_master = VsdxBuilder::new().styles(&root_style(&plain)).master(MasterSpec::new(1, "Made").shapes(&master)).page(page("", &own)).build();
    let of_group = VsdxBuilder::new().styles(&root_style(&plain)).page(page("", &group("<Text>hello</Text>"))).build();
    for bytes in [of_master, of_group] {
        let trip = Trip::of(&bytes);
        let content = content_of(&trip.bytes());
        let (paragraph, style) = paragraph(&content, "hello");
        assert!(style.contains(&face("Made Face")) && style.contains("diacraft:default-font"), "{paragraph} on {style}");
        trip.same();
    }
}

/// A shape from a VSDX file whose three block cells are what a style says has its words beside it, and a new shape's style says nothing of it: its block is in `draw:text-areas`.
#[test]
fn words_beside_a_shape_from_a_vsdx_file_say_their_block_in_the_outline() {
    let left = [("TxtWidth", 0.406216667, "TEXTWIDTH(TheText)"), ("TxtPinX", 0.0, "Width*0"), ("TxtLocPinX", 0.0, "TxtWidth*0")];
    let right = [("TxtWidth", 0.406216667, "TEXTWIDTH(TheText)"), ("TxtPinX", 2.0, "Width*1"), ("TxtLocPinX", 0.406216667, "TxtWidth*1")];
    for (what, block, wanted) in [("left", &left[..], "0 0 4387.140004 21600"), ("right", &right[..], "17212.859996 0 21600 21600")] {
        let trip = Trip::of(&drawing(&boxed(1, 3.0, &cells(block))));
        assert_eq!(areas(&content_of(&trip.bytes())), [Some(wanted.to_owned())], "{what}");
        trip.same();
    }
}
