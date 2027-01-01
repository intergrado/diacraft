use diacraft_doc::{Document, Owner, splitmix64};
use diacraft_engine::Session;
use diacraft_engine::draw::{MAX_TEXT_EDITS, RangeFormat, TextEdit, apply_text_edits};
use diacraft_engine::formatting::{Case, Position, Rgb, TextFormat, TextPaint, look_of_range};
use diacraft_engine::theme::{ThemePick, ThemeSlot};
use serde_json::json;

use super::*;
use crate::edit::typing::text::storable;

/// The page and shape of [`striped`].
const PAGE: u32 = 1;
const SHAPE: u32 = 1;

/// Numbers that look random and are the same on every run.
pub(super) struct Dice(pub(super) u64);

impl Dice {
    /// A number from 0 to `most`.
    pub(super) fn up_to(&mut self, most: usize) -> usize {
        self.0 = self.0.wrapping_add(1);
        usize::try_from(splitmix64(self.0) % (u64::try_from(most).unwrap() + 1)).unwrap()
    }

    /// At most `most` letters of `alphabet`.
    pub(super) fn word(&mut self, alphabet: &str, most: usize) -> String {
        let letters: Vec<char> = alphabet.chars().collect();
        (0..self.up_to(most)).map(|_| letters[self.up_to(letters.len() - 1)]).collect()
    }
}

fn kept(from: usize, count: usize) -> Piece {
    Piece { first: Letter::Kept(from), count, format: None }
}

/// Letters typed, whichever they are: [`made_of`] says no numbers.
fn new(count: usize) -> Piece {
    Piece { first: Letter::New(0), count, format: None }
}

/// The first two letters typed, in a format.
fn formatted(format: TextFormat) -> Piece {
    Piece { format: Some(Arc::new(format)), ..new(2) }
}

/// What the text is made of, without the numbers of the letters typed: the ones that stand together in one format are one piece.
fn made_of(typed: &Typed) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for piece in &typed.pieces {
        let piece = if piece.is_typed() { Piece { first: Letter::New(0), ..piece.clone() } } else { piece.clone() };
        match out.last_mut() {
            Some(last) if last.is_typed() && piece.is_typed() && last.format == piece.format => last.count += piece.count,
            _ => out.push(piece),
        }
    }
    out
}

fn bold() -> TextFormat {
    TextFormat { bold: Some(true), ..TextFormat::default() }
}

fn edit(start: usize, end: usize, text: &str) -> TextEdit {
    TextEdit { start, end, text: text.to_owned() }
}

/// `original` after each text of `steps`, with where the cursor stands then.
fn after(original: &str, steps: &[(&str, Option<usize>)]) -> Typed {
    let mut typed = Typed::of(original);
    for (now, caret) in steps {
        typed.follow(now, *caret);
    }
    typed
}

/// The edits of the text on the letters it opened on.
fn edits(typed: &Typed) -> Vec<TextEdit> {
    typed.changes().on(&typed.original).0.into_owned()
}

/// `original` with `edits` put in from the last to the first, as the engine does it. The ranges must stand in order and apart.
fn put_in(original: &str, edits: &[TextEdit]) -> String {
    let mut letters: Vec<char> = original.chars().collect();
    for pair in edits.windows(2) {
        assert!(
            pair[0].end <= pair[1].start && !(pair[0].start == pair[0].end && pair[1].start == pair[1].end && pair[0].end == pair[1].start),
            "{edits:?}"
        );
    }
    for TextEdit { start, end, text } in edits.iter().rev() {
        drop(letters.splice(*start..*end, text.chars()));
    }
    letters.into_iter().collect()
}

/// The pieces make up the text, and the letters that stayed stand in their order and once.
fn holds_together(typed: &Typed) {
    let letters: Vec<char> = typed.original.chars().collect();
    let now: Vec<char> = typed.now.chars().collect();
    let (mut at, mut behind) = (0, 0);
    for piece in &typed.pieces {
        assert!(piece.count > 0, "{:?}", typed.pieces);
        if let Letter::Kept(from) = piece.first {
            assert!(from >= behind, "{:?}", typed.pieces);
            assert_eq!(letters[from..from + piece.count], now[at..at + piece.count], "{:?}", typed.pieces);
            behind = from + piece.count;
        }
        at += piece.count;
    }
    assert_eq!(at, now.len(), "{:?}", typed.pieces);
}

/// One change of `text` as a person makes it: a stretch taken out and a word of `alphabet` in its place. → the text after it, and the cursor.
pub(super) fn changed(dice: &mut Dice, text: &str, alphabet: &str) -> (String, usize) {
    let mut letters: Vec<char> = text.chars().collect();
    let start = dice.up_to(letters.len());
    let end = if dice.up_to(1) == 0 { start } else { start + dice.up_to(letters.len() - start) };
    let word = dice.word(alphabet, 3);
    drop(letters.splice(start..end, word.chars()));
    (letters.into_iter().collect(), start + word.chars().count())
}

// ---- one range -----------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_changed_range_leaves_the_common_prefix_and_suffix_alone() {
    assert_eq!(changed_range("abcd", "abcd"), None);
    // One letter changed: the range is that letter.
    assert_eq!(changed_range("abcd", "abce"), Some((3, 4, "e".to_owned())));
    assert_eq!(changed_range("abcd", "aXcd"), Some((1, 2, "X".to_owned())));
    // Characters added and taken away, at the ends and in the middle.
    assert_eq!(changed_range("abcd", "abcde"), Some((4, 4, "e".to_owned())));
    assert_eq!(changed_range("abcd", "Xabcd"), Some((0, 0, "X".to_owned())));
    assert_eq!(changed_range("abcd", "ad"), Some((1, 3, String::new())));
    assert_eq!(changed_range("abcd", ""), Some((0, 4, String::new())));
    assert_eq!(changed_range("", "hi"), Some((0, 0, "hi".to_owned())));
    // The prefix and the suffix never overlap: one more of a repeated letter is one insertion.
    assert_eq!(changed_range("aa", "aaa"), Some((2, 2, "a".to_owned())));
    assert_eq!(changed_range("aaa", "aa"), Some((2, 3, String::new())));
    assert_eq!(changed_range("abab", "ababab"), Some((4, 4, "ab".to_owned())));
    // Characters are counted as characters, not bytes.
    assert_eq!(changed_range("h\u{e9}llo \u{1f600}!", "hello \u{1f600}!"), Some((1, 2, "e".to_owned())));
    assert_eq!(changed_range("\u{1f600}", "\u{1f601}"), Some((0, 1, "\u{1f601}".to_owned())));
}

#[test]
fn applying_the_range_to_the_old_characters_gives_the_new_ones() {
    let cases = [("abcd", "abce"), ("", "x"), ("xyz", ""), ("aXa", "aa"), ("one two", "one  two"), ("caf\u{e9}", "cafe\u{301}!"), ("aaaa", "aa")];
    for (old, new) in cases {
        let (start, end, text) = changed_range(old, new).unwrap();
        let chars: Vec<char> = old.chars().collect();
        let rebuilt: String = chars[..start].iter().collect::<String>() + &text + &chars[end..].iter().collect::<String>();
        assert_eq!(rebuilt, new, "{old:?} to {new:?} by {start}..{end} {text:?}");
    }
}

// ---- where the letters go -------------------------------------------------------------------------------------------------------------------

#[test]
fn a_letter_among_letters_like_it_goes_where_the_cursor_says() {
    assert_eq!(made_of(&after("aaaa", &[("aaaaa", Some(1))])), [new(1), kept(0, 4)]);
    assert_eq!(made_of(&after("aaaa", &[("aaaaa", Some(3))])), [kept(0, 2), new(1), kept(2, 2)]);
    assert_eq!(made_of(&after("aaaa", &[("aaa", Some(0))])), [kept(1, 3)], "the first letter taken out");
    assert_eq!(made_of(&after("aaaa", &[("aaa", Some(2))])), [kept(0, 2), kept(3, 1)]);
    // Where no cursor is known, or it is none of the places, it is the last of them.
    for caret in [None, Some(0), Some(9)] {
        assert_eq!(made_of(&after("aaaa", &[("aaaaa", caret)])), [kept(0, 4), new(1)], "{caret:?}");
    }
}

/// A cursor that has gone on to the end within the frame of the letter does not make the text up to there a new one.
#[test]
fn a_cursor_that_has_moved_away_takes_no_letter_that_stayed_with_it() {
    assert_eq!(made_of(&after("big bold", &[("abig bold", Some(9))])), [new(1), kept(0, 8)]);
    assert_eq!(made_of(&after("big bold", &[("ig bold", Some(7))])), [kept(1, 7)]);
}

#[test]
fn each_changed_place_is_an_edit_of_its_own() {
    let typed = after("big bold words", &[("So big bold words", Some(3)), ("So big bold words!", Some(18)), ("So big bold !", Some(12))]);
    assert_eq!(made_of(&typed), [new(3), kept(0, 9), new(1)]);
    assert_eq!(edits(&typed), [edit(0, 0, "So "), edit(9, 14, "!")]);
    // A letter typed again where it stood is that letter, and a text that is the old one again has no change.
    let typed = after("big bold", &[("big bol", Some(7)), ("big bold", Some(8)), ("xbig bold", Some(1))]);
    assert_eq!(edits(&typed), [edit(0, 0, "x")]);
    assert_eq!(edits(&after("aab", &[("ab", Some(0)), ("aab", Some(2))])), []);
}

/// The box is laid out before its cursor is known: the letters are then put where the cursor says, and the window hears whether that is elsewhere.
#[test]
fn the_cursor_puts_the_last_change_right_and_says_whether_it_did() {
    let mut typed = Typed::of("aaaa");
    typed.step("aaaaa", false);
    assert_eq!(edits(&typed), [edit(4, 4, "a")]);
    assert!(typed.settle(Some(1)), "it stands elsewhere");
    assert_eq!(edits(&typed), [edit(0, 0, "a")]);
    assert!(!typed.settle(Some(5)), "a cursor that moves later changes nothing");
    typed.step("aaaaab", false);
    assert!(!typed.settle(Some(6)), "it stood right");
    // Two changes before the cursor is known: each is a change of its own.
    let mut typed = Typed::of("one two");
    typed.step("xone two", false);
    typed.step("xone twoy", false);
    typed.settle(Some(9));
    assert_eq!(edits(&typed), [edit(0, 0, "x"), edit(7, 7, "y")]);
}

/// Whatever is typed, taken out and pasted: the edits put into the old text give the text of the box, and the letters that stayed stand in their order.
#[test]
fn the_edits_of_any_changes_put_into_the_old_text_give_the_text_of_the_box() {
    let mut dice = Dice(31);
    for case in 0..4_000 {
        // Few letters, so that many places look alike, and now and then one that a file cannot hold.
        let alphabet = if case % 3 == 0 { "ab\u{1b}" } else { "ab" };
        let mut typed = Typed::of(&dice.word(alphabet, 9));
        for _ in 0..dice.up_to(6) {
            let (now, caret) = changed(&mut dice, &typed.now, alphabet);
            let known = [Some(caret), None, Some(dice.up_to(now.chars().count()))][dice.up_to(5).saturating_sub(3)];
            typed.follow(&now, known);
            holds_together(&typed);
            let edits = edits(&typed);
            assert_eq!(put_in(&typed.original, &edits), storable(&now), "case {case}: {:?} {edits:?}", typed.pieces);
            assert_eq!(typed.changes().text(), storable(&now));
        }
    }
}

/// One change with the cursor known is that change, whatever letters stand around it.
#[test]
fn letters_put_in_or_taken_out_at_the_cursor_are_those_letters() {
    let mut dice = Dice(77);
    for _ in 0..4_000 {
        let text = dice.word("ab", 8);
        let count = text.chars().count();
        let start = dice.up_to(count);
        let word = if dice.up_to(1) == 0 { dice.word("ab", 3) } else { String::new() };
        let end = if word.is_empty() { start + dice.up_to(count - start) } else { start };
        let typed = after(&text, &[(put_in(&text, &[edit(start, end, &word)]).as_str(), Some(start + word.len()))]);
        let mut expected = Vec::new();
        for piece in [kept(0, start), new(word.len()), kept(end, count - end)] {
            add(&mut expected, piece);
        }
        assert_eq!(made_of(&typed), expected, "{text:?}: {start}..{end} by {word:?}");
    }
}

/// A drawing with a shape that says `text`, each of its letters bold that `bold` says so of.
fn striped(text: &str, bold: &[bool]) -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": PAGE, "x": 3.0, "y": 3.0})).unwrap();
    s.execute("shape.set_text", &json!({"id": SHAPE, "page": PAGE, "text": text})).unwrap();
    for (at, _) in bold.iter().enumerate().filter(|(_, bold)| **bold) {
        s.execute("text.format", &json!({"ids": [SHAPE], "page": PAGE, "start": at, "end": at + 1, "bold": true})).unwrap();
    }
    s
}

fn is_bold(doc: &Document, at: usize) -> bool {
    look_of_range(doc, PAGE, &[SHAPE], at, at + 1).unwrap().look.bold
}

/// Every letter that stayed is in the format it was in, whatever was typed round it.
#[test]
fn every_letter_that_stayed_keeps_its_run() {
    let mut dice = Dice(5);
    for _ in 0..60 {
        let text = format!("a{}", dice.word("ab", 8));
        let bold: Vec<bool> = text.chars().map(|_| dice.up_to(1) == 1).collect();
        let mut doc = striped(&text, &bold).document().unwrap().clone();
        let mut typed = Typed::of(&text);
        for _ in 0..4 {
            let (now, caret) = changed(&mut dice, &typed.now, "ab");
            typed.follow(&now, Some(caret));
        }
        apply_text_edits(&mut doc, PAGE, SHAPE, &edits(&typed), &[]).unwrap();
        let mut at = 0;
        for piece in &typed.pieces {
            if let Letter::Kept(from) = piece.first {
                for letter in 0..piece.count {
                    assert_eq!(is_bold(&doc, at + letter), bold[from + letter], "{text:?} {bold:?} to {:?}: {:?}", typed.now, typed.pieces);
                }
            }
            at += piece.count;
        }
    }
}

// ---- the formats ---------------------------------------------------------------------------------------------------------------------------

/// The text `ab`, `cd` typed in bold, and `ef`.
fn two_bold_letters() -> Typed {
    let mut typed = after("abef", &[("abcdef", Some(4))]);
    typed.pieces = vec![kept(0, 2), formatted(bold()), kept(2, 2)];
    typed.refresh();
    typed
}

/// The formats of the text: the range of each, and whether it is bold.
fn formats(typed: &Typed) -> Vec<(usize, usize, Option<bool>)> {
    typed.changes().formats().iter().map(|range| (range.start, range.end, range.format.bold)).collect()
}

#[test]
fn letters_take_the_format_of_the_typed_letters_they_replace_or_follow() {
    assert_eq!(formats(&two_bold_letters()), [(2, 4, Some(true))]);
    for (now, caret, expected, why) in [
        ("abcdxef", 5, vec![(2, 5, Some(true))], "behind them"),
        ("abcxdef", 4, vec![(2, 5, Some(true))], "between them"),
        ("abxcdef", 3, vec![(3, 5, Some(true))], "before them, behind a letter of the shape"),
        ("abxef", 3, vec![(2, 3, Some(true))], "in their place"),
        ("abcxf", 4, vec![(2, 4, Some(true))], "in place of the second of them and a letter behind"),
        ("axef", 2, vec![], "in place of a letter of the shape and of them"),
        ("abef", 2, vec![], "and none is left of them"),
    ] {
        let mut typed = two_bold_letters();
        typed.follow(now, Some(caret));
        assert_eq!(formats(&typed), expected, "{why}: {:?}", typed.pieces);
        holds_together(&typed);
    }
}

/// A letter typed in a format where the same letter stood is another than the one that stood there.
#[test]
fn a_letter_typed_again_in_a_format_is_sent() {
    let mut typed = after("abc", &[("ac", Some(1)), ("abc", Some(2))]);
    assert_eq!(edits(&typed), []);
    typed.pieces = vec![kept(0, 1), formatted(bold()).part(0, 1), kept(2, 1)];
    typed.refresh();
    assert_eq!((edits(&typed), formats(&typed)), (vec![edit(1, 2, "b")], vec![(1, 2, Some(true))]));
}

/// The format `text.format` reads from `params`.
fn asked(params: serde_json::Value) -> TextFormat {
    diacraft_engine::cmd::parse_text_format(&params).unwrap()
}

/// A kind of line given over another takes its place, so that a box never asks both kinds of one line, which `text.box` refuses.
#[test]
fn a_kind_of_line_given_to_letters_takes_the_place_of_the_other_kind() {
    let lines = |typed: &Typed| typed.changes().formats_param().unwrap()[0].clone();
    let mut typed = two_bold_letters();
    typed.format_letters(2, 4, &asked(json!({"double_underline": true, "double_strike": true})));
    typed.format_letters(2, 4, &asked(json!({"underline": true, "strike": false})));
    let sent = lines(&typed);
    assert_eq!((&sent["underline"], sent.get("double_underline")), (&json!(true), None), "{sent}");
    assert_eq!((&sent["double_strike"], sent.get("strike")), (&json!(true), None), "taking the single line leaves the double one: {sent}");
    typed.format_letters(2, 4, &asked(json!({"double_strike": false})));
    let sent = lines(&typed);
    assert_eq!((&sent["strike"], &sent["double_strike"]), (&json!(false), &json!(false)), "{sent}");
    // A format of all the text takes a kind the letters were given of the same line away from them.
    typed.format_all(json!({"double_underline": true}).as_object().unwrap().clone());
    let sent = lines(&typed);
    assert_eq!((sent.get("underline"), sent.get("double_underline")), (None, None), "{sent}");
}

/// The four line settings of the first letter of a box made with the formats `typed` holds.
fn box_lines(typed: &Typed) -> (bool, bool, bool, bool) {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let changes = typed.changes();
    let (doc, id) = session.preview_text_box(PAGE, (3.0, 4.0), (None, None), "a", false, (changes.formats(), changes.box_formats())).unwrap();
    let look = look_of_range(&doc, PAGE, &[id], 0, 1).unwrap().look;
    (look.underline, look.double_underline, look.strike, look.double_strike)
}

/// Gives all the text of a box not yet made the key `key` of a format with the value `value`.
fn give_all(typed: &mut Typed, key: &str, value: bool) {
    let format: serde_json::Map<String, serde_json::Value> = serde_json::Map::from_iter([(key.to_owned(), json!(value))]);
    assert!(typed.format_all(format));
}

/// A box whose line is turned off has neither kind left on, including the kind given before the last.
#[test]
fn a_line_taken_away_leaves_neither_kind_on() {
    for (single, double) in [("underline", "double_underline"), ("strike", "double_strike")] {
        let mut typed = Typed::of("");
        give_all(&mut typed, single, true);
        give_all(&mut typed, double, true);
        give_all(&mut typed, double, false);
        assert_eq!(box_lines(&typed), (false, false, false, false), "{single}/{double}: {:?}", typed.box_formats);
    }
}

/// A box that loses its double line takes away the line the letters were given of their own too.
#[test]
fn a_box_losing_its_double_line_takes_a_letters_own_line_away_too() {
    for (single, double) in [("underline", "double_underline"), ("strike", "double_strike")] {
        let mut typed = after("", &[("ab", Some(2))]);
        give_all(&mut typed, double, true);
        let format: serde_json::Map<String, serde_json::Value> = serde_json::Map::from_iter([(single.to_owned(), json!(true))]);
        typed.format_letters(0, 1, &asked(serde_json::Value::Object(format)));
        give_all(&mut typed, double, false);
        assert_eq!(
            box_lines(&typed),
            (false, false, false, false),
            "{single}/{double}: {:?} {:?}",
            typed.box_formats,
            typed.changes().formats_param()
        );
    }
}

/// Every format of letters, as a program would ask for it.
fn every_format() -> Vec<TextFormat> {
    let none = TextFormat::default;
    let accent = ThemePick { slot: ThemeSlot::Accent(2), tint: 40 };
    let mut all = vec![
        TextFormat { font: Some("Arial".to_owned()), ..none() },
        TextFormat { size: Some(17.5), ..none() },
        bold(),
        TextFormat { italic: Some(true), ..none() },
        TextFormat { underline: Some(true), ..none() },
        TextFormat { strike: Some(true), ..none() },
        asked(json!({"double_underline": true})),
        asked(json!({"double_strike": true})),
        TextFormat { transparency: Some(25.0), ..none() },
        TextFormat { scale: Some(150.0), ..none() },
        TextFormat { spacing: Some(-1.5), ..none() },
        TextFormat { bold: Some(false), size: Some(9.0), ..none() },
    ];
    all.extend(
        [TextPaint::Colour(Rgb(1, 171, 239)), TextPaint::Theme(accent), TextPaint::Default].map(|color| TextFormat { color: Some(color), ..none() }),
    );
    all.extend([Case::Normal, Case::AllCaps, Case::InitialCaps, Case::SmallCaps].map(|case| TextFormat { case: Some(case), ..none() }));
    all.extend([Position::Normal, Position::Superscript, Position::Subscript].map(|position| TextFormat { position: Some(position), ..none() }));
    all
}

/// The command, given the parameters, makes the shape that the picture was drawn from.
#[test]
fn the_command_reads_each_format_as_the_picture_has_it() {
    for format in every_format() {
        let mut session = striped("abef", &[true, false, true, false]);
        let mut typed = after("abef", &[("abcdef", Some(4)), ("abcdef!", Some(7))]);
        typed.pieces = vec![kept(0, 2), formatted(format.clone()), kept(2, 2), new(1)];
        typed.refresh();
        let mut picture = session.document().unwrap().clone();
        let (edits, formats) = typed.changes().on("abef");
        assert_eq!((edits.len(), formats), (2, [RangeFormat { start: 2, end: 4, format: format.clone() }].as_slice()));
        apply_text_edits(&mut picture, PAGE, SHAPE, &edits, formats).unwrap();
        let mut params = typed.changes().params("abef").unwrap();
        params.insert("id".to_owned(), json!(SHAPE));
        session.execute("shape.set_text", &params.into()).unwrap_or_else(|e| panic!("{format:?}: {e}"));
        let shape = |doc: &Document| doc.shape(&doc.find_shape(Owner::Page(PAGE), SHAPE).unwrap()).unwrap().clone();
        assert_eq!(shape(session.document().unwrap()), shape(&picture), "{format:?}");
    }
}

// ---- what is sent --------------------------------------------------------------------------------------------------------------------------

#[test]
fn one_place_goes_as_a_range_and_more_as_a_list() {
    let params = |typed: &Typed| typed.changes().params("abef").map(serde_json::Value::from);
    assert_eq!(params(&after("abef", &[("abxef", Some(3))])), Some(json!({"start": 2, "end": 2, "text": "x"})));
    let both = after("abef", &[("xabef", Some(1)), ("xabe", Some(4))]);
    let list = json!([{"start": 0, "end": 0, "text": "x"}, {"start": 3, "end": 4, "text": ""}]);
    assert_eq!(params(&both), Some(json!({"edits": list})));
    let list = json!({"edits": [{"start": 2, "end": 2, "text": "cd"}], "formats": [{"start": 2, "end": 4, "bold": true}]});
    assert_eq!(params(&two_bold_letters()), Some(list));
    assert_eq!(params(&Typed::of("abef")), None);
}

/// A program has changed the letters of the shape while the box was open: the ranges count letters that are no longer there.
#[test]
fn a_shape_whose_letters_are_others_now_takes_the_one_range_without_formats() {
    let typed = two_bold_letters();
    let (edits, formats) = typed.changes().on("abXef");
    assert_eq!((edits.into_owned(), formats.len()), (vec![edit(2, 3, "cd")], 0));
}

#[test]
fn past_the_most_places_all_from_the_first_to_the_last_is_one() {
    let original = "ab".repeat(MAX_TEXT_EDITS + 44);
    let mut typed = Typed::of(&original);
    for place in 0..MAX_TEXT_EDITS + 1 {
        // An `x` behind each `a`, from the second on.
        let at = 3 * place + 3;
        let now: String = typed.now.chars().take(at).chain(['x']).chain(typed.now.chars().skip(at)).collect();
        typed.follow(&now, Some(at + 1));
        let edits = edits(&typed);
        assert_eq!(put_in(&original, &edits), now);
        assert_eq!(edits.len(), if place < MAX_TEXT_EDITS { place + 1 } else { 1 });
    }
    let last = edits(&typed);
    assert_eq!((last[0].start, last[0].end), (3, 2 * MAX_TEXT_EDITS + 3), "no letter before the first place or behind the last");
}

#[test]
fn past_the_most_formats_the_letters_go_without_them() {
    let count = MAX_TEXT_EDITS + 1;
    let mut typed = after("", &[("x".repeat(count).as_str(), Some(count))]);
    let sized = |n: usize| formatted(TextFormat { size: Some(8.0 + n as f64), ..TextFormat::default() }).part(0, 1);
    typed.pieces = (0..count).map(sized).collect();
    typed.refresh();
    assert_eq!((edits(&typed), formats(&typed)), (vec![edit(0, 0, &"x".repeat(count))], vec![]));
}

#[test]
fn what_a_file_cannot_hold_is_no_change_of_its_own() {
    assert_eq!(edits(&after("ab", &[("a\u{1b}b", Some(2))])), []);
    assert_eq!(edits(&after("ab", &[("a\u{1b}x\u{7}b", Some(4))])), [edit(1, 1, "x")]);
    // A letter of the shape itself that no command takes goes with the first text that is sent.
    assert_eq!(edits(&Typed::of("a\u{85}b")), [edit(1, 2, "")]);
}

// ---- the box's own Undo --------------------------------------------------------------------------------------------------------------------

#[test]
fn an_older_text_the_box_brings_back_is_made_of_what_it_was() {
    let texts = ["aaaa", "aaaaa", "aaaaaa", "aaaaaab"];
    let mut typed = after(texts[0], &[(texts[1], Some(1)), (texts[2], Some(6)), (texts[3], Some(7))]);
    let last = made_of(&typed);
    assert_eq!(last, [new(1), kept(0, 4), new(2)]);
    for (now, pieces) in [(texts[1], vec![new(1), kept(0, 4)]), (texts[0], vec![kept(0, 4)]), (texts[3], last)] {
        typed.step(now, true);
        assert!(!typed.settle(Some(0)), "the cursor places nothing that is known");
        assert_eq!(made_of(&typed), pieces, "{now:?}");
    }
}

/// The box keeps a hundred texts, and so are kept what they were made of; the text it opened on is known however long the edit is, and another is followed as any change.
#[test]
fn the_text_the_box_opened_on_is_known_after_any_number_of_changes() {
    let mut typed = Typed::of("aa");
    typed.follow("aaa", Some(1));
    for count in 1..=2 * MOST_SEEN {
        typed.follow(&format!("aaa{}", "x".repeat(count)), Some(3 + count));
    }
    assert_eq!(typed.seen.len(), MOST_SEEN);
    typed.step("aaa", true);
    typed.settle(Some(3));
    assert_eq!(made_of(&typed), [new(1), kept(0, 2)], "a change like any other");
    typed.step("aa", true);
    typed.settle(Some(0));
    assert_eq!(made_of(&typed), [kept(0, 2)]);
}

// ---- what a key costs ----------------------------------------------------------------------------------------------------------------------

/// The letters looked at for one key, at each end of a text of 100,000: a few for each letter, and no more for many places changed.
#[test]
fn a_key_looks_at_each_letter_a_few_times() {
    let count = 100_000;
    let text = "ab".repeat(count / 2);
    let mut typed = Typed::of(&text);
    let mut now = text;
    for (at, letter) in [(0, 'a'), (50_001, 'b'), (now.len() + 2, 'a')] {
        now.insert(at, letter);
        crate::work::reset();
        typed.follow(&now, Some(at + 1));
        let seen = crate::work::work().typed_letters_seen;
        assert!((1..=6 * (now.len() + 2)).contains(&seen), "{seen} looks for a letter at {at}");
        crate::work::reset();
        typed.follow(&now, Some(at + 1));
        assert_eq!(crate::work::work().typed_letters_seen, 0, "nothing was typed");
    }
    assert_eq!(edits(&typed).len(), 3);
}
