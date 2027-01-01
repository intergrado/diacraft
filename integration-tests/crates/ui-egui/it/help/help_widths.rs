//! The rows of the topics inside the pane: in no language of Help does a line pass its left or its right edge, however long a word or an address is, and none begins with
//! the punctuation or the blank that follows a link, a name or a piece of code.

use diacraft_ui_egui::theme;
use egui::epaint::TextShape;
use egui::{Rect, Shape};
use serde_json::json;

use super::help_pane::{Fake, home, open, packed, rect_of, served, topic};
use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, run_command};

/// A window so high that most topics show whole.
const TALL: [f32; 2] = [1000.0, 6000.0];

/// The texts drawn in `pane`.
fn texts(w: &Window, pane: Rect) -> Vec<TextShape> {
    let mut found = Vec::new();
    let mut waiting: Vec<Shape> = w.output().shapes.iter().map(|clipped| clipped.shape.clone()).collect();
    while let Some(shape) = waiting.pop() {
        match shape {
            Shape::Vec(shapes) => waiting.extend(shapes),
            Shape::Text(text) if pane.contains(text.visual_bounding_rect().center()) => found.push(text),
            _ => {}
        }
    }
    found
}

/// Whether `text` passes the left or the right edge of `pane`.
fn runs_out(text: &TextShape, pane: Rect) -> bool {
    let at = text.visual_bounding_rect();
    at.left() < pane.left() || at.right() > pane.right()
}

/// Whether a row of `text` begins with a blank, or with punctuation that belongs to the word before it. A block of code keeps its own rows, and an address may break
/// before any letter.
fn begins_badly(text: &TextShape) -> bool {
    let galley = &text.galley;
    if galley.job.text.contains(['/', '{']) || galley.job.text.starts_with("$ ") {
        return false;
    }
    let mut before = None;
    galley.rows.iter().enumerate().any(|(n, row)| {
        let row = row.text();
        let mut letters = row.chars();
        let (first, second) = (letters.next(), letters.next());
        // The first row goes on behind the text before it, unless nothing stands there.
        let begins = n > 0 || galley.job.sections.first().is_some_and(|section| section.leading_space == 0.0);
        let after_a_blank = before.is_some_and(char::is_whitespace);
        // Three dots are the name of a button.
        let ends_a_word =
            |c: char| matches!(c, ',' | ';' | ':' | '.' | '!' | '?' | ')' | '\u{201d}') && second.is_none_or(|c| c != '.' && !c.is_alphanumeric());
        before = row.chars().last().or(before);
        begins && first.is_some_and(|c| c.is_whitespace() || (ends_a_word(c) && !after_a_blank))
    })
}

/// The rows of the texts drawn in `pane`, with where each one stands.
fn painted_rows(w: &Window, pane: Rect) -> Vec<(Rect, String)> {
    let mut rows = Vec::new();
    for text in texts(w, pane) {
        for placed in &text.galley.rows {
            let rect = placed.rect_without_leading_space().translate(text.pos.to_vec2());
            let words = placed.text();
            if !words.trim().is_empty() {
                rows.push((rect, words));
            }
        }
    }
    rows
}

/// Whether two rows share a line.
fn on_one_line(a: Rect, b: Rect) -> bool {
    let top = a.top().max(b.top());
    let bottom = a.bottom().min(b.bottom());
    bottom - top > 0.5 * a.height().min(b.height())
}

/// Whether a row ends with an opening mark or the no-break blank after it.
fn ends_with_an_opening_mark(words: &str) -> bool {
    let words = words.trim_end_matches(['\u{a0}', '\u{202f}']);
    matches!(words.chars().next_back(), Some('(' | '[' | '{' | '«' | '“' | '‘' | '„' | '‚' | '¿' | '¡' | '「' | '『' | '（' | '【' | '《'))
}

/// Whether a row holds only opening marks, with the no-break blanks that may follow them.
fn only_opening_marks(words: &str) -> bool {
    let mut has_mark = false;
    for letter in words.chars() {
        if matches!(letter, '\u{a0}' | '\u{202f}') {
            continue;
        }
        if !matches!(letter, '(' | '[' | '{' | '«' | '“' | '‘' | '„' | '‚' | '¿' | '¡' | '「' | '『' | '（' | '【' | '《') {
            return false;
        }
        has_mark = true;
    }
    has_mark
}

/// The width of `words` in the font of a link.
fn link_text_width(w: &Window, words: &str) -> f32 {
    let font = theme::font(theme::size::LABEL);
    w.ctx.fonts_mut(|fonts| words.chars().map(|letter| fonts.glyph_width(&font, letter)).sum())
}

/// Opens every topic in the language `code`. The topics of stencils draw hundreds of shapes and share their few words: one stands for them.
fn every_row_is_good(code: &str) {
    let mut w = edit_window(TALL);
    run_command(&mut w, "window.displayLanguage", json!({"code": code}));
    let mut out = Vec::new();
    for id in diacraft_help::embedded().ids().into_iter().filter(|id| !id.starts_with("stencils-") || *id == "stencils-general") {
        open(&mut w, json!({"topic": id}));
        let pane = rect_of(&w, "pane.help");
        for text in texts(&w, pane) {
            let said: String = text.galley.job.text.chars().take(60).collect();
            if runs_out(&text, pane) {
                out.push(format!("{id}, past the edge: {said}"));
            }
            if begins_badly(&text) {
                out.push(format!("{id}, a row that begins with the end of a word: {said}"));
            }
        }
    }
    assert!(out.is_empty(), "{code}: {} faults: {out:#?}", out.len());
}

#[test]
fn the_rows_of_every_topic_are_good_in_english() {
    every_row_is_good("en");
}

#[test]
fn the_rows_of_every_topic_are_good_in_german() {
    every_row_is_good("de");
}

#[test]
fn the_rows_of_every_topic_are_good_in_spanish() {
    every_row_is_good("es");
}

#[test]
fn the_rows_of_every_topic_are_good_in_french() {
    every_row_is_good("fr");
}

#[test]
fn the_rows_of_every_topic_are_good_in_portuguese() {
    every_row_is_good("pt-br");
}

#[test]
fn a_link_after_an_opening_mark_goes_on_in_its_row_where_it_fits() {
    let mut w = edit_window([1000.0, 1400.0]);
    open(&mut w, json!({"topic": "help-from-programs"}));
    let pane = rect_of(&w, "pane.help");
    let rows = painted_rows(&w, pane);
    let link = rows.iter().find(|(_, words)| words.contains("Run DiaCraft")).expect("the row of the link ‘Run DiaCraft’");
    let bracket = rows
        .iter()
        .filter(|(_, words)| only_opening_marks(words))
        .find(|(rect, _)| on_one_line(*rect, link.0) && rect.right() <= link.0.left() + 1.0)
        .expect("the bracket before ‘Run DiaCraft’");
    let line = rows.iter().find(|(_, words)| words.trim_end().ends_with("command line")).expect("the row of ‘command line’");
    assert!(on_one_line(line.0, bracket.0), "‘command line’ at {:?} and the bracket at {:?} are not on one line", line, bracket);
    let mut faults = Vec::new();
    for id in diacraft_help::embedded().ids().into_iter().filter(|id| !id.starts_with("stencils-") || *id == "stencils-general") {
        open(&mut w, json!({"topic": id}));
        let pane = rect_of(&w, "pane.help");
        let (text_left, text_right) = (pane.left() + 10.0, pane.right() - 20.0);
        let rows = painted_rows(&w, pane);
        for (bracket, words) in &rows {
            if !only_opening_marks(words) || bracket.left() > text_left + 2.0 {
                continue;
            }
            let Some(above) = rows
                .iter()
                .filter(|(rect, _)| {
                    (rect.left() - bracket.left()).abs() <= 1.0 && rect.bottom() <= bracket.top() + 0.5 && bracket.top() - rect.bottom() <= 5.0
                })
                .max_by(|a, b| a.0.bottom().total_cmp(&b.0.bottom()))
            else {
                continue;
            };
            let line_right = rows
                .iter()
                .filter(|(rect, _)| on_one_line(*rect, above.0) && rect.left() >= text_left - 2.0)
                .map(|(rect, _)| rect.right())
                .fold(f32::MIN, f32::max);
            let Some(link) = rows
                .iter()
                .filter(|(rect, words)| on_one_line(*rect, *bracket) && rect.left() >= bracket.right() - 1.0 && !words.trim().is_empty())
                .min_by(|a, b| a.0.left().total_cmp(&b.0.left()))
            else {
                continue;
            };
            let word = link.1.split_whitespace().next().unwrap_or_default();
            let needed = bracket.width() + link_text_width(&w, word);
            let room = text_right - line_right;
            if room > needed + 2.0 {
                faults.push(format!(
                    "{id}: {:?} begins a row at {:?}, with {room:.1} points free after {:?} at {:?}, and {needed:.1} needed for it and {word:?}",
                    words, bracket, above.1, above.0
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{} links after an opening mark begin a row that had room: {faults:#?}", faults.len());
}

#[test]
fn a_narrow_pane_keeps_an_opening_mark_with_the_link_after_it() {
    let mut body = String::new();
    for n in 0..8 {
        for _ in 0..=n {
            body.push_str("mot ");
        }
        body.push_str("([ticket](topic:two)).\n\n");
    }
    let fake = Fake::serving(packed(&[home(), topic("one", "One", "", &body), topic("two", "Two", "", "Two.\n")]));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"topic": "one"}));
    let mut faults = Vec::new();
    for width in [410.0, 430.0, 450.0, 470.0, 490.0] {
        w.set_size(egui::vec2(width, 6000.0));
        w.rest();
        let pane = rect_of(&w, "pane.help");
        let rows = painted_rows(&w, pane);
        for row in &rows {
            // The places of texts are whole pixels, so the next one may begin up to a pixel before this one ends.
            let right = rows.iter().any(|other| other.0.left() >= row.0.right() - 1.0 && on_one_line(row.0, other.0));
            if ends_with_an_opening_mark(&row.1) && !right {
                faults.push(format!("{width}: {:?} at {:?}", row.1, row.0));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
