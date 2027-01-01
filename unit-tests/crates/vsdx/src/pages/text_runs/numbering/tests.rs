//! The marks of a text with the numbers of its runs.

use std::sync::Arc;

use diacraft_doc::{RawNode, TextPart, is_indentation};

use super::super::each_kind::EachKind;
use super::super::kind::Kind;
use super::{MOST_RUNS, Numbering, numbering};

/// The parts that `text` says: `c1 `, `p0 ` and `t2 ` are marks, `#` a field, `~` a thing of an `.odg` that draws nothing, and everything else is words.
fn parts(text: &str) -> Vec<TextPart> {
    let mut out = Vec::new();
    for piece in text.split('|').filter(|piece| !piece.is_empty()) {
        let number = || piece.get(1..).and_then(|digits| digits.parse().ok());
        out.push(match (piece.chars().next(), number()) {
            (Some('c'), Some(ix)) => TextPart::Cp(ix),
            (Some('p'), Some(ix)) => TextPart::Pp(ix),
            (Some('t'), Some(ix)) => TextPart::Tp(ix),
            (Some('#'), _) => TextPart::Fld { ix: 0, text: Arc::from("3") },
            (Some('~'), _) => TextPart::OdfRaw(Box::new(RawNode::Text(Arc::from("a bookmark")))),
            _ => TextPart::Chars(Arc::from(piece)),
        });
    }
    out
}

fn said(parts: &[TextPart]) -> String {
    let one = |part: &TextPart| match part {
        TextPart::Cp(ix) => format!("c{ix}"),
        TextPart::Pp(ix) => format!("p{ix}"),
        TextPart::Tp(ix) => format!("t{ix}"),
        TextPart::Fld { .. } => "#".to_owned(),
        TextPart::OdfRaw(_) => "~".to_owned(),
        TextPart::Chars(chars) => chars.to_string(),
        _ => "?".to_owned(),
    };
    parts.iter().map(one).collect::<Vec<_>>().join("|")
}

fn none() -> EachKind<bool> {
    EachKind::default()
}

/// The text `given` numbered, and the rows that its runs of letters stood on.
fn numbered(given: &str) -> Option<(String, Vec<u32>)> {
    let Numbering { runs, parts } = numbering(&parts(given), none(), none())?;
    Some((said(&parts), runs.get(Kind::Letters).clone().unwrap_or_default()))
}

fn some(text: &str, runs: &[u32]) -> Option<(String, Vec<u32>)> {
    Some((text.to_owned(), runs.to_vec()))
}

#[test]
fn a_text_in_order_is_left_alone() {
    for text in ["", "ab", "c0|ab", "c0|ab|c1|cd|c2|ef", "p0|t0|c0|ab|c1|cd|p1|ef", "c0", "#", "c0|ab|c1"] {
        assert_eq!(numbered(text), None, "{text}");
    }
}

#[test]
fn each_run_has_the_next_number() {
    assert_eq!(numbered("c0|ab|c1|cde|c0|fghi"), some("c0|ab|c1|cde|c2|fghi", &[0, 1, 0]));
    assert_eq!(numbered("c1|ab|c0|cd"), some("c0|ab|c1|cd", &[1, 0]));
    assert_eq!(numbered("c0|ab|c7|cd"), some("c0|ab|c1|cd", &[0, 7]));
    assert_eq!(numbered("c5|ab"), some("c0|ab", &[5]));
}

#[test]
fn words_before_the_first_mark_stand_on_row_0() {
    assert_eq!(numbered("ab|c1|cd"), some("c0|ab|c1|cd", &[0, 1]));
    assert_eq!(numbered("#|c1|cd"), some("c0|#|c1|cd", &[0, 1]), "a field is a word too");
    assert_eq!(numbered("ab|c0|cd"), some("abcd", &[]), "one run on row 0, which says nothing");
}

#[test]
fn a_first_row_that_says_something_needs_its_mark() {
    let says = EachKind::of(|kind| kind == Kind::Paragraphs);
    let numbered = numbering(&parts("ab"), says, none()).expect("the first paragraph has a format");
    assert_eq!(said(&numbered.parts), "p0|ab");
    assert_eq!(numbered.runs.get(Kind::Paragraphs).as_deref(), Some([0].as_slice()));
    assert_eq!(numbered.runs.get(Kind::Letters), &None);
    assert_eq!(numbering(&[], says, none()), None, "a text of no words needs none");
}

#[test]
fn of_marks_at_one_place_the_last_counts() {
    assert_eq!(numbered("c0|c1|ab|c2|c1|cd|c0|ef"), some("c0|abcd|c1|ef", &[1, 0]));
    assert_eq!(numbered("c1|p0|c2|ab"), some("c0|p0|ab", &[2]));
}

#[test]
fn a_mark_at_the_end_is_a_run_of_its_own() {
    assert_eq!(numbered("c0|ab|c1|cd|c0"), some("c0|ab|c1|cd|c2", &[0, 1, 0]));
    assert_eq!(numbered("c0|ab|c1|cd|c1"), some("c0|ab|c1|cd", &[0, 1]), "one for the row in force goes");
}

#[test]
fn the_kinds_are_numbered_beside_each_other() {
    let numbered = numbering(&parts("p0|c0|ab|c1|cd|p1|c0|ef|p0|gh"), none(), none()).expect("both are out of order");
    assert_eq!(said(&numbered.parts), "c0|p0|ab|c1|cd|p1|c2|ef|p2|gh");
    assert_eq!(numbered.runs.get(Kind::Letters).as_deref(), Some([0, 1, 0].as_slice()));
    assert_eq!(numbered.runs.get(Kind::Paragraphs).as_deref(), Some([0, 1, 0].as_slice()));
    assert_eq!(numbered.runs.get(Kind::Tabs), &None, "a text with no mark of tabs has none");
}

/// The file has no bookmark, and the text that is read from it has it again: a blank after one and the line end after that blank are then a stretch of their own.
#[test]
fn a_blank_and_a_line_end_behind_a_bookmark_keep_the_mark_between_them() {
    assert_eq!(numbered("one|~| |c0|\n|c1|two"), some("c0|one|~| |c1|\n|c2|two", &[0, 0, 1]));
    assert_eq!(numbered("one| |c0|\n|c1|two"), some("c0|one \n|c1|two", &[0, 1]), "with a word before it the blank is none of a file's indentation");
    assert_eq!(numbered("one| |~|c0|\n|c1|two"), some("c0|one |~|\n|c1|two", &[0, 1]), "the bookmark keeps the two apart");
}

#[test]
fn the_marks_of_a_kind_that_stays_are_kept() {
    let stays = EachKind::of(|kind| kind == Kind::Letters);
    let numbered = numbering(&parts("c1|p1|ab|c0|p0|cd"), none(), stays).expect("the paragraphs are out of order");
    assert_eq!(said(&numbered.parts), "c1|p0|ab|c0|p1|cd");
    assert_eq!(numbered.runs.get(Kind::Letters), &None);
    assert_eq!(numbering(&parts("c1|ab|c0|cd"), none(), stays), None);
}

/// A program may take characters that are only blanks and a line end between two marks for indentation, so a line end beside a blank keeps its mark when their runs become one.
#[test]
fn a_line_end_among_blanks_keeps_its_mark() {
    assert_eq!(numbered("c0|one|c1| |c1|\n|c0|two"), some("c0|one|c1| |c2|\n|c3|two", &[0, 1, 1, 0]));
    assert_eq!(numbered("c0|one|c1| |c1|two|c0|x"), some("c0|one|c1| two|c2|x", &[0, 1, 0]), "a blank before a word");
    assert_eq!(numbered("c0|one|c1|\n|c1|two|c0|x"), some("c0|one|c1|\ntwo|c2|x", &[0, 1, 0]), "a line end before a word");
}

/// Every text of up to seven pieces reads the same characters after the numbering, and its marks are in order.
#[test]
fn every_short_text_keeps_its_characters_and_the_row_of_each() {
    const PIECES: [&str; 8] = ["c0", "c1", "p1", "a", " ", "\n", " \n", "#"];
    let mut texts = vec![String::new()];
    let mut from = 0;
    for _ in 0..5 {
        let to = texts.len();
        for at in from..to {
            for piece in PIECES {
                let longer = format!("{}|{piece}", texts[at]);
                texts.push(longer);
            }
        }
        from = to;
    }
    for text in texts {
        let given = parts(&text);
        let Some(done) = numbering(&given, none(), none()) else { continue };
        for kind in [Kind::Letters, Kind::Paragraphs] {
            let marks: Vec<u32> = done.parts.iter().filter_map(Kind::of_mark).filter(|(of, _)| *of == kind).map(|(_, ix)| ix).collect();
            let count = u32::try_from(marks.len()).unwrap_or(u32::MAX);
            assert!(marks.iter().copied().eq(0..count), "{text:?}: {marks:?}");
        }
        assert_eq!(on_rows(&done.parts, Some(&done)), on_rows(&given, None), "{text:?} was numbered {:?}", said(&done.parts));
        assert_eq!(numbering(&done.parts, none(), none()), None, "{text:?}: a numbered text needs nothing more");
    }
}

/// The characters of a text that draw something, each with the rows of letters and paragraphs that it stood on before the text was `numbered`. A stretch between two marks that is indentation draws nothing.
fn on_rows(parts: &[TextPart], numbered: Option<&Numbering>) -> Vec<(char, u32, u32)> {
    let stood = |kind: Kind, ix: u32| {
        let runs = numbered.and_then(|numbered| numbered.runs.get(kind).as_deref()).filter(|runs| !runs.is_empty());
        runs.map_or(ix, |runs| runs[ix as usize])
    };
    let (mut letters, mut paragraphs) = (0, 0);
    let mut out = Vec::new();
    let mut stretch = String::new();
    let mut end = |stretch: &mut String, letters: u32, paragraphs: u32, field: bool| {
        if !is_indentation(stretch) {
            out.extend(stretch.chars().map(|letter| (letter, letters, paragraphs)));
        }
        stretch.clear();
        if field {
            out.push(('#', letters, paragraphs));
        }
    };
    for part in parts {
        if let TextPart::Chars(chars) = part {
            stretch.push_str(chars);
            continue;
        }
        end(&mut stretch, letters, paragraphs, matches!(part, TextPart::Fld { .. }));
        match part {
            TextPart::Cp(ix) => letters = stood(Kind::Letters, *ix),
            TextPart::Pp(ix) => paragraphs = stood(Kind::Paragraphs, *ix),
            _ => {}
        }
    }
    end(&mut stretch, letters, paragraphs, false);
    out
}

#[test]
fn a_kind_of_more_runs_than_a_mark_can_number_stays() {
    let mut given = Vec::new();
    for run in 0..=u32::try_from(MOST_RUNS).unwrap_or(u32::MAX) {
        given.push(TextPart::Cp(run % 2));
        given.push(TextPart::Chars(Arc::from("a")));
    }
    assert_eq!(numbering(&given, none(), none()), None);
    given.truncate(2 * MOST_RUNS);
    let done = numbering(&given, none(), none()).expect("as many as a mark can number");
    assert_eq!(done.runs.get(Kind::Letters).as_ref().map(Vec::len), Some(MOST_RUNS));
}
