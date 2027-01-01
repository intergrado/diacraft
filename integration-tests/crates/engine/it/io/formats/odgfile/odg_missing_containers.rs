//! **A drawing of another program whose part has no `office:font-face-decls`, `office:styles` or `office:automatic-styles` takes a theme, a font, a line end and a style sheet**:
//! the save makes the element at the place the schema gives it, in the order `office:font-face-decls`, `office:styles`, `office:automatic-styles`, `office:master-styles`. An element that cannot
//! be placed for sure stays refused in words.

use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{assert_clean, save};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{DRAWING, Dir, Drawing, GR1, GR2, P1, content_of, id_of, open_bytes_in, package, part_of, rect};

/// The parts of a drawing to take out of its package.
struct Without<'a> {
    content: &'a [&'a str],
    styles: &'a [&'a str],
}

/// `xml` without the element `open` that ends with `close` (or the empty element `open`).
fn without(xml: &str, open: &str) -> String {
    if let Some(at) = xml.find(&format!("<{open}/>")) {
        return format!("{}{}", &xml[..at], &xml[at + open.len() + 3..]);
    }
    let start = xml.find(&format!("<{open}>")).unwrap_or_else(|| panic!("no {open} in {xml}"));
    let close = format!("</{open}>");
    let end = start + xml[start..].find(&close).unwrap() + close.len();
    format!("{}{}", &xml[..start], &xml[end..])
}

/// The package of `drawing`, with the elements of `gone` taken out of its parts.
fn packaged(drawing: &Drawing, gone: &Without<'_>) -> Vec<u8> {
    let content = gone.content.iter().fold(drawing.content_xml(), |xml, name| without(&xml, name));
    let styles = gone.styles.iter().fold(drawing.styles_xml(), |xml, name| without(&xml, name));
    let files = vec![
        ("content.xml".to_owned(), content.into_bytes()),
        ("styles.xml".to_owned(), styles.into_bytes()),
        ("meta.xml".to_owned(), drawing.meta_xml().into_bytes()),
    ];
    package(DRAWING, files)
}

/// A rectangle with words and a line, whose styles are in `office:styles`.
fn words_and_a_line() -> Drawing {
    let line = r#"<draw:line draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="L" svg:x1="2cm" svg:y1="12cm" svg:x2="6cm" svg:y2="12cm"><text:p/></draw:line>"#;
    Drawing { auto: String::new(), ..Drawing::new() }
        .common(&format!("{GR1}{GR2}{P1}"))
        .page(&format!("{}{line}", rect("a", (2.0, 3.0, 5.0, 3.0), "words")))
}

/// Where the start tag of `name` stands in `xml`; panics when it is not there once.
fn at_of(xml: &str, name: &str) -> usize {
    let found: Vec<usize> =
        xml.match_indices(&format!("<{name}")).filter(|(at, _)| xml[at + name.len() + 1..].starts_with([' ', '>', '/'])).map(|(at, _)| at).collect();
    assert_eq!(found.len(), 1, "one {name} in {xml}");
    found[0]
}

/// The elements of the list are in `xml` in this order, each once.
#[track_caller]
fn in_order(xml: &str, names: &[&str]) {
    let places: Vec<usize> = names.iter().map(|name| at_of(xml, name)).collect();
    assert!(places.windows(2).all(|p| p[0] < p[1]), "{names:?} are in this order: {xml}");
}

/// The page as it is exported.
fn drawn(dir: &Dir, s: &mut Session) -> String {
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    String::from_utf8(dir.read("page.svg")).unwrap()
}

/// Saves the drawing into its file, opens it and compares the page, then does the same after a move.
#[track_caller]
fn saved_and_drawn_again(dir: &Dir, s: &mut Session, what: &str) {
    let shown = drawn(dir, s);
    save(s);
    assert_eq!(drawn(dir, &mut opened(&dir.path("a.odg"))), shown, "{what}");
    let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    run(s, "shape.move", json!({ "ids": [id], "dx": 0.5, "dy": 0.0 }));
    let shown = drawn(dir, s);
    save(s);
    assert_eq!(drawn(dir, &mut opened(&dir.path("a.odg"))), shown, "{what}, a second edit");
}

/// Opens `bytes` as `a.odg`, makes the edit, saves and opens it again.
fn edited(dir: &Dir, bytes: &[u8], edit: &[(&str, Value)]) -> Session {
    let mut s = open_bytes_in(dir, "a.odg", bytes);
    for (command, params) in edit {
        run(&mut s, command, params.clone());
    }
    s
}

#[test]
fn a_content_part_with_no_font_declarations_and_no_automatic_styles_takes_a_theme() {
    let bytes = packaged(&words_and_a_line(), &Without { content: &["office:font-face-decls", "office:automatic-styles"], styles: &[] });
    for theme in ["fernwood", "cinderglow"] {
        let dir = Dir::new();
        let drop = json!({ "page": 0, "master": "rectangle", "x": 5.0, "y": 5.0 });
        let mut s = edited(&dir, &bytes, &[("theme.apply", json!({ "theme": theme, "variant": 1 })), ("shape.drop", drop)]);
        let new = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
        run(&mut s, "shape.set_text", json!({ "id": new, "text": "new words" }));
        saved_and_drawn_again(&dir, &mut s, theme);
        in_order(&content_of(&dir.read("a.odg")), &["office:font-face-decls", "office:automatic-styles", "office:body"]);
    }
}

#[test]
fn a_content_part_with_no_automatic_styles_takes_a_font_and_a_quick_style() {
    let bytes = packaged(&words_and_a_line(), &Without { content: &["office:font-face-decls", "office:automatic-styles"], styles: &[] });
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let a = id_of(s.document().unwrap(), 0, "a");
    run(&mut s, "text.format", json!({ "ids": [a], "font": "Liberation Serif" }));
    saved_and_drawn_again(&dir, &mut s, "a font");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains("Liberation Serif"), "{content}");
    in_order(&content, &["office:font-face-decls", "office:automatic-styles", "office:body"]);
    run(&mut s, "theme.apply", json!({ "theme": "inkstone" }));
    run(&mut s, "shape.quick_style", json!({ "ids": [a], "row": 1, "column": 2 }));
    saved_and_drawn_again(&dir, &mut s, "a quick style");
}

#[test]
fn a_styles_part_with_no_office_styles_takes_a_line_end_and_a_style_sheet() {
    let drawing = Drawing::new().page(&format!(
        "{}{}",
        rect("a", (2.0, 3.0, 5.0, 3.0), "words"),
        r#"<draw:line draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="L" svg:x1="2cm" svg:y1="12cm" svg:x2="6cm" svg:y2="12cm"><text:p/></draw:line>"#
    ));
    let bytes = packaged(&drawing, &Without { content: &[], styles: &["office:styles"] });
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let line = id_of(s.document().unwrap(), 0, "L");
    run(&mut s, "shape.format", json!({ "ids": [line], "end_arrow": 4 }));
    saved_and_drawn_again(&dir, &mut s, "a line end");
    let styles = part_of(&dir.read("a.odg"), "styles.xml");
    assert!(styles.contains("<draw:marker "), "{styles}");
    in_order(&styles, &["office:font-face-decls", "office:styles", "office:automatic-styles", "office:master-styles"]);
    // A theme adds a style sheet, on a file of its own that has none.
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    run(&mut s, "theme.apply", json!({ "theme": "fernwood", "variant": 1 }));
    saved_and_drawn_again(&dir, &mut s, "a style sheet");
    let styles = part_of(&dir.read("a.odg"), "styles.xml");
    assert!(styles.contains("<style:style "), "{styles}");
    in_order(&styles, &["office:font-face-decls", "office:styles", "office:automatic-styles", "office:master-styles"]);
}

#[test]
fn a_styles_part_with_no_containers_takes_a_font_and_a_style_on_a_background_page() {
    let mut drawing = Drawing::new().common(&format!("{GR1}{P1}")).page("");
    drawing.auto = String::new();
    let master = format!("<style:master-page style:name=\"Default\">{}</style:master-page>", rect("M", (2.0, 2.0, 5.0, 3.0), "master words"));
    let styles = without(&without(&drawing.styles_xml(), "office:automatic-styles"), "office:font-face-decls")
        .replace("<style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/>", &master);
    let files = vec![
        ("content.xml".to_owned(), drawing.content_xml().into_bytes()),
        ("styles.xml".to_owned(), styles.into_bytes()),
        ("meta.xml".to_owned(), drawing.meta_xml().into_bytes()),
    ];
    let bytes = package(DRAWING, files);
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let background = s.document().unwrap().pages.iter().find(|p| p.shapes.iter().any(|m| m.name.as_deref() == Some("M"))).unwrap().id;
    let m = s.document().unwrap().pages.iter().flat_map(|p| p.shapes.iter()).find(|m| m.name.as_deref() == Some("M")).unwrap().id;
    run(&mut s, "text.format", json!({ "ids": [m], "page": background, "font": "Liberation Serif" }));
    save(&mut s);
    let styles = part_of(&dir.read("a.odg"), "styles.xml");
    in_order(&styles, &["office:font-face-decls", "office:styles", "office:automatic-styles", "office:master-styles"]);
    assert!(styles.contains("Liberation Serif"), "{styles}");
    let again = save(&mut s);
    assert_eq!(again["edited"], false, "{again}");
}

#[test]
fn a_flat_drawing_with_no_office_styles_takes_a_line_end_and_a_font() {
    let drawing = Drawing::new().page(&format!(
        "{}{}",
        rect("a", (2.0, 3.0, 5.0, 3.0), "words"),
        r#"<draw:line draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="L" svg:x1="2cm" svg:y1="12cm" svg:x2="6cm" svg:y2="12cm"><text:p/></draw:line>"#
    ));
    let flat = drawing.flat_xml(DRAWING).replace("<office:styles/>", "");
    assert!(!flat.contains("office:styles"), "{flat}");
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.fodg", flat.as_bytes());
    let (a, line) = (id_of(s.document().unwrap(), 0, "a"), id_of(s.document().unwrap(), 0, "L"));
    run(&mut s, "shape.format", json!({ "ids": [line], "end_arrow": 4 }));
    run(&mut s, "text.format", json!({ "ids": [a], "font": "Liberation Serif" }));
    let saved = run(&mut s, "file.save", json!({}));
    assert_clean(&saved, "a save of the flat drawing");
    let out = String::from_utf8(dir.read("a.fodg")).unwrap();
    in_order(&out, &["office:font-face-decls", "office:styles", "office:automatic-styles", "office:master-styles"]);
    assert!(out.contains("<draw:marker ") && out.contains("Liberation Serif"), "{out}");
}

/// The element would go before one that declares a namespace of its own, which the new element does not stand inside: it stays refused in words.
#[test]
fn an_office_styles_that_cannot_be_placed_for_sure_stays_refused() {
    let drawing = Drawing::new().page(&format!(
        "{}{}",
        rect("a", (2.0, 3.0, 5.0, 3.0), "words"),
        r#"<draw:line draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="L" svg:x1="2cm" svg:y1="12cm" svg:x2="6cm" svg:y2="12cm"><text:p/></draw:line>"#
    ));
    let styles = without(&drawing.styles_xml(), "office:styles").replace("<office:automatic-styles>", "<office:automatic-styles xmlns:x=\"urn:x\">");
    let files = vec![
        ("content.xml".to_owned(), drawing.content_xml().into_bytes()),
        ("styles.xml".to_owned(), styles.into_bytes()),
        ("meta.xml".to_owned(), drawing.meta_xml().into_bytes()),
    ];
    let dir = Dir::new();
    let bytes = package(DRAWING, files);
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let line = id_of(s.document().unwrap(), 0, "L");
    run(&mut s, "shape.format", json!({ "ids": [line], "end_arrow": 4 }));
    match s.execute("file.save", &json!({})) {
        Err(EngineError::Failed { msg, .. }) => assert!(msg.contains("written in a way that DiaCraft cannot add the change to"), "{msg}"),
        other => panic!("the save was not refused: {other:?}"),
    }
    assert_eq!(dir.read("a.odg"), bytes, "nothing was written");
}
