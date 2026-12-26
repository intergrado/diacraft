//! The rows of the topics inside the pane: in no language of Help does a line pass its left or its right edge, however long a word or an address is, and none begins with
//! the punctuation or the blank that follows a link, a name or a piece of code.

use egui::epaint::TextShape;
use egui::{Rect, Shape};
use serde_json::json;

use super::help_pane::{open, rect_of};
use crate::edit::text::editing::edit_window;
use crate::support::{Window, run_command};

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
