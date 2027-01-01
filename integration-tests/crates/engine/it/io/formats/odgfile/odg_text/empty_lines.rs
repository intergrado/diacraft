//! An empty line of an `.odg` keeps its size through a VSDX file and back: the `.odg` gives the line's end the look of the span the empty paragraph
//! holds, and the save writes such a span again. Every input is built here.

use diacraft_engine::Session;
use serde_json::json;

use super::style_letters::{opened, picture, saved_along};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, part_of};

const CHAIN: [&str; 5] = ["a.odg", "a.vsdx", "b.odg", "b.vsdx", "c.odg"];

const STYLES: &str = concat!(
    r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:stroke="solid" draw:fill="none"/></style:style>"#,
    r#"<style:style style:name="T32" style:family="text"><style:text-properties fo:font-size="32pt"/></style:style>"#
);

const EMPTY: &str = r#"<text:p><text:span text:style-name="T32"/></text:p>"#;
const PAR24: &str = r#"<style:style style:name="Par24" style:family="paragraph"><style:text-properties fo:font-size="24pt"/></style:style>"#;

const RED: &str = r##"<style:style style:name="Red" style:family="text"><style:text-properties fo:color="#ff0000"/></style:style>"##;

/// A drawing with a text box of `paragraphs` and a rectangle beside it.
fn drawing(paragraphs: &str) -> Drawing {
    let mut drawing = Drawing::new();
    drawing.auto.push_str(STYLES);
    drawing.page(&format!(
        "<draw:frame draw:style-name=\"gr1\" svg:x=\"2cm\" svg:y=\"2cm\" svg:width=\"9cm\" svg:height=\"6cm\"><draw:text-box>{paragraphs}</draw:text-box></draw:frame>\
         <draw:rect draw:style-name=\"gr1\" svg:x=\"14cm\" svg:y=\"14cm\" svg:width=\"3cm\" svg:height=\"2cm\"/>"
    ))
}

/// The paragraphs of the text box as `content.xml` of `name` writes them.
fn written(dir: &Dir, name: &str) -> String {
    let content = part_of(&dir.read(name), "content.xml");
    let from = content.find("<draw:text-box>").unwrap_or_else(|| panic!("{name}: no text box in {content}"));
    content[from..].split("</draw:text-box>").next().unwrap_or_default().to_owned()
}

/// Every file of the chain draws as the first does, and the empty paragraph of `b.odg` and of `c.odg` holds its span.
fn kept(paragraphs: &str, label: &str) {
    let dir = Dir::new();
    saved_along(&dir, &drawing(paragraphs).bytes(), &CHAIN);
    let first = picture(&opened(&dir, "a.odg"));
    for name in &CHAIN[1..] {
        assert!(picture(&opened(&dir, name)) == first, "{label}: the picture of {name}");
    }
    let b = written(&dir, "b.odg");
    assert!(b.contains(r#"<text:p><text:span text:style-name="T32"></text:span></text:p>"#) || b.contains(EMPTY), "{label}: {b}");
    // (A run on a row that DiaCraft's data holds is written with every cell of the row the second time, so the name of its style may change.)
    assert_eq!(span_sizes(&dir, "c.odg"), span_sizes(&dir, "b.odg"), "{label}: the second trip says the same sizes");
}

#[test]
fn an_empty_line_keeps_its_size_through_a_vsdx_file_and_back() {
    kept(&format!("<text:p>first line</text:p>{EMPTY}<text:p>third line</text:p>"), "a size of its own");
    let line = |words: &str| format!(r#"<text:p><text:span text:style-name="T32">{words}</text:span></text:p>"#);
    kept(&format!("{}{EMPTY}{}", line("first line"), line("third line")), "all of one size");
    kept(&format!("{EMPTY}<text:p>second line</text:p>"), "at the start");
}

/// An empty paragraph with no span, on a paragraph style that states a size, keeps that size too: the style of the paragraph says it, and no span is written.
#[test]
fn an_empty_line_on_a_paragraph_style_with_a_size_keeps_it_through_a_vsdx_file() {
    let dir = Dir::new();
    let mut with = drawing(r#"<text:p>first line</text:p><text:p text:style-name="Par24"/><text:p>third line</text:p>"#);
    with.auto.push_str(PAR24);
    saved_along(&dir, &with.bytes(), &CHAIN);
    dir.write("plain.odg", &drawing("<text:p>first line</text:p><text:p/><text:p>third line</text:p>").bytes());
    let first = picture(&opened(&dir, "a.odg"));
    assert!(picture(&opened(&dir, "plain.odg")) != first, "the style's size shows at opening");
    for name in &CHAIN[1..] {
        assert!(picture(&opened(&dir, name)) == first, "the picture of {name}");
    }
    let content = part_of(&dir.read("b.odg"), "content.xml");
    assert!(written(&dir, "b.odg").contains(r#"<text:p text:style-name="Par24"></text:p>"#), "{content}");
    let style = content.split("style:name=\"Par24\"").nth(1).and_then(|rest| rest.split("</style:style>").next()).unwrap_or_default();
    assert!(style.contains(r#"fo:font-size="24pt""#), "{content}");
    assert!(written(&dir, "c.odg").contains(r#"<text:p text:style-name="Par24">"#), "{}", written(&dir, "c.odg"));
    assert!(
        span_sizes(&dir, "c.odg")[1].as_deref().is_none_or(|size| size == "24pt"),
        "a second trip says no other size: {}",
        written(&dir, "c.odg")
    );
}

/// A drawing that never left the `.odg` keeps the empty paragraph as the file had it, after a save with no edit and after one with an edit of another shape.
#[test]
fn an_empty_line_of_an_odg_keeps_its_markup() {
    let dir = Dir::new();
    let paragraphs = format!("<text:p>first line</text:p>{EMPTY}<text:p>third line</text:p>");
    dir.write("a.odg", &drawing(&paragraphs).bytes());
    let bytes = dir.read("a.odg");
    let before = written(&dir, "a.odg");
    let mut s = opened(&dir, "a.odg");
    run(&mut s, "file.save", json!({}));
    assert!(dir.read("a.odg") == bytes, "a save with no edit keeps the bytes");
    let other = s.document().expect("a drawing").pages.get(0).expect("a page").shapes.iter().nth(1).expect("the rectangle").id;
    run(&mut s, "shape.move", json!({ "ids": [other], "dx": 0.5, "dy": 0.0 }));
    run(&mut s, "file.save", json!({}));
    assert_eq!(written(&dir, "a.odg"), before);
}

/// The chain of `with` draws every file as the first, which does not draw as `other` does. The `Dir` holds the chain.
fn kept_apart(with: &Drawing, other: &Drawing, label: &str) -> Dir {
    let dir = Dir::new();
    saved_along(&dir, &with.bytes(), &CHAIN);
    dir.write("other.odg", &other.bytes());
    let first = picture(&opened(&dir, "a.odg"));
    assert!(picture(&opened(&dir, "other.odg")) != first, "{label}: at opening");
    for name in &CHAIN[1..] {
        assert!(picture(&opened(&dir, name)) == first, "{label}: the picture of {name}");
    }
    dir
}

/// Two spans with no character, the second with a colour only: the line has the size of the first, at opening and through a VSDX file.
#[test]
fn an_empty_line_takes_the_last_span_that_states_a_size_through_a_vsdx_file() {
    let between = |empty: &str| {
        let mut drawing = drawing(&format!("<text:p>first line</text:p>{empty}<text:p>third line</text:p>"));
        drawing.auto.push_str(RED);
        drawing
    };
    let spans = r#"<text:p><text:span text:style-name="T32"/><text:span text:style-name="Red"/></text:p>"#;
    let dir = kept_apart(&between(spans), &between("<text:p/>"), "two spans");
    for name in ["b.odg", "c.odg"] {
        assert_eq!(span_sizes(&dir, name)[1].as_deref(), Some("32pt"), "{name}: {}", written(&dir, name));
    }
}

/// An empty paragraph with no span between two bigger lines is lower than they are, at opening and through a VSDX file.
#[test]
fn an_empty_line_with_no_span_keeps_its_own_size_between_bigger_lines_through_a_vsdx_file() {
    let line = |words: &str| format!(r#"<text:p><text:span text:style-name="T32">{words}</text:span></text:p>"#);
    let between = |empty: &str| drawing(&format!("{}{empty}{}", line("first line"), line("third line")));
    kept_apart(&between("<text:p/>"), &between(EMPTY), "no span");
}

/// What stands inside each `text:p` of the part `content`, in order.
fn paragraphs_of(content: &str) -> Vec<&str> {
    content
        .split("<text:p")
        .skip(1)
        .filter(|rest| rest.starts_with(['>', ' ']))
        .map(|rest| rest.split_once('>').map_or("", |(_, inner)| inner.split("</text:p>").next().unwrap_or_default()))
        .collect()
}

/// The `fo:font-size` of the text style that the span of the paragraph `inner` names.
fn span_size<'c>(content: &'c str, inner: &str) -> Option<&'c str> {
    let name = inner.split("<text:span text:style-name=\"").nth(1)?.split('"').next()?;
    let style = content.get(content.find(&format!("style:name=\"{name}\""))?..)?.split("</style:style>").next()?;
    style.split("fo:font-size=\"").nth(1)?.split('"').next()
}

/// The size of the span of each paragraph of `name`, `None` for a paragraph that has none.
fn span_sizes(dir: &Dir, name: &str) -> Vec<Option<String>> {
    let content = part_of(&dir.read(name), "content.xml");
    paragraphs_of(&content).iter().map(|inner| span_size(&content, inner).map(str::to_owned)).collect()
}

/// A drawing of a `.vsdx` file, all words of 10 points and empty lines at the start, in the middle and at the end, says the size on each of them in an `.odg`, and a second trip adds nothing.
#[test]
fn the_empty_lines_of_a_vsdx_drawing_say_its_size_in_an_odg() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "text.box", json!({ "page": 1, "x": 3, "y": 4, "text": "\nfirst\n\nthird\n\n" }));
    let id = s.document().expect("a drawing").pages.get(0).expect("a page").shapes.iter().next().expect("the text box").id;
    run(&mut s, "text.format", json!({ "ids": [id], "size": 10.0 }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.vsdx") }));
    drop(s);
    for (from, to) in [("a.vsdx", "b.odg"), ("b.odg", "b.vsdx"), ("b.vsdx", "c.odg")] {
        let mut s = opened(&dir, from);
        run(&mut s, "file.save_as", json!({ "path": dir.path(to) }));
    }
    let said = span_sizes(&dir, "b.odg");
    assert_eq!(said, vec![Some("10pt".to_owned()); 5], "{}", part_of(&dir.read("b.odg"), "content.xml"));
    assert_eq!(span_sizes(&dir, "c.odg"), said, "a second trip");
    assert!(picture(&opened(&dir, "c.odg")) == picture(&opened(&dir, "a.vsdx")), "the picture of the page");
}

/// Large letters state their size on spans, and the empty line between them states none. Its size is that of the common graphic style above the shape's own, or, with none there, that of the default
/// style, never that of the letters beside it: at opening, and through a VSDX file, which gets no span of the letters' size on that line.
#[test]
fn an_empty_line_takes_the_size_of_the_styles_above_the_shape_s_through_a_vsdx_file() {
    let text = |name: &str, size: &str| {
        format!(r#"<style:style style:name="{name}" style:family="text"><style:text-properties fo:font-size="{size}"/></style:style>"#)
    };
    let default = r#"<style:default-style style:family="graphic"><style:text-properties fo:font-size="12pt"/></style:default-style>"#;
    let said = |name: &str| format!(r#"<text:p><text:span text:style-name="{name}"/></text:p>"#);
    for (common, name) in [(r#"<style:text-properties fo:font-size="18pt"/>"#, "Eighteen"), ("", "Twelve")] {
        let standard = format!(r#"<style:style style:name="standard" style:family="graphic">{common}</style:style>"#);
        let between = |empty: &str| {
            let line = |words: &str| format!(r#"<text:p><text:span text:style-name="Huge">{words}</text:span></text:p>"#);
            let mut drawing = Drawing::new().common(default).common(&standard);
            drawing.auto.push_str(r#"<style:style style:name="below" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:fill="none"/></style:style>"#);
            drawing.auto.push_str(&[text("Huge", "54pt"), text("Eighteen", "18pt"), text("Twelve", "12pt")].concat());
            drawing.page(&format!(
                "<draw:frame draw:style-name=\"below\" svg:x=\"2cm\" svg:y=\"2cm\" svg:width=\"9cm\" svg:height=\"9cm\"><draw:text-box>{}{empty}{}</draw:text-box></draw:frame>",
                line("first line"),
                line("third line")
            ))
        };
        let dir = kept_apart(&between("<text:p/>"), &between(&said("Huge")), name);
        dir.write("said.odg", &between(&said(name)).bytes());
        assert!(picture(&opened(&dir, "said.odg")) == picture(&opened(&dir, "a.odg")), "{name}: at opening");
        for file in ["b.odg", "c.odg"] {
            assert_ne!(span_sizes(&dir, file)[1].as_deref(), Some("54pt"), "{file}: {}", written(&dir, file));
        }
    }
}

/// A blank line of a new text is saved in the marked span that its letters are in, and stays so through a second save and through a VSDX file.
#[test]
fn a_blank_line_of_a_new_text_stays_in_the_marked_span() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "text.box", json!({ "page": 1, "x": 3, "y": 4, "text": "\none\n\n\nthree" }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.vsdx") }));
    drop(s);
    for (from, to) in [("a.odg", "b.odg"), ("a.odg", "c.vsdx"), ("c.vsdx", "d.odg"), ("a.vsdx", "e.odg")] {
        let mut s = opened(&dir, from);
        run(&mut s, "file.save_as", json!({ "path": dir.path(to) }));
    }
    let first = picture(&opened(&dir, "a.odg"));
    for name in ["a.odg", "b.odg", "d.odg", "e.odg"] {
        assert_eq!(span_sizes(&dir, name), vec![Some("12pt".to_owned()); 5], "{name}: {}", part_of(&dir.read(name), "content.xml"));
        assert!(picture(&opened(&dir, name)) == first, "the picture of {name}");
    }
}
