//! **Words that another program hid** (`text:display="none"` on a run of an `.odg`, ODF 1.4). They are not drawn, take no room in the line and are not found as shown words. They stay in
//! the drawing and go back into an `.odg` hidden; `.vsdx` and `.drawio` have no hidden run, so those files hold none of them and the save says so. A run that says `true` or `condition` is shown.

use diacraft_container::zip::{Archive, ArchiveWriter, Method};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::save;
use crate::support::odg_build::{Dir, Drawing, content_of, open_drawing, rect};
use crate::{blank_session, run};

/// The words another program hid. No other text of the drawings holds them.
const SECRET: &str = "QUIETLY";

/// The styles of the runs: `T1` hidden, `T2` said to be shown and `T3` shown on a condition.
const STYLES: &str = concat!(
    r#"<style:style style:name="T1" style:family="text"><style:text-properties text:display="none"/></style:style>"#,
    r#"<style:style style:name="T2" style:family="text"><style:text-properties text:display="true"/></style:style>"#,
    r#"<style:style style:name="T3" style:family="text"><style:text-properties text:display="condition" text:condition="ooow:1==2"/></style:style>"#,
);

/// A run of `words` on the text style `style`.
fn span(style: &str, words: &str) -> String {
    format!("<text:span text:style-name=\"{style}\">{words}</text:span>")
}

/// A drawing of rectangles, each holding one of `inners` as its one paragraph.
fn drawing(inners: &[String]) -> Drawing {
    let mut d = Drawing::new();
    d.auto.push_str(STYLES);
    let mut shapes = String::new();
    for (n, inner) in inners.iter().enumerate() {
        shapes.push_str(&rect(&format!("S{n}"), (2.0, 2.0 + 4.0 * n as f64, 10.0, 3.0), inner));
    }
    d.page(&shapes)
}

/// `AB ` then the hidden words then `CD`: the words `AB CD` show.
fn around() -> String {
    format!("AB {}CD", span("T1", SECRET))
}

/// The PNG of the first page, as a program is handed it.
fn picture(s: &mut Session) -> String {
    diacraft_engine::measure::use_bundled_fonts();
    run(s, "page.picture", json!({}))["png"].as_str().expect("the PNG").to_owned()
}

fn picture_of(d: &Drawing) -> String {
    let dir = Dir::new();
    picture(&mut open_drawing(&dir, d))
}

/// The id of the shape `n` of the drawing of [`drawing`], counted from 0.
fn id_of(s: &Session, n: usize) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().shapes.get(n).unwrap().id
}

/// What `text.copy` says of the whole text of shape `n`.
fn copied(s: &mut Session, n: usize) -> Value {
    let id = id_of(s, n);
    run(s, "text.copy", json!({ "id": id }))
}

/// The shown words of shape `n` and the hidden ones with the place of each.
#[track_caller]
fn assert_words(s: &mut Session, n: usize, shown: &str, hidden: &[(usize, &str)]) {
    let answer = copied(s, n);
    assert_eq!(answer["text"], shown, "{answer}");
    let got: Vec<(u64, String)> = answer["hidden"]
        .as_array()
        .map(|list| list.iter().map(|h| (h["at"].as_u64().unwrap(), h["text"].as_str().unwrap().to_owned())).collect())
        .unwrap_or_default();
    let want: Vec<(u64, String)> = hidden.iter().map(|(at, words)| (*at as u64, (*words).to_owned())).collect();
    assert_eq!(got, want, "the hidden words: {answer}");
}

/// Every time the body of the file `name` holds `words`, they stand in a `text:span` of a style that says `text:display="none"`. The body alone: DiaCraft's data of a shape, on its style before the
/// body, may hold the words too, and no other program shows it.
#[track_caller]
fn assert_hidden_in_the_file(dir: &Dir, name: &str, words: &str) {
    let content = content_of(&dir.read(name));
    let body = content.find("<office:body").unwrap_or_else(|| panic!("{name}: no body: {content}"));
    let places: Vec<usize> = content[body..].match_indices(words).map(|(at, _)| body + at).collect();
    assert!(!places.is_empty(), "{name}: the body holds no {words}: {content}");
    for at in places {
        let open = body + content[body..at].rfind("<text:span ").unwrap_or_else(|| panic!("{words} is in no span: {content}"));
        let tag = &content[open..at];
        assert!(!tag.contains("</text:span>"), "{name}: {words} is after its span: {content}");
        let style =
            tag.split("text:style-name=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_else(|| panic!("a span with no style: {tag}"));
        let def = content.find(&format!("style:name=\"{style}\"")).unwrap_or_else(|| panic!("no style {style}: {content}"));
        let rest = &content[def..];
        let rest = &rest[..rest.find("</style:style>").unwrap_or(rest.len())];
        assert!(rest.contains("text:display=\"none\""), "{name}: the style of the words does not hide them: {rest}");
    }
}

/// Whether `bytes` hold the hidden words as they are.
fn holds(bytes: &[u8]) -> bool {
    bytes.windows(SECRET.len()).any(|w| w == SECRET.as_bytes())
}

/// The entries of the `.vsdx` package `bytes`, each with its name and what it holds.
fn entries_of(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut archive = Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let names: Vec<(usize, String)> = archive.entries().iter().enumerate().filter(|(_, e)| !e.folder).map(|(at, e)| (at, e.name.clone())).collect();
    names.into_iter().map(|(at, name)| (name, archive.inflate(at, &mut diacraft_container::Work::default()).unwrap())).collect()
}

fn saved_as(s: &mut Session, dir: &Dir, name: &str) -> Value {
    run(s, "file.save_as", json!({ "path": dir.path(name) }))
}

fn opened(dir: &Dir, name: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

/// **The words are not drawn and take no room**: the picture of `AB ` + hidden + `CD` is the picture of `AB CD`, and not that of the three together.
#[test]
fn words_another_program_hid_are_not_drawn_and_take_no_room() {
    let shown = picture_of(&drawing(&["AB CD".to_owned()]));
    assert_ne!(picture_of(&drawing(&[format!("AB {SECRET}CD")])), shown, "the picture does tell the words apart");
    assert_eq!(picture_of(&drawing(&[around()])), shown);
}

#[test]
fn a_run_that_says_true_or_condition_is_shown() {
    let plain = picture_of(&drawing(&["AB CD EF".to_owned()]));
    let said = drawing(&[format!("AB {}{}", span("T2", "CD "), span("T3", "EF"))]);
    assert_eq!(picture_of(&said), plain);
}

/// A text of hidden words alone is an empty text: nothing is drawn of it.
#[test]
fn a_text_of_hidden_words_alone_draws_no_text() {
    let empty = picture_of(&drawing(&[String::new()]));
    assert_eq!(picture_of(&drawing(&[span("T1", SECRET)])), empty);
}

#[test]
fn reading_a_text_says_the_shown_words_and_marks_the_hidden_ones() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[around()]));
    assert_words(&mut s, 0, "AB CD", &[(3, SECRET)]);
}

#[test]
fn a_search_does_not_find_hidden_words_and_a_replace_leaves_them() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[around()]));
    let found = run(&mut s, "edit.find", json!({ "what": SECRET }));
    assert_eq!(found["matches"].as_array().map(Vec::len), Some(0), "{found}");
    // A match after the hidden words leaves them where they stand.
    run(&mut s, "edit.replace", json!({ "what": "CD", "with": "XY" }));
    assert_words(&mut s, 0, "AB XY", &[(3, SECRET)]);
    // A match that crosses their place: what replaces it joins the run of its first character, so they stand after it.
    run(&mut s, "edit.replace", json!({ "what": " XY", "with": " ZW" }));
    assert_words(&mut s, 0, "AB ZW", &[(5, SECRET)]);
}

/// **Typing** counts the shown words: what is typed at the place of the hidden words joins the shown run before them, a range that covers them takes only the shown words around them, and Undo brings
/// the text back.
#[test]
fn typing_before_at_and_after_the_hidden_words_keeps_them() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[around()]));
    let id = id_of(&s, 0);
    run(&mut s, "shape.set_text", json!({ "id": id, "start": 0, "end": 0, "text": "1" }));
    assert_words(&mut s, 0, "1AB CD", &[(4, SECRET)]);
    run(&mut s, "shape.set_text", json!({ "id": id, "start": 4, "end": 4, "text": "2" }));
    assert_words(&mut s, 0, "1AB 2CD", &[(5, SECRET)]);
    run(&mut s, "shape.set_text", json!({ "id": id, "start": 7, "end": 7, "text": "3" }));
    assert_words(&mut s, 0, "1AB 2CD3", &[(5, SECRET)]);
    assert_eq!(picture(&mut s), picture_of(&drawing(&["1AB 2CD3".to_owned()])), "what was typed is shown");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_words(&mut s, 0, "AB CD", &[(3, SECRET)]);
    // A range that covers the place of the hidden words.
    run(&mut s, "shape.set_text", json!({ "id": id, "start": 1, "end": 4, "text": "" }));
    assert_words(&mut s, 0, "AD", &[(1, SECRET)]);
}

#[test]
fn typing_in_a_text_of_hidden_words_alone_shows_what_is_typed() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[span("T1", SECRET)]));
    let id = id_of(&s, 0);
    run(&mut s, "shape.set_text", json!({ "id": id, "start": 0, "end": 0, "text": "new" }));
    assert_words(&mut s, 0, "new", &[(3, SECRET)]);
    assert_eq!(picture(&mut s), picture_of(&drawing(&["new".to_owned()])));
    saved_as(&mut s, &dir, "b.odg");
    assert_hidden_in_the_file(&dir, "b.odg", SECRET);
    assert_words(&mut opened(&dir, "b.odg"), 0, "new", &[(3, SECRET)]);
}

#[test]
fn a_save_into_the_odg_keeps_the_words_hidden() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[around()]));
    let id = id_of(&s, 0);
    run(&mut s, "shape.set_text", json!({ "id": id, "start": 0, "end": 0, "text": "1" }));
    save(&mut s);
    assert_hidden_in_the_file(&dir, "a.odg", SECRET);
    let mut again = opened(&dir, "a.odg");
    assert_words(&mut again, 0, "1AB CD", &[(4, SECRET)]);
    assert_eq!(picture(&mut again), picture_of(&drawing(&["1AB CD".to_owned()])));
}

/// A format of the whole text reaches the hidden words too, and they stay hidden in the file.
#[test]
fn a_format_of_the_whole_text_keeps_the_words_hidden() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[around()]));
    let id = id_of(&s, 0);
    run(&mut s, "text.format", json!({ "ids": [id], "bold": true }));
    save(&mut s);
    assert_hidden_in_the_file(&dir, "a.odg", SECRET);
    assert_words(&mut opened(&dir, "a.odg"), 0, "AB CD", &[(3, SECRET)]);
}

#[test]
fn a_drawing_saved_as_diacraft_and_back_keeps_the_words_hidden() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[around()]));
    saved_as(&mut s, &dir, "b.diacraft");
    let mut native = opened(&dir, "b.diacraft");
    assert_words(&mut native, 0, "AB CD", &[(3, SECRET)]);
    assert_eq!(picture(&mut native), picture_of(&drawing(&["AB CD".to_owned()])));
    saved_as(&mut native, &dir, "c.odg");
    assert_hidden_in_the_file(&dir, "c.odg", SECRET);
    assert_words(&mut opened(&dir, "c.odg"), 0, "AB CD", &[(3, SECRET)]);
}

#[test]
fn a_copied_shape_keeps_its_hidden_words() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[around()]));
    let id = id_of(&s, 0);
    run(&mut s, "edit.copy", json!({ "ids": [id] }));
    run(&mut s, "edit.paste", json!({}));
    assert_words(&mut s, 1, "AB CD", &[(3, SECRET)]);
    save(&mut s);
    let again = &mut opened(&dir, "a.odg");
    assert_words(again, 0, "AB CD", &[(3, SECRET)]);
    assert_words(again, 1, "AB CD", &[(3, SECRET)]);
}

/// **A `.vsdx` has no hidden text**: no text of the file holds the words, DiaCraft's data in it carries them, the save says how many words there were, the check after the save finds no more than it
/// finds in the same drawing with no hidden words, and DiaCraft finds them hidden again when it opens the file.
#[test]
fn a_save_as_vsdx_holds_the_words_in_no_text_and_says_so() {
    let dir = Dir::new();
    let mut plain = open_drawing(&dir, &drawing(&["AB CD".to_owned()]));
    let checked = saved_as(&mut plain, &dir, "p.vsdx")["checked"].clone();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[around()]));
    let saved = saved_as(&mut s, &dir, "b.vsdx");
    let entries = entries_of(&dir.read("b.vsdx"));
    let drawn: Vec<_> = entries.iter().filter(|(name, _)| name.starts_with("visio/pages/") || name.starts_with("visio/masters/")).collect();
    assert!(drawn.iter().any(|(name, _)| name == "visio/pages/page1.xml"), "the page's part is looked into");
    for (name, data) in drawn {
        assert!(!holds(data), "{name} holds the words");
    }
    let warnings = saved["warnings"].to_string();
    assert!(warnings.contains("1 word that another program hid, in 1 shape"), "the save says nothing of them: {warnings}");
    assert_eq!(saved["checked"], checked, "the check says of the hidden words what it says of none");
    assert_words(&mut s, 0, "AB CD", &[(3, SECRET)]);
    let mut again = opened(&dir, "b.vsdx");
    assert_words(&mut again, 0, "AB CD", &[(3, SECRET)]);
    assert_eq!(picture(&mut again), picture_of(&drawing(&["AB CD".to_owned()])));
}

#[test]
fn a_text_of_hidden_words_alone_comes_back_from_a_vsdx() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[span("T1", SECRET)]));
    saved_as(&mut s, &dir, "b.vsdx");
    assert_words(&mut opened(&dir, "b.vsdx"), 0, "", &[(0, SECRET)]);
}

/// Another program that changes the shape's text of a `.vsdx` leaves no place for the hidden words: they are not put back, and the open says so.
#[test]
fn a_vsdx_whose_text_another_program_changed_does_not_get_the_words_back_and_says_so() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[around()]));
    saved_as(&mut s, &dir, "b.vsdx");
    let mut changed = 0;
    let mut w = ArchiveWriter::new();
    for (name, mut data) in entries_of(&dir.read("b.vsdx")) {
        if name == "visio/pages/page1.xml" {
            let page = String::from_utf8(data).unwrap();
            changed += page.matches("AB CD").count();
            data = page.replace("AB CD", "AB XD").into_bytes();
        }
        w.add(&name, &data, Method::Deflated).unwrap();
    }
    assert_eq!(changed, 1, "the other program changed the shape's words");
    dir.write("c.vsdx", &w.finish().unwrap());
    let mut again = Session::isolated();
    let answer = run(&mut again, "file.open", json!({ "path": dir.path("c.vsdx") }));
    assert_words(&mut again, 0, "AB XD", &[]);
    let warnings = answer["file"]["warnings"].to_string();
    assert!(warnings.contains("hidden"), "the open says nothing of the words: {warnings}");
}

/// A `.drawio` file has no hidden text and no data of DiaCraft's for text: the words are left out, the save says so, and the drawing keeps them.
#[test]
fn a_save_as_drawio_leaves_the_words_out_and_says_so() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&[around()]));
    let saved = saved_as(&mut s, &dir, "b.drawio");
    assert!(!holds(&dir.read("b.drawio")), "b.drawio holds the words");
    let warnings = saved["warnings"].to_string();
    assert!(warnings.contains("1 word that another program hid, in 1 shape") && warnings.contains("left out"), "{warnings}");
    assert_words(&mut s, 0, "AB CD", &[(3, SECRET)]);
}

/// Words that a drawing has none of are not said.
#[test]
fn a_drawing_with_no_hidden_words_says_nothing_of_them() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 3.0 }));
    let saved = saved_as(&mut s, &dir, "d.vsdx");
    assert!(!saved["warnings"].to_string().contains("hid"), "{saved}");
}
