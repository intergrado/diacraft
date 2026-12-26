//! The handwriting face of a window with a host for its files (`hand-drawn.md`), as the web build runs: asked for only when a drawing needs it, once in a session, and the
//! text drawn in its own face until it has come. A window with no host (the desktop) carries the face.
//!
//! The program of a test carries the handwriting face, so what a window with a host draws in is read once it has asked: the faces without it until it has come.

use std::sync::Arc;

use diacraft_engine::measure::measure_fonts_now;
use diacraft_fonts::FontDb;
use diacraft_proof::{Load, Sources};
use diacraft_render::Renderer;
use diacraft_ui_egui::{Asset, Bytes, DiacraftApp, Fetch};
use egui::{Key, Modifiers, pos2, vec2};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window_with, key};
use crate::host::assets::Fake;
use crate::support::{Rest, Window, click, drag};

pub(super) const SIZE: [f32; 2] = [1280.0, 900.0];
const UNLOADED: &str = "The handwriting typeface could not be loaded, so handwritten labels show in their own typeface.";

/// The letters of the first line of the open editor on the screen, as the renderer lays the editor's drawing out.
struct Letters {
    /// Where the first letter starts.
    left: f32,
    /// Where each letter ends, with the number of characters up to there.
    ends: Vec<(usize, f32)>,
}

impl Letters {
    fn right(&self) -> f32 {
        self.ends.iter().map(|(_, x)| *x).fold(self.left, f32::max)
    }
}

/// A window on a new drawing that fetches its files from `host`.
pub(super) fn hosted(host: &Arc<Fake>) -> Window {
    let host = Arc::clone(host);
    edit_window_with(SIZE, move |app: DiacraftApp| app.with_asset_host(host))
}

pub(super) fn run(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap();
    w.rest();
    answer
}

pub(super) fn number(value: &Value) -> u32 {
    u32::try_from(value["id"].as_u64().unwrap()).unwrap()
}

pub(super) fn on_view(w: &mut Window) -> u32 {
    w.state_mut().current_page().unwrap()
}

/// A label 3 inches by 1 on the page on view, with its lower left at (`x`, `y`): a shape with no fill and no line, so that the letters of `text` are all the picture inks. → its `ID`.
pub(super) fn labelled(w: &mut Window, x: f64, y: f64, text: &str) -> u32 {
    let page = on_view(w);
    let id = number(&run(w, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[x, y], [x + 3.0, y + 1.0]]})));
    run(w, "shape.set_text", json!({"id": id, "page": page, "text": text}));
    run(w, "shape.format", json!({"ids": [id], "page": page, "fill": "none", "line": "none"}));
    id
}

/// Sets cells of the text of shape `id`, which may be a member of a group.
pub(super) fn set_text(w: &mut Window, id: u32, cells: Value) {
    let mut params = cells;
    params["ids"] = json!([id]);
    params["page"] = json!(on_view(w));
    run(w, "text.format", params);
}

fn select(w: &mut Window, ids: &[u32]) {
    w.state_mut().select(ids);
    w.rest();
}

pub(super) fn handwritten(w: &mut Window) {
    run(w, "page.handwriting", json!({"on": true, "scope": "all"}));
}

/// The host's answer for the face, and the frames that take it.
pub(super) fn answer(w: &mut Window, host: &Fake, fetch: Fetch) {
    host.answer(Asset::Handwriting, fetch);
    w.step();
    w.rest();
}

pub(super) fn the_face() -> Fetch {
    Fetch::Ready(Bytes::Static(diacraft_fonts::carried_handwriting_face().expect("a desktop build carries the face")))
}

/// Whether the faces the window has given the drawing hold the handwriting one. `None` while it draws in the faces it started with.
fn drawn_with_the_face() -> Option<bool> {
    measure_fonts_now().map(|db| db.handwriting().is_some())
}

pub(super) fn asked(host: &Fake) -> bool {
    host.wanted(Asset::Handwriting) > 0
}

/// The revision of the drawing and the number of steps to undo.
fn history(w: &Window) -> (u64, usize) {
    let session = w.state().session();
    (session.revision(), session.history().map_or(0, |history| history.undo_len()))
}

/// How many pixels of the page's picture are inked: the same words in another face ink another number.
fn lit(w: &Window) -> usize {
    w.state().canvas_report().picture.expect("a picture of the page").lit
}

pub(super) fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// Nothing is fetched for a plain page; a handwritten one asks, shows its own face until the file has come and the hand's after, with no change to the drawing.
#[test]
fn a_handwritten_page_asks_for_the_face_and_shows_its_own_until_it_has_come() {
    let host = Arc::new(Fake::default());
    let mut w = hosted(&host);
    labelled(&mut w, 2.0, 5.0, "Handwritten label");
    assert!(!asked(&host), "a plain page asks for nothing");
    handwritten(&mut w);
    assert!(asked(&host), "the handwritten page asks for the face");
    assert_eq!(drawn_with_the_face(), Some(false), "the text stands in its own face while the face is on its way");
    let (before, own) = (history(&w), lit(&w));
    answer(&mut w, &host, the_face());
    assert_eq!(drawn_with_the_face(), Some(true), "the face has joined the drawing's faces");
    assert_ne!(lit(&w), own, "the label is drawn again, by hand");
    assert_eq!(history(&w), before, "the face coming changes nothing in the drawing and is no undo step");
    assert_eq!(host.taken(Asset::Handwriting), 1, "the host is told its copy is no longer wanted");
    assert_eq!(w.state().notice(), None);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_face_that_cannot_be_had_is_said_once_and_each_text_keeps_its_own() {
    let mut oversized = diacraft_fonts::carried_handwriting_face().expect("a desktop build carries the face").to_vec();
    oversized.resize(2 << 20, 0);
    let cases = [
        ("not fetched", Fetch::Failed("the typeface could not be fetched (the server answered 404)".to_owned())),
        ("no typeface", Fetch::Ready(Bytes::Static(b"<!DOCTYPE html>"))),
        ("two mebibytes", Fetch::Ready(Bytes::Shared(Arc::from(oversized)))),
        ("another family", Fetch::Ready(Bytes::Static(diacraft_fonts::carried_dejavu_sans(false)))),
    ];
    for (case, answered) in cases {
        let host = Arc::new(Fake::default());
        let mut w = hosted(&host);
        labelled(&mut w, 2.0, 5.0, "Handwritten label");
        handwritten(&mut w);
        assert!(asked(&host), "{case}: asked");
        let own = lit(&w);
        answer(&mut w, &host, answered);
        assert_eq!(w.state().notice(), Some(UNLOADED), "{case}");
        assert_eq!(drawn_with_the_face(), Some(false), "{case}: no face has joined");
        assert_eq!(lit(&w), own, "{case}: the text stands in its own face");
        let wanted = host.wanted(Asset::Handwriting);
        w.advance(std::time::Duration::from_secs(120));
        w.rest();
        labelled(&mut w, 2.0, 3.0, "Another label");
        assert_eq!(host.wanted(Asset::Handwriting), wanted, "{case}: not asked for again in this session");
        assert_ne!(w.state().notice(), Some(UNLOADED), "{case}: and not said again");
        assert_eq!(w.state().ui_panics(), 0, "{case}");
    }
}

#[test]
fn a_drawing_that_needs_no_handwriting_asks_for_no_face() {
    let host = Arc::new(Fake::default());
    let mut w = hosted(&host);
    labelled(&mut w, 2.0, 5.0, "Plain label");
    run(&mut w, "page.add", json!({}));
    labelled(&mut w, 2.0, 5.0, "Another label");
    run(&mut w, "page.handwriting", json!({"on": false, "scope": "all"}));
    assert!(!asked(&host));
    assert_eq!(drawn_with_the_face(), None, "the window draws in the faces it started with");
}

#[test]
fn two_handwritten_pages_ask_for_the_face_once_in_a_session() {
    let host = Arc::new(Fake::default());
    let mut w = hosted(&host);
    let first = on_view(&mut w);
    labelled(&mut w, 2.0, 5.0, "One");
    handwritten(&mut w);
    assert!(asked(&host));
    answer(&mut w, &host, the_face());
    let wanted = host.wanted(Asset::Handwriting);
    run(&mut w, "page.add", json!({}));
    labelled(&mut w, 2.0, 5.0, "Two");
    run(&mut w, "page.select", json!({"id": first}));
    assert_eq!(host.wanted(Asset::Handwriting), wanted, "the face is here: it is not asked for again");
    assert_eq!(host.taken(Asset::Handwriting), 1, "and is taken once");
    assert_eq!(drawn_with_the_face(), Some(true));
}

#[test]
fn a_handwritten_background_asks_for_the_face_for_the_page_over_it() {
    let host = Arc::new(Fake::default());
    let mut w = hosted(&host);
    let front = on_view(&mut w);
    let back = number(&run(&mut w, "page.add", json!({"background": true})));
    run(&mut w, "page.select", json!({"id": front}));
    run(&mut w, "page.background", json!({"page": front, "background": back}));
    assert!(!asked(&host), "neither page is handwritten yet");
    run(&mut w, "page.handwriting", json!({"on": true, "page": back}));
    assert_eq!(on_view(&mut w), front);
    assert!(asked(&host), "the background under the page on view is handwritten");
}

/// A text that is drawn in the face because of the font it names needs it on a page that is not handwritten: the face's name, or a hand face of a scene that it
/// stands in for, on a shape of the page or a member of a group.
#[test]
fn a_label_drawn_in_the_face_by_its_font_asks_for_it() {
    for (font, grouped) in [("Caveat", false), ("caveat", true), ("Virgil", false)] {
        let host = Arc::new(Fake::default());
        let mut w = hosted(&host);
        let first = labelled(&mut w, 2.0, 5.0, "First label");
        let second = labelled(&mut w, 2.0, 3.0, "Second label");
        if grouped {
            run(&mut w, "shape.group", json!({"ids": [first, second]}));
        }
        assert!(!asked(&host), "{font}: nothing needs the face yet");
        set_text(&mut w, second, json!({"font": font}));
        assert!(asked(&host), "{font}, grouped {grouped}");
    }
}

/// The Font box lists the face before its file is here; picked on a plain page, it is asked for, and the label takes it when it has come.
#[test]
fn the_font_box_lists_the_face_before_it_is_here_and_a_label_takes_it_when_it_comes() {
    let host = Arc::new(Fake::default());
    let mut w = hosted(&host);
    let id = labelled(&mut w, 2.0, 5.0, "Handwritten label");
    select(&mut w, &[id]);
    hit(&mut w, "ribbon.Home.Font");
    assert!(w.state().element("font.item.Caveat").is_some(), "listed before the file is here");
    assert!(!asked(&host), "a list of names asks for nothing");
    hit(&mut w, "font.item.Caveat");
    assert!(asked(&host), "the pick asks for the face");
    assert_eq!(drawn_with_the_face(), Some(false));
    let (before, own) = (history(&w), lit(&w));
    answer(&mut w, &host, the_face());
    assert_ne!(lit(&w), own, "the label takes the face");
    assert_eq!(history(&w), before);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Picked with nothing selected, the name is what the shapes drawn next take: no label is drawn in it yet, and the face is asked for at once.
#[test]
fn the_face_picked_with_nothing_selected_is_asked_for_at_once() {
    let host = Arc::new(Fake::default());
    let mut w = hosted(&host);
    labelled(&mut w, 2.0, 5.0, "Plain label");
    select(&mut w, &[]);
    hit(&mut w, "ribbon.Home.Font");
    hit(&mut w, "font.item.Caveat");
    assert!(asked(&host));
}

/// Registers a dictionary of two words, for the whole process (nextest runs each test in its own).
fn dictionary() {
    let tag = diacraft_engine::doc::lang::parse("en-US").unwrap();
    Sources::new(Load::Now).register(&tag, b"SET UTF-8\n", b"2\nthe\ncat\n").unwrap();
}

fn letters(w: &Window, fonts: &Arc<FontDb>) -> Letters {
    let (doc, shape) = w.state().edited_text_drawing().expect("the editor is drawn");
    let page = doc.pages.get(0).expect("a page").id;
    let text = Renderer::with_shared_fonts(Arc::clone(fonts)).shape_text(&doc, page, shape).expect("the text laid out");
    let line = text.laid.lines.first().expect("a line");
    let [a, b, c, d, e, f] = text.to_paper.as_coeffs();
    let screen = |x: f64| {
        let at = (a * x + c * line.baseline + e, b * x + d * line.baseline + f);
        w.state().screen_point_at(at).expect("the page is drawn").x
    };
    let ends = line.runs.iter().flat_map(|run| &run.glyphs).map(|glyph| (glyph.chars.end, screen(glyph.x + glyph.advance))).collect();
    Letters { left: screen(line.x), ends }
}

/// The caret before the first letter and after each one, and the wavy lines under the words, stand where the letters drawn in `fonts` are.
fn follows_the_letters(w: &Window, fonts: &Arc<FontDb>, text: &str) {
    let letters = letters(w, fonts);
    let (left, right) = (letters.left, letters.right());
    let caret = |at: usize| w.state().edited_text_caret_rect(at).expect("the text is laid out").center().x;
    assert!((caret(0) - left).abs() < 2.0, "the first caret is at {}, the letters start at {left}", caret(0));
    assert!(letters.ends.iter().any(|(after, _)| *after == text.chars().count()), "the letters reach the end of the text");
    for (after, end) in &letters.ends {
        assert!((caret(*after) - end).abs() < 2.0, "the caret after {after} characters is at {}, the letter ends at {end}", caret(*after));
    }
    let marks = w.state().edited_text_marks();
    assert!(!marks.is_empty(), "the words are misspelled");
    let from = marks.iter().map(|(_, rect)| rect.left()).fold(f32::INFINITY, f32::min);
    let to = marks.iter().map(|(_, rect)| rect.right()).fold(f32::NEG_INFINITY, f32::max);
    assert!((from - left).abs() < 2.0 && (to - right).abs() < 2.0, "the wavy lines run from {from} to {to}, the letters from {left} to {right}");
}

/// A drag over the first four letters drawn in `fonts` selects those four.
fn selects_the_letters(w: &mut Window, fonts: &Arc<FontDb>) {
    let letters = letters(w, fonts);
    let fourth = letters.ends.iter().find(|(after, _)| *after == 4).expect("the end of the fourth letter").1;
    let y = w.state().edited_text_caret_rect(0).expect("the text is laid out").center().y;
    drag(w, pos2(letters.left, y), vec2(fourth - letters.left, 0.0));
    w.rest();
    assert_eq!(w.state().edited_text_selection(), Some((0, 4)), "the drag selects the letters it went over");
}

/// A label of 8 points on a handwritten page, its text open for editing.
fn typed_by_hand(w: &mut Window, text: &str) {
    let id = labelled(w, 2.0, 5.0, text);
    set_text(w, id, json!({"size": 8}));
    handwritten(w);
    select(w, &[id]);
    key(w, Key::F2, Modifiers::NONE);
    assert!(w.state().edited_text().is_some(), "the text box is open");
}

#[test]
fn the_editor_of_a_handwritten_label_follows_the_letters_of_the_hand() {
    dictionary();
    let mut w = edit_window_with(SIZE, |app| app);
    typed_by_hand(&mut w, "Tehh caat");
    let (hand, own) = (Arc::new(FontDb::bundled()), Arc::new(FontDb::bundled_without_handwriting()));
    let width = |fonts: &Arc<FontDb>| {
        let letters = letters(&w, fonts);
        letters.right() - letters.left
    };
    assert!((width(&hand) - width(&own)).abs() > 4.0, "the two faces set the words to lengths that can be told apart");
    follows_the_letters(&w, &hand, "Tehh caat");
    selects_the_letters(&mut w, &hand);
}

#[test]
fn the_open_editor_takes_the_face_when_it_comes_and_follows_its_letters() {
    dictionary();
    let host = Arc::new(Fake::default());
    let mut w = hosted(&host);
    typed_by_hand(&mut w, "Tehh caat");
    follows_the_letters(&w, &Arc::new(FontDb::bundled_without_handwriting()), "Tehh caat");
    answer(&mut w, &host, the_face());
    assert!(w.state().edited_text().is_some(), "the edit goes on");
    let fonts = measure_fonts_now().expect("the drawing's faces");
    assert!(fonts.handwriting().is_some());
    follows_the_letters(&w, &fonts, "Tehh caat");
    selects_the_letters(&mut w, &fonts);
}
