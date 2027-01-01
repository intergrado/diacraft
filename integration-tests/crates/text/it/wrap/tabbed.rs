//! Where the lines of a text with tabs end: a tab goes with the word behind it, so a line may end before a tab and never straight after one. The vectors are the
//! measured table, in a face of the widths of Arial at 12 point (`n` 0.093 inch wide) with a stop every 0.5 inch.

use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_text::{BlockFormat, CharFormat, Laid, ParaFormat, TabStop, lay_out};

use crate::{cf, close, db, left, line_text, run};

/// Twelve points, in inches.
const SIZE: f64 = 1.0 / 6.0;

fn arial_widths() -> FontDb {
    db(&[SynthFont::new("Arial12").ascii(556).advance(' ', 278).advance('-', 333).advance('\u{00A0}', 278).chars("漢", 1000)])
}

fn lay(text: &str, lang: &str, stops: &[(f64, u8)], width: f64) -> Laid {
    let c = CharFormat { size: SIZE, complex_size: SIZE, lang: lang.to_owned(), ..cf("Arial12", 0.0) };
    let tabs = stops.iter().map(|(position, alignment)| TabStop { position: *position, alignment: *alignment }).collect();
    let para = ParaFormat { tabs, ..left() };
    let block = BlockFormat { vertical_align: 0, height: Some(3.0), default_tab_stop: 0.5, ..BlockFormat::default() };
    lay_out(&[run(text, &c, &para)], &block, Some(width + 1e-6), &arial_widths())
}

fn texts(text: &str, laid: &Laid) -> Vec<String> {
    laid.lines.iter().map(|l| line_text(text, l).trim_end_matches(' ').to_owned()).collect()
}

#[test]
fn the_rows_of_the_measured_table_of_tabs() {
    let cases: [(&str, f64, &[&str]); 22] = [
        ("nnnn\tnnnn", 0.59, &["nnnn", "\t", "nnnn"]),
        ("nnnn\tnnnn", 0.69, &["nnnn", "\tnn", "nn"]),
        ("nnnn\tnnnn", 0.77, &["nnnn", "\tnn", "nn"]),
        ("nn nn\tnnnn", 0.49, &["nn nn", "\t", "nnnn"]),
        ("nn nn\tnnnn", 0.64, &["nn nn", "\tn", "nnn"]),
        ("nn nn\tnnnn", 0.79, &["nn nn", "\tnnn", "n"]),
        ("nnnn\tnn nn", 0.64, &["nnnn", "\tn", "n nn"]),
        ("nn\tnn\tnn\tnn", 1.09, &["nn\tnn", "\tnn", "\tnn"]),
        ("nnnn\t\tnnnn", 1.09, &["nnnn\t", "\tnnnn"]),
        ("nnnn\t nnnn", 0.49, &["nnnn", "\t", " nnnn"]),
        ("nnnn-\tnnnn", 0.64, &["nnnn-", "\tn", "nnn"]),
        ("nnnn\tnnnnnnnnnnnn", 0.69, &["nnnn", "\tnn", "nnnnnnn", "nnn"]),
        ("nnnn\tnnnnnnnnnnnn", 0.89, &["nnnn", "\tnnnn", "nnnnnnnn"]),
        ("nnnn\tnnnnnnnnnnnn", 1.19, &["nnnn", "\tnnnnnnn", "nnnnn"]),
        ("nnnn\tnnnn", 0.49, &["nnnn", "\t", "nnnn"]),
        ("nnnn\tnn nn", 0.74, &["nnnn\tnn", "nn"]),
        ("nnnnnn\tnn", 0.79, &["nnnnnn", "\tnn"]),
        ("nnnn\t\tnnnn", 0.49, &["nnnn", "\t", "\t", "nnnn"]),
        ("nnnn\t\tnnnn", 0.79, &["nnnn\t", "\tnnn", "n"]),
        ("nnnn\t nnnn", 0.64, &["nnnn\t", "nnnn"]),
        ("\tnnnn", 0.49, &["\t", "nnnn"]),
        ("\tnnnn", 0.69, &["\tnn", "nn"]),
    ];
    for (text, width, expected) in cases {
        assert_eq!(texts(text, &lay(text, "en-US", &[], width)), expected, "{text:?} in {width}");
    }
}

#[test]
fn a_stop_past_the_right_edge_is_not_used_whatever_its_kind() {
    let text = "nn\tnnnn nn";
    for kind in 0..4u8 {
        let laid = lay(text, "en-US", &[(0.8, kind)], 0.64);
        assert_eq!(texts(text, &laid), ["nn", "\tn", "nnn nn"], "kind {kind}");
        // The letter behind the tab stands at the default stop.
        let x = laid.lines[1].runs.iter().flat_map(|r| r.glyphs.iter()).map(|g| g.x).next();
        close(x.unwrap_or(0.0), 0.5);
    }
    for kind in [2u8, 3] {
        assert_eq!(texts(text, &lay(text, "en-US", &[(0.8, kind)], 0.49)), ["nn", "\t", "nnnn", "nn"], "kind {kind}");
    }
}

#[test]
fn a_centred_stop_moves_its_text_left_rather_than_past_the_right_edge() {
    let text = "nn\tnnnn nn";
    let laid = lay(text, "en-US", &[(0.8, 1)], 0.89);
    assert_eq!(texts(text, &laid), [text]);
    let end = laid.lines[0].runs.iter().flat_map(|r| r.glyphs.iter()).map(|g| g.x + g.advance).fold(0.0, f64::max);
    // The right edge is the width given, its millionth of slack with it.
    close(end, 0.89 + 1e-6);
}

#[test]
fn text_behind_a_stop_that_moves_it_left_and_has_no_room_beside_the_words_takes_the_next_line() {
    // 0.6 inch of words on each side of the tab in a width of 0.89: there is no room for the second half beside the first, though its first word has one.
    let text = "nnnn nn\tnn nnnn";
    for kind in [1u8, 2, 3] {
        assert_eq!(texts(text, &lay(text, "en-US", &[(0.8, kind)], 0.89)), ["nnnn nn", "\tnn nnnn"], "kind {kind}");
    }
}

#[test]
fn between_ideographs_under_japanese_the_tab_goes_with_the_one_behind_it() {
    // Ideographs of 1/6 inch: two, the tab to 0.5, and one more make 0.667 inch.
    let text = "漢漢\t漢漢";
    assert_eq!(texts(text, &lay(text, "ja-JP", &[], 0.70)), ["漢漢\t漢", "漢"]);
    assert_eq!(texts(text, &lay(text, "en-US", &[], 0.70)), ["漢漢", "\t漢", "漢"]);
}

#[test]
fn no_line_ends_between_a_no_break_space_and_a_tab() {
    let text = "nnnn\u{00A0}\tnnnn";
    assert_eq!(texts(text, &lay(text, "en-US", &[], 0.69)), ["nnnn\u{00A0}\tnn", "nn"]);
}

#[test]
fn a_thai_run_ends_a_line_behind_a_space_before_a_tab_and_never_straight_after_the_tab() {
    // A Thai run keeps Unicode's places: none before a tab but behind a space, and none behind the tab.
    let text = "nnnn\tnnnn";
    assert_eq!(texts(text, &lay(text, "th-TH", &[], 0.69)), ["nnnn\tnn", "nn"]);
    let text = "nnnn \tnnnn";
    assert_eq!(texts(text, &lay(text, "th-TH", &[], 0.69)), ["nnnn", "\tnn", "nn"]);
}
