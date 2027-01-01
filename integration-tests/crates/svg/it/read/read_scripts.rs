//! Raised and lowered letters, and the small moves inside a line of text: they stay in one label, as the runs of a line.

use diacraft_doc::{Shape, TextPart};
use diacraft_svg::read::{NoteKind, ReadError, Selection};

use crate::read_support::*;

/// A `text` element of 20 units at 10, 50 of a page 2 by 1 inches with 100 units to the inch.
fn line(body: &str) -> String {
    drawing(2.0, 1.0, &format!("<text x=\"10\" y=\"50\" font-size=\"20\">{body}</text>"))
}

/// The words, the `Pos` and the size in inches of each run of a label.
fn runs(label: &Shape) -> Vec<(String, u8, f64)> {
    let mut at = 0;
    let mut out = Vec::new();
    for part in &label.text.as_ref().expect("a text").parts {
        match part {
            TextPart::Cp(ix) => at = *ix,
            TextPart::Chars(words) => {
                let pos = row_num(&label.sheet, "Character", at, "Pos").unwrap_or(0.0);
                let size = row_num(&label.sheet, "Character", at, "Size").expect("a size");
                out.push((words.to_string(), pos as u8, size));
            }
            _ => {}
        }
    }
    out
}

/// The runs of the one label of a line, which must be one.
fn one_label(s: &Selection, body: &str) -> Vec<(String, u8, f64)> {
    let shapes = top(s);
    assert_eq!(shapes.len(), 1, "one label: {body}");
    assert!(shapes[0].text.is_some(), "a label and no group: {body}");
    runs(shapes[0])
}

/// The words of the labels of a line.
fn labels(body: &str) -> Vec<String> {
    let s = ok(&line(body));
    let shapes = top(&s);
    match shapes.as_slice() {
        [group] if group.text.is_none() => group.children.iter().map(|c| text_of(c)).collect(),
        labels => labels.iter().map(|l| text_of(l)).collect(),
    }
}

#[track_caller]
fn same(got: &[(String, u8, f64)], want: &[(&str, u8, f64)], body: &str) {
    assert_eq!(got.len(), want.len(), "{body}: {got:?}");
    for ((words, pos, size), (w, p, s)) in got.iter().zip(want) {
        assert!(words == w && pos == p && near(*size, *s), "{body}: {got:?}, wanted {want:?}");
    }
}

#[test]
fn small_letters_above_or_below_the_line_are_raised_or_lowered_in_the_same_text() {
    let small = "<tspan font-size=\"13\"";
    let cases: [(String, u8); 9] = [
        (format!("m{small} dy=\"-6\">1</tspan> after"), 1),
        (format!("m{small} dy=\"6\">1</tspan><tspan dy=\"-6\"> after</tspan>"), 2),
        (format!("m{small} style=\"baseline-shift:-32%\">1</tspan> after"), 2),
        (format!("m{small} style=\"baseline-shift:32%\">1</tspan> after"), 1),
        (format!("m{small} style=\"baseline-shift:sub\">1</tspan> after"), 2),
        (format!("m{small} baseline-shift=\"super\">1</tspan> after"), 1),
        (format!("m{small} dy=\"-0.284em\" style=\"baseline-shift:-32.5%\">1</tspan> after"), 2),
        (format!("m{small} dy=\"-0.198em\" style=\"baseline-shift:32.5%\">1</tspan> after"), 1),
        // The mark is the parent's: it is inherited by the spans inside.
        (format!("m<tspan style=\"baseline-shift:sub\">{small}>1</tspan></tspan> after"), 2),
    ];
    for (body, pos) in cases {
        let s = ok(&line(&body));
        let got = one_label(&s, &body);
        same(&got, &[("m", 0, 0.2), ("1", pos, 0.2), (" after", 0, 0.2)], &body);
    }
}

#[test]
fn the_lowered_letters_of_another_program_are_one_text_with_its_way_back() {
    let body = "H<tspan style=\"font-size:0.649882em;baseline-shift:-32.4941%\" dy=\"-0.284em\">2</tspan><tspan dy=\"0.181em\">O</tspan>";
    let s = ok(&line(body));
    let got = one_label(&s, body);
    same(&got, &[("H", 0, 0.2), ("2", 2, 0.2), ("O", 0, 0.2)], body);
    assert!(!s.notes.iter().any(|n| n.kind == NoteKind::Baseline), "nothing is approximated");
}

#[test]
fn what_is_neither_stays_as_it_is_on_the_line() {
    // Small with no move; bold; a small move to the side.
    let body = "m<tspan font-size=\"13\">1</tspan> after";
    let s = ok(&line(body));
    same(&one_label(&s, body), &[("m", 0, 0.2), ("1", 0, 0.13), (" after", 0, 0.2)], body);
    let body = "m<tspan font-weight=\"bold\">bold</tspan> after";
    let s = ok(&line(body));
    same(&one_label(&s, body), &[("m", 0, 0.2), ("bold", 0, 0.2), (" after", 0, 0.2)], body);
    let body = "m<tspan dx=\"5\">five</tspan> after";
    let s = ok(&line(body));
    same(&one_label(&s, body), &[("m five after", 0, 0.2)], body);
    // A full size run that is shifted is on the line, and said to be approximated.
    let body = "m<tspan style=\"baseline-shift:32%\">x</tspan>";
    let s = ok(&line(body));
    same(&one_label(&s, body), &[("mx", 0, 0.2)], body);
    assert!(s.notes.iter().any(|n| n.kind == NoteKind::Baseline), "{:?}", s.notes);
}

#[test]
fn a_move_to_the_side_that_reads_as_a_space_puts_one_in_the_text() {
    // From 0.15 of the size, here 3 units, up to the half.
    let cases = [
        ("m<tspan dx=\"5\">five</tspan>", "m five"),
        ("m<tspan dx=\"3\">three</tspan>", "m three"),
        ("m<tspan dx=\"9.9\">nine</tspan>", "m nine"),
        ("m<tspan dx=\"0.25em\">quarter</tspan>", "m quarter"),
        // One value of a list is read, the first.
        ("m<tspan dx=\"5 5 5\">abc</tspan>", "m abc"),
        // Too little, and backwards.
        ("m<tspan dx=\"2.9\">close</tspan>", "mclose"),
        ("m<tspan dx=\"-5\">back</tspan>", "mback"),
        // A space stands there already, on either side.
        ("m <tspan dx=\"5\">five</tspan>", "m five"),
        ("m<tspan dx=\"5\"> five</tspan>", "m five"),
        // The first letters of a label are only moved.
        ("<tspan dx=\"5\">five</tspan>", "five"),
    ];
    for (body, words) in cases {
        assert_eq!(labels(body), [words], "{body}");
    }
}

#[test]
fn the_space_of_a_move_stands_with_the_letters_on_the_line() {
    // Before a raised run it ends the letters before; after one it begins the letters after.
    let body = "m<tspan dx=\"5\" dy=\"-6\" font-size=\"13\">1</tspan><tspan dx=\"5\" dy=\"6\">after</tspan>";
    let s = ok(&line(body));
    same(&one_label(&s, body), &[("m ", 0, 0.2), ("1", 1, 0.2), (" after", 0, 0.2)], body);
}

#[test]
fn the_space_of_a_move_does_not_move_what_comes_after() {
    // The next label begins where the letters before it end: the move counts there, and the space put for it does not.
    let next = |body: &str| {
        let s = ok(&line(body));
        num(&top(&s)[0].children.get(1).expect("a second label").sheet, "PinX")
    };
    let spaced = next("m<tspan dx=\"5\">five</tspan><tspan dy=\"30\">far</tspan>");
    let moved = next("m<tspan>five</tspan><tspan dy=\"30\" dx=\"5\">far</tspan>");
    assert!(near(spaced, moved), "{spaced} {moved}");
}

#[test]
fn a_new_piece_still_begins_at_a_position_and_at_a_move_that_stays_away() {
    assert_eq!(labels("m<tspan x=\"90\">at 90</tspan> after"), ["m", "at 90 after"]);
    assert_eq!(labels("m<tspan dy=\"30\">far</tspan>"), ["m", "far"]);
    assert_eq!(labels("m<tspan dx=\"11\">far</tspan>"), ["m", "far"]);
    // A run too large to be a raised one.
    assert_eq!(labels("m<tspan font-size=\"18\" dy=\"-6\">x</tspan>"), ["m", "x"]);
    // Letter by letter, each at its own place.
    assert_eq!(labels("<tspan x=\"10\" y=\"50\">a</tspan><tspan x=\"30\" y=\"50\">b</tspan>"), ["a", "b"]);
    // Lines set one below the other are one label.
    assert_eq!(labels("m<tspan x=\"10\" dy=\"1.2em\">next line</tspan> after"), ["m\nnext line after"]);
}

#[test]
fn a_move_of_the_whole_text_moves_the_label_as_before() {
    let at = |attributes: &str| {
        let s = ok(&drawing(2.0, 1.0, &format!("<text x=\"10\" {attributes} font-size=\"20\">label</text>")));
        num(&top(&s)[0].sheet, "PinY")
    };
    assert!((at("y=\"50\" dy=\".35em\"") - at("y=\"57\"")).abs() < 1e-6);
}

#[test]
fn any_shift_and_any_move_are_read_or_refused_in_words() {
    for shift in ["1e9%", "-1e9%", "1e300", "-1e300", "nan", "inf", "infpx", "garbage", "0%", "baseline", "1e9em"] {
        ok(&line(&format!("m<tspan font-size=\"13\" style=\"baseline-shift:{shift}\">1</tspan>")));
    }
    // A move as far as this is past what a drawing may hold.
    let s = crate::read_support::refused(&line("m<tspan font-size=\"13\" dy=\"1e10\">1</tspan>"));
    assert!(matches!(s, ReadError::Malformed { .. }), "{s:?}");
}
