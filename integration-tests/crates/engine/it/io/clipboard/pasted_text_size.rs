//! A text pasted from another program is as large as its words: the words as they are drawn and the two margins of the block, on paper
//! whatever the drawing scale. The numbers are those of V19 for the bundled faces, letters of 12 points and margins of 4 points. No test reads a real clipboard.

use diacraft_engine::draw::{shape_corners, units_per_inch};
use diacraft_engine::external::Kind;
use diacraft_engine::{ClipboardOffer, Received, Session};
use diacraft_render::Renderer;
use diacraft_text::{Note, ShownText};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, num};
use crate::io::clipboard::external_command::read_of;
use crate::{blank_session, run, share_the_bundled_faces, snapshot};

/// Both margins of a new text block, 4 points each, in inches.
const MARGINS: f64 = 8.0 / 72.0;

/// The height of one line of 12 points, in inches.
const LINE: f64 = 0.2;

fn portrait() -> Session {
    share_the_bundled_faces();
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"page": 1, "width": 8.5, "height": 11.0}));
    s
}

fn pasted_on(s: &mut Session, kind: Kind, bytes: &[u8], params: Value) -> u32 {
    let content = read_of(kind, bytes);
    assert_eq!(s.receive_clipboard(ClipboardOffer::External(&content)).unwrap(), Received::External);
    let answer = run(s, "edit.paste_external", params);
    let ids = answer["ids"].as_array().unwrap_or_else(|| panic!("no ids: {answer}"));
    assert_eq!(ids.len(), 1, "{answer}");
    u32::try_from(ids[0].as_u64().unwrap()).unwrap()
}

fn paste_text(text: &str) -> (Session, u32) {
    let mut s = portrait();
    let id = pasted_on(&mut s, Kind::Text, text.as_bytes(), json!({}));
    (s, id)
}

fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() < 1e-3, "{what}: {got}, want {want}");
}

fn size(s: &Session, id: u32) -> (f64, f64) {
    (num(doc(s), id, "Width"), num(doc(s), id, "Height"))
}

/// The lines the renderer draws of the shape, each with its words and how wide they are without the blanks at their end.
pub(super) fn drawn_lines(s: &Session, id: u32) -> Vec<(String, f64)> {
    let d = doc(s);
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    let text = renderer.shape_text(d, 1, id).expect("the pasted text lays out");
    assert!(!text.laid.notes.iter().any(|note| matches!(note, Note::Truncated { .. } | Note::RunsCut { .. } | Note::LinesCut { .. })));
    let shown = ShownText::new(&text.runs);
    text.laid.lines.iter().map(|line| (shown.of(line.chars.clone()).trim_end().to_owned(), line.width)).collect()
}

fn words_of(s: &Session, id: u32) -> Vec<String> {
    drawn_lines(s, id).into_iter().map(|line| line.0).collect()
}

fn widest_line(s: &Session, id: u32) -> f64 {
    drawn_lines(s, id).into_iter().map(|line| line.1).fold(0.0, f64::max)
}

#[test]
fn narrow_and_wide_letters_take_their_own_widths() {
    let (narrow, iiii) = paste_text("iiii");
    let (wide, wwww) = paste_text("WWWW");
    let (ni, nw) = (size(&narrow, iiii), size(&wide, wwww));
    near("iiii is its letters and the margins", ni.0, widest_line(&narrow, iiii) + MARGINS);
    near("WWWW is its letters and the margins", nw.0, widest_line(&wide, wwww) + MARGINS);
    near("WWWW wider than iiii", nw.0 - ni.0, 0.456);
    near("iiii height", ni.1, 0.311);
    near("WWWW height", nw.1, 0.311);
    assert!(ni.0 < 1.0 && nw.0 < 1.0, "neither is the old inch: {ni:?} {nw:?}");
    assert_eq!(words_of(&narrow, iiii), ["iiii"]);
    assert_eq!(words_of(&wide, wwww), ["WWWW"]);
}

#[test]
fn larger_bold_html_letters_make_a_larger_box() {
    let (plain, plain_id) = paste_text("iiii");
    let html = "<span style=\"font-size:36pt;font-weight:bold\">iiii</span>";
    let mut rich = portrait();
    let rich_id = pasted_on(&mut rich, Kind::Html, html.as_bytes(), json!({}));
    let (p, r) = (size(&plain, plain_id), size(&rich, rich_id));
    near("HTML is its letters and the margins", r.0, widest_line(&rich, rich_id) + MARGINS);
    near("a line of 36 points", r.1, 3.0 * LINE + MARGINS);
    assert!(r.0 > p.0 && r.1 > p.1, "36 pt bold is larger both ways: plain {p:?}, HTML {r:?}");
}

#[test]
fn three_lines_take_the_width_of_the_longest_and_the_height_of_the_stack() {
    let (s, id) = paste_text("ab\nabcdefgh\nabc");
    let (width, height) = size(&s, id);
    let lines = drawn_lines(&s, id);
    assert_eq!(words_of(&s, id), ["ab", "abcdefgh", "abc"]);
    near("as wide as the second line", width, lines[1].1 + MARGINS);
    near("three lines high", height, 0.711);
}

#[test]
fn blanks_at_the_end_of_a_line_take_no_room() {
    let (s, id) = paste_text("abcdefgh\nabc            ");
    let (width, height) = size(&s, id);
    near("as wide as the longer words", width, drawn_lines(&s, id)[0].1 + MARGINS);
    near("two lines high", height, 2.0 * LINE + MARGINS);
}

#[test]
fn a_long_line_breaks_at_the_greatest_width_without_loss() {
    let words = vec!["word"; 80].join(" ");
    assert_eq!(words.chars().count(), 399);
    let (s, id) = paste_text(&words);
    let (width, height) = size(&s, id);
    near("four fifths of the page", width, 6.8);
    near("six lines high", height, 1.311);
    let lines = words_of(&s, id);
    assert_eq!(lines.len(), 6, "{lines:?}");
    assert_eq!(lines.join(" "), words, "no letter is lost");

    let mut wide = portrait();
    run(&mut wide, "page.size", json!({"page": 1, "width": 11.0, "height": 8.5}));
    let id = pasted_on(&mut wide, Kind::Text, words.as_bytes(), json!({}));
    let (width, height) = size(&wide, id);
    near("eight inches on a page 11 in wide", width, 8.0);
    let lines = words_of(&wide, id);
    near("as high as its lines", height, lines.len() as f64 * LINE + MARGINS);
    assert_eq!(lines.join(" "), words, "no letter is lost");
}

#[test]
fn a_box_is_never_narrower_than_one_letter_and_an_empty_line_at_its_end_counts() {
    // A zero width space draws nothing and is no white space.
    let (nothing, id) = paste_text("\u{200B}");
    let (letter, x) = paste_text("x");
    near("one letter wide", size(&nothing, id).0, size(&letter, x).0);
    near("one line high", size(&nothing, id).1, LINE + MARGINS);
    near("a single letter is not widened", size(&letter, x).0, widest_line(&letter, x) + MARGINS);
    let (narrow, i) = paste_text("i");
    near("nor is a narrow one", size(&narrow, i).0, widest_line(&narrow, i) + MARGINS);

    let (s, id) = paste_text("ab\n\n");
    assert_eq!(words_of(&s, id), ["ab", ""]);
    near("the empty line counts", size(&s, id).1, 2.0 * LINE + MARGINS);
}

#[test]
fn chinese_and_an_emoji_are_measured() {
    let (s, id) = paste_text("中文\n😀\n\n");
    let (width, height) = size(&s, id);
    near("width", width, widest_line(&s, id) + MARGINS);
    let lines = words_of(&s, id);
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[0].contains("中文"), "{lines:?}");
    near("as high as its lines", height, 3.0 * LINE + MARGINS);
}

#[test]
fn the_box_keeps_its_middle_and_paste_is_one_undo_step() {
    let mut s = portrait();
    let before = snapshot(&s);
    let id = pasted_on(&mut s, Kind::Text, b"iiii", json!({"x": 5.0, "y": 6.0}));
    near("height", size(&s, id).1, 0.311);
    let corners = shape_corners(doc(&s), 1, id).expect("the box has corners");
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    assert!((middle.0 - 5.0).abs() < 1e-6 && (middle.1 - 6.0).abs() < 1e-6, "middle {middle:?}");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "Paste is one step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo step");
}

#[test]
fn a_drawing_scale_keeps_the_box_size_on_paper() {
    let mut plain = portrait();
    let plain_id = pasted_on(&mut plain, Kind::Text, b"iiii", json!({"x": 4.0, "y": 5.0}));
    let mut scaled = portrait();
    run(&mut scaled, "page.scale", json!({"paper": 1.0, "drawing": 10.0}));
    let scaled_id = pasted_on(&mut scaled, Kind::Text, b"iiii", json!({"x": 4.0, "y": 5.0}));
    let (k_plain, k_scaled) = (units_per_inch(doc(&plain), 1), units_per_inch(doc(&scaled), 1));
    assert_eq!((k_plain, k_scaled), (1.0, 10.0));
    let (p, q) = (size(&plain, plain_id), size(&scaled, scaled_id));
    near("width on paper", q.0 / k_scaled, p.0 / k_plain);
    near("height on paper", q.1 / k_scaled, p.1 / k_plain);
}
