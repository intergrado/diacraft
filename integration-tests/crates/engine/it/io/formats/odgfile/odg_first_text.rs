//! The first text of a shape whose element in the `.odg` file holds no paragraph, as other programs write a shape with no text: a save puts it where the element's content model has it. And the first
//! text of one that holds an empty paragraph with a style: it looks in the window as it will in the file.

use diacraft_doc::TextPart;
use diacraft_engine::Session;
use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, GR1, content_of, id_of, open_bytes_in, read_back};

/// The attributes of a shape's frame.
const FRAME: &str = r#"draw:style-name="gr1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm""#;

fn opened(dir: &Dir, shapes: &str) -> Session {
    open_bytes_in(dir, "a.odg", &Drawing::new().page(shapes).bytes())
}

/// The content part of the drawing after `text` is typed on the shape `R` and the drawing is saved, checked to read back as that text.
fn saved_with(shapes: &str, text: &str) -> String {
    let dir = Dir::new();
    let mut s = opened(&dir, shapes);
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": text }));
    let said = s.execute("file.save", &json!({}));
    assert!(said.is_ok(), "the save of a typed text: {}", said.unwrap_err());
    let bytes = dir.read("a.odg");
    assert_eq!(text_of(&bytes), text);
    content_of(&bytes)
}

/// The characters of the shape `R` as a drawing is read.
fn text_of(bytes: &[u8]) -> String {
    let (doc, _) = read_back(bytes);
    let shape = doc.pages.iter().flat_map(|page| page.shapes.iter()).find(|s| s.name_u.as_deref() == Some("R")).expect("the shape");
    let parts = shape.text.iter().flat_map(|text| &text.parts);
    parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.to_string()) } else { None }).collect()
}

/// Where each of `marks` stands in `content`, in the order given: each is there once, and after the one before it.
fn in_order(content: &str, marks: &[&str]) {
    let places: Vec<usize> = marks.iter().map(|mark| content.find(mark).unwrap_or_else(|| panic!("{mark} in {content}"))).collect();
    assert!(places.is_sorted(), "{marks:?} stand at {places:?} in {content}");
    assert!(marks.iter().all(|mark| content.matches(mark).count() == 1), "{marks:?} each once in {content}");
}

/// Text typed on a shape whose element holds no paragraph, as other programs write one with no text, is saved into the file.
#[test]
fn a_text_typed_on_a_shape_with_no_paragraph_in_the_file_is_saved() {
    let dir = Dir::new();
    let mut s = opened(&dir, r#"<draw:rect draw:style-name="gr1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"/>"#);
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "typed" }));
    let said = s.execute("file.save", &json!({}));
    assert!(said.is_ok(), "the save of a typed text: {}", said.unwrap_err());
    assert!(content_of(&dir.read("a.odg")).contains("typed</text:p>"));
}

#[test]
fn each_paragraph_typed_on_a_shape_with_no_paragraph_is_saved() {
    let content = saved_with(&format!("<draw:rect {FRAME}/>"), "one\ntwo");
    in_order(&content, &["<draw:rect", "one</text:p>", "two</text:p>", "</draw:rect>"]);
}

/// The text comes after the title and before the outline of a custom shape, as the schema has them.
#[test]
fn the_first_text_of_a_custom_shape_stands_before_its_outline() {
    let outline =
        r#"<draw:enhanced-geometry svg:viewBox="0 0 100 100" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 100 0 100 100 0 100 Z N"/>"#;
    let content = saved_with(&format!("<draw:custom-shape {FRAME}>{outline}</draw:custom-shape>"), "typed");
    in_order(&content, &["<draw:custom-shape", "typed</text:p>", "<draw:enhanced-geometry", "</draw:custom-shape>"]);
    let content = saved_with(&format!("<draw:custom-shape {FRAME}><svg:title>T</svg:title>{outline}</draw:custom-shape>"), "typed");
    in_order(&content, &["<svg:title>T", "typed</text:p>", "<draw:enhanced-geometry"]);
}

#[test]
fn the_first_text_of_a_text_box_stands_in_the_box() {
    for text_box in ["<draw:text-box/>", "<draw:text-box></draw:text-box>"] {
        let content = saved_with(&format!("<draw:frame {FRAME}>{text_box}</draw:frame>"), "typed");
        in_order(&content, &["<draw:frame", "<draw:text-box>", "typed</text:p>", "</draw:text-box>", "</draw:frame>"]);
    }
}

/// An element with no content at all is given its title and its text by one save, in the order the schema has them.
#[test]
fn a_title_and_a_text_given_to_one_empty_element_are_both_saved() {
    let dir = Dir::new();
    let mut s = opened(&dir, &format!("<draw:rect {FRAME}/>"));
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "typed" }));
    run(&mut s, "shape.alt_text", json!({ "id": id, "title": "Pump" }));
    let said = s.execute("file.save", &json!({}));
    assert!(said.is_ok(), "the save: {}", said.unwrap_err());
    let bytes = dir.read("a.odg");
    in_order(&content_of(&bytes), &["<draw:rect", "<svg:title>Pump", "typed</text:p>", "</draw:rect>"]);
    assert_eq!(text_of(&bytes), "typed");
}

/// A circle written empty that one save stretches and gives its first text is written as an ellipse: the end tag has the name of the start tag, and the text stands between them.
#[test]
fn an_empty_circle_stretched_and_given_a_text_is_read_again_with_both() {
    let dir = Dir::new();
    let circle = r#"<draw:circle draw:style-name="gr1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="4cm"/>"#;
    let mut s = opened(&dir, circle);
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "8 cm" }));
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "typed" }));
    run(&mut s, "shape.alt_text", json!({ "id": id, "title": "Pump" }));
    let said = s.execute("file.save", &json!({}));
    assert!(said.is_ok(), "the save: {}", said.unwrap_err());
    let bytes = dir.read("a.odg");
    in_order(&content_of(&bytes), &["<draw:ellipse", "<svg:title>Pump", "typed</text:p>", "</draw:ellipse>"]);
    assert_eq!(text_of(&bytes), "typed");
}

/// The text of such a shape is edited and taken away again as any other is.
#[test]
fn the_first_text_of_a_shape_is_edited_by_the_next_save() {
    let dir = Dir::new();
    let mut s = opened(&dir, &format!("<draw:ellipse {FRAME}/>"));
    let id = id_of(s.document().unwrap(), 0, "R");
    for text in ["typed", "typed and more\nof it", ""] {
        run(&mut s, "shape.set_text", json!({ "id": id, "text": text }));
        let said = s.execute("file.save", &json!({}));
        assert!(said.is_ok(), "the save of {text:?}: {}", said.unwrap_err());
        assert_eq!(text_of(&dir.read("a.odg")), text);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ an empty paragraph with a style

/// The bytes of a drawing of the rectangle `R` that holds one empty paragraph on `P1`: centred, and 14 points and bold by its parent.
fn styled_box() -> Vec<u8> {
    let mut drawing = Drawing::new().page(&format!(r#"<draw:rect {FRAME}><text:p text:style-name="P1"/></draw:rect>"#));
    drawing.common =
        r#"<style:style style:name="Lead" style:family="paragraph"><style:text-properties fo:font-size="14pt" fo:font-weight="bold"/></style:style>"#
            .to_owned();
    drawing.auto = format!(
        r#"{GR1}<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Lead"><style:paragraph-properties fo:text-align="center"/></style:style>"#
    );
    drawing.bytes()
}

/// The alignment, the size and the weight that the shape `R` shows.
fn look(s: &mut Session) -> (String, f64, bool) {
    let id = id_of(s.document().unwrap(), 0, "R");
    let said = run(s, "shape.formatting", json!({ "ids": [id] }));
    let shape = &said["shapes"][0];
    (shape["align"].as_str().unwrap().to_owned(), shape["size"].as_f64().unwrap(), shape["bold"].as_bool().unwrap())
}

fn centred() -> (String, f64, bool) {
    ("center".to_owned(), 14.0, true)
}

/// Types `text` on the shape `R`.
fn type_in(s: &mut Session, text: &str) {
    let id = id_of(s.document().unwrap(), 0, "R");
    run(s, "shape.set_text", json!({ "id": id, "text": text }));
}

/// What a save said was not as the drawing has it.
fn differs(said: &serde_json::Value) -> serde_json::Value {
    said["checked"]["classes"].clone()
}

#[test]
fn words_typed_in_an_empty_paragraph_look_before_the_save_as_they_do_after_it() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &styled_box());
    type_in(&mut s, "typed");
    assert_eq!(look(&mut s), centred(), "in the window, before a save");
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(differs(&said), json!([]), "{said}");
    let bytes = dir.read("a.odg");
    assert!(content_of(&bytes).contains(r#"<text:p text:style-name="P1">typed</text:p>"#), "{}", content_of(&bytes));
    let mut again = open_bytes_in(&dir, "b.odg", &bytes);
    assert_eq!((look(&mut again), text_of(&bytes)), (centred(), "typed".to_owned()), "in the file opened again");
}

#[test]
fn words_typed_in_an_empty_paragraph_that_was_a_diacraft_file_look_as_they_will_in_the_odg() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &styled_box());
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    let mut kept = Session::isolated();
    run(&mut kept, "file.open", json!({ "path": dir.path("b.diacraft") }));
    let said = run(&mut kept, "file.save_as", json!({ "path": dir.path("empty.odg") }));
    assert_eq!(differs(&said), json!([]), "{said}");
    let content = content_of(&dir.read("empty.odg"));
    assert!(!content.contains("diacraft:") && content.contains(r#"<text:p text:style-name="P1"/>"#), "the empty box costs nothing: {content}");
    let mut kept = Session::isolated();
    run(&mut kept, "file.open", json!({ "path": dir.path("b.diacraft") }));
    type_in(&mut kept, "typed");
    assert_eq!(look(&mut kept), centred(), "in the window, before a save");
    let said = run(&mut kept, "file.save_as", json!({ "path": dir.path("c.odg") }));
    assert_eq!(differs(&said), json!([]), "{said}");
    let bytes = dir.read("c.odg");
    let mut again = open_bytes_in(&dir, "d.odg", &bytes);
    assert_eq!((look(&mut again), text_of(&bytes)), (centred(), "typed".to_owned()), "{}", content_of(&bytes));
}

/// An alignment set on the empty box is the box's: it goes through the files, and words typed there at last stand by it.
#[test]
fn words_typed_in_an_empty_box_that_was_aligned_right_are_at_the_right() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &styled_box());
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "text.format", json!({ "ids": [id], "align": "right" }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("c.odg") }));
    let mut again = open_bytes_in(&dir, "d.odg", &dir.read("c.odg"));
    type_in(&mut again, "typed");
    let right = ("right".to_owned(), 14.0, true);
    assert_eq!(look(&mut again), right, "typed in the file opened again");
    run(&mut again, "file.save", json!({}));
    let bytes = dir.read("d.odg");
    let mut last = open_bytes_in(&dir, "e.odg", &bytes);
    assert_eq!((look(&mut last), text_of(&bytes)), (right, "typed".to_owned()), "{}", content_of(&bytes));
}

/// Words that an undo takes away leave the file as it was: its own bytes when none were saved, and the box with the look it had when they were.
#[test]
fn words_typed_in_an_empty_box_and_undone_leave_its_paragraph_as_it_was() {
    let dir = Dir::new();
    let source = styled_box();
    let mut s = open_bytes_in(&dir, "a.odg", &source);
    type_in(&mut s, "typed");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "file.save", json!({}));
    assert!(dir.read("a.odg") == source, "the file's own bytes: {}", content_of(&dir.read("a.odg")));
    type_in(&mut s, "typed");
    run(&mut s, "file.save", json!({}));
    run(&mut s, "edit.undo", json!({}));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(differs(&said), json!([]), "{said}");
    let bytes = dir.read("a.odg");
    assert!(text_of(&bytes).is_empty() && content_of(&bytes).contains(r#"<text:p text:style-name="P1""#), "{}", content_of(&bytes));
    let mut again = open_bytes_in(&dir, "b.odg", &bytes);
    type_in(&mut again, "typed");
    assert_eq!(look(&mut again), centred());
}

// ------------------------------------------------------------------------------------------------------------------------------ a format set before the first word

/// What `shape.formatting` says of the text of the shape `id`.
fn text_look(s: &mut Session, id: u32) -> serde_json::Value {
    let said = run(s, "shape.formatting", json!({ "ids": [id] }));
    let shape = &said["shapes"][0];
    let fields = ["bold", "italic", "underline", "strike", "color", "size", "font", "align", "valign"];
    fields.into_iter().map(|field| (field.to_owned(), shape[field].clone())).collect::<serde_json::Map<_, _>>().into()
}

/// A drawing of one box with no words, in the theme given, saved as `a.odg`; and the box's number.
fn empty_box_saved(dir: &Dir, theme: Option<&str>) -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    if let Some(theme) = theme {
        run(&mut s, "theme.apply", json!({ "theme": theme, "variant": 0 }));
    }
    let made = run(&mut s, "shape.drop", json!({ "master": "process", "stencil": "flowchart", "page": 1, "x": 3.0, "y": 5.0 }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    (s, u32::try_from(made["id"].as_u64().unwrap()).unwrap())
}

/// Every text format, set on a shape with no words after the drawing was saved, is saved: the file opened again has it, a save with no edit writes the same bytes in both sessions, and the first word has it.
#[test]
fn a_text_format_of_a_shape_with_no_words_is_saved_and_the_first_word_has_it() {
    let formats = [
        json!({ "bold": true }),
        json!({ "italic": true }),
        json!({ "underline": true }),
        json!({ "strike": true }),
        json!({ "color": "#C00000" }),
        json!({ "color": "theme:accent2" }),
        json!({ "size": 14 }),
        json!({ "font": "Carlito" }),
        json!({ "align": "right" }),
        json!({ "valign": "top" }),
        json!({ "bold": true, "size": 18, "align": "left" }),
    ];
    for (theme, format) in [None, Some("tidepool")].into_iter().flat_map(|theme| formats.iter().map(move |format| (theme, format))) {
        let what = format!("{format} in {theme:?}");
        let dir = Dir::new();
        let (mut s, id) = empty_box_saved(&dir, theme);
        let mut params = format.clone();
        params["ids"] = json!([id]);
        run(&mut s, "text.format", params);
        let said = s.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!((said["edited"].clone(), differs(&said)), (json!(true), json!([])), "{what}: {said}");
        let made = dir.read("a.odg");
        run(&mut s, "file.save", json!({}));
        assert!(dir.read("a.odg") == made, "{what}: a second save in the session");
        let mut again = open_bytes_in(&dir, "b.odg", &made);
        run(&mut again, "file.save", json!({}));
        assert!(dir.read("b.odg") == made, "{what}: a save of the file opened again");
        assert_eq!(text_look(&mut again, id), text_look(&mut s, id), "{what}: with no words");
        for session in [&mut s, &mut again] {
            run(session, "shape.set_text", json!({ "id": id, "text": "word" }));
        }
        assert_eq!(text_look(&mut again, id), text_look(&mut s, id), "{what}: the first word");
    }
}

/// The first word on such a format is written with it, so that another program shows it; and one that an undo takes back is no format of the file.
#[test]
fn a_word_typed_on_the_format_of_an_empty_shape_is_written_with_it_and_an_undone_format_is_gone() {
    let dir = Dir::new();
    let (mut s, id) = empty_box_saved(&dir, None);
    let plain = text_look(&mut s, id);
    run(&mut s, "text.format", json!({ "ids": [id], "bold": true, "size": 14, "align": "right" }));
    run(&mut s, "file.save", json!({}));
    // The empty paragraph names a style that says it, for the first word that another program gives the shape.
    let content = content_of(&dir.read("a.odg"));
    let looks = [r#"fo:font-weight="bold""#, r#"fo:font-size="14pt""#, r#"fo:text-align="right""#];
    assert!(content.contains(r#"<text:p text:style-name="P"#) && looks.iter().all(|look| content.contains(look)), "{content}");
    let mut again = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
    run(&mut again, "shape.set_text", json!({ "id": id, "text": "word" }));
    let said = run(&mut again, "file.save", json!({}));
    assert_eq!(differs(&said), json!([]), "{said}");
    let content = content_of(&dir.read("b.odg"));
    assert!([r#"fo:font-weight="bold""#, r#"fo:font-size="14pt""#, r#"fo:text-align="right""#].iter().all(|a| content.contains(a)), "{content}");
    let mut last = open_bytes_in(&dir, "c.odg", &dir.read("b.odg"));
    assert_eq!(text_look(&mut last, id), text_look(&mut again, id));
    // Another format set in the file opened again takes the place of the first.
    let mut other = open_bytes_in(&dir, "e.odg", &dir.read("a.odg"));
    run(&mut other, "text.format", json!({ "ids": [id], "bold": false, "italic": true, "align": "center" }));
    let said = run(&mut other, "file.save", json!({}));
    assert_eq!(differs(&said), json!([]), "{said}");
    let content = content_of(&dir.read("e.odg"));
    assert!(content.contains(r#"fo:font-style="italic""#) && !content.contains(r#"fo:font-weight="bold""#), "{content}");
    let mut read = open_bytes_in(&dir, "f.odg", &dir.read("e.odg"));
    assert_eq!(text_look(&mut read, id), text_look(&mut other, id));
    // The format is undone in the first session, and the save after it takes it out of the file.
    run(&mut s, "edit.undo", json!({}));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!((said["edited"].clone(), differs(&said)), (json!(true), json!([])), "{said}");
    let mut undone = open_bytes_in(&dir, "d.odg", &dir.read("a.odg"));
    assert_eq!(text_look(&mut undone, id), plain);
    assert!(!content_of(&dir.read("a.odg")).contains(r#"fo:font-weight="bold""#), "nothing of the file says it");
}

/// The empty box of another program's file, whose paragraph says a look: another alignment, and no weight, are the box's when the file is opened again.
#[test]
fn a_format_set_on_the_empty_box_of_another_programs_file_wins_over_its_paragraph() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &styled_box());
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "text.format", json!({ "ids": [id], "align": "right", "bold": false }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(differs(&said), json!([]), "{said}");
    let mut again = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
    type_in(&mut again, "typed");
    let right = ("right".to_owned(), 14.0, false);
    assert_eq!(look(&mut again), right);
    run(&mut again, "file.save", json!({}));
    let mut last = open_bytes_in(&dir, "c.odg", &dir.read("b.odg"));
    assert_eq!((look(&mut last), text_of(&dir.read("b.odg"))), (right, "typed".to_owned()));
}
