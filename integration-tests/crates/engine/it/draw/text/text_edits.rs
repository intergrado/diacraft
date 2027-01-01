//! Several ranges of a text replaced by one command, and formats given to the new letters in the same step (`shape.set_text` with `edits` and `formats`,
//! `text.box` with `formats`; holds for each range).

use std::sync::Arc;

use diacraft_doc::{Document, Owner, SectionKey, TextPart};
use diacraft_engine::draw::{MAX_TEXT_CHARS, RangeFormat, TextEdit, apply_text_edits, set_text_range, shown_text_view};
use diacraft_engine::formatting::{RangeLook, TextFormat, TextPaint, look_of_range, typed_look};
use diacraft_engine::{EngineError, Session, find_command, param_keys};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::protect::protect::lock;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

/// What a letter shows: bold, italic, underline, strikethrough, its size in points and its colour.
type Shown = (bool, bool, bool, bool, i64, String);

// ---- the pieces --------------------------------------------------------------------------------------------------------------------------

fn edit(start: usize, end: usize, text: &str) -> TextEdit {
    TextEdit { start, end, text: text.to_owned() }
}

fn format(start: usize, end: usize, format: TextFormat) -> RangeFormat {
    RangeFormat { start, end, format }
}

fn bold() -> TextFormat {
    TextFormat { bold: Some(true), ..TextFormat::default() }
}

/// A rectangle that says `abcd`, its `cd` bold.
fn rich() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "abcd"}));
    run(&mut s, "text.format", json!({"ids": [id], "start": 2, "end": 4, "bold": true}));
    (s, id)
}

fn shown(d: &Document, id: u32) -> String {
    shown_text_view(d, 1, id).unwrap().chars
}

/// The look of the letter `at` of shape `id`.
fn letter(d: &Document, id: u32, at: usize) -> RangeLook {
    look_of_range(d, 1, &[id], at, at + 1).unwrap()
}

/// Whether each letter of the text of shape `id` is bold.
fn bolds(d: &Document, id: u32) -> Vec<bool> {
    (0..shown(d, id).chars().count()).map(|at| letter(d, id, at).look.bold).collect()
}

/// The parts of the text a shape holds, each as a short word: `cp0`, `pp1`, `tp2`, `fld0=3`, and the characters in quotes.
fn words(d: &Document, id: u32) -> Vec<String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let Some(text) = d.shape(&at).unwrap().text.clone() else { return vec!["(no text)".to_owned()] };
    text.parts
        .iter()
        .map(|part| match part {
            TextPart::Chars(s) => format!("{s:?}"),
            TextPart::Cp(ix) => format!("cp{ix}"),
            TextPart::Pp(ix) => format!("pp{ix}"),
            TextPart::Tp(ix) => format!("tp{ix}"),
            TextPart::Fld { ix, text } => format!("fld{ix}={text}"),
            TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => "raw".to_owned(),
            TextPart::Hidden(_) => "hidden".to_owned(),
        })
        .collect()
}

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

/// A document of one shape with these parts.
fn doc_with(parts: Vec<TextPart>) -> Document {
    DocBuilder::new().page(1, PageBuilder::new().shape(ShapeBuilder::new(1).text_parts(parts))).build()
}

/// Shape 1's parts after `edits` on `parts`.
fn after(parts: Vec<TextPart>, edits: &[TextEdit]) -> Vec<String> {
    let mut d = doc_with(parts);
    assert!(apply_text_edits(&mut d, 1, 1, edits, &[]).unwrap_or_else(|p| panic!("{edits:?}: {}", p.message)));
    words(&d, 1)
}

fn three_runs() -> Vec<TextPart> {
    vec![TextPart::Cp(0), chars("ab"), TextPart::Cp(1), chars("cd"), TextPart::Cp(2), chars("ef")]
}

// ---- where the letters go -----------------------------------------------------------------------------------------------------------------

#[test]
fn letters_put_in_at_two_places_join_the_runs_they_stand_by() {
    let (mut s, id) = rich();
    run(&mut s, "shape.set_text", json!({"id": id, "edits": [{"start": 0, "end": 0, "text": "X"}, {"start": 4, "end": 4, "text": "Y"}]}));
    assert_eq!(shown(doc(&s), id), "XabcdY");
    assert_eq!(bolds(doc(&s), id), [false, false, false, true, true, true], "`Xab` is plain and `cdY` bold");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_field_between_two_words_stays_between_them() {
    let parts = vec![chars("Page "), TextPart::Fld { ix: 0, text: Arc::from("3") }, chars(" of 5")];
    let mut d = doc_with(parts);
    assert!(apply_text_edits(&mut d, 1, 1, &[edit(0, 0, "Top: "), edit(10, 10, " pages")], &[]).unwrap());
    assert_eq!(words(&d, 1), ["\"Top: Page \"", "fld0=3", "\" of 5 pages\""]);
}

#[test]
fn letters_taken_out_put_in_at_the_end_or_across_a_runs_border_keep_the_other_runs() {
    assert_eq!(after(three_runs(), &[edit(2, 4, ""), edit(6, 6, "!")]), ["cp0", "\"ab\"", "cp1", "cp2", "\"ef!\""]);
    // Three ranges that touch: each takes the run of the first letter it replaced.
    assert_eq!(after(three_runs(), &[edit(0, 2, "A"), edit(2, 4, "B"), edit(4, 6, "C")]), ["cp0", "\"A\"", "cp1", "\"B\"", "cp2", "\"C\""]);
    // A range over a run's border.
    assert_eq!(after(three_runs(), &[edit(1, 3, "Z")]), ["cp0", "\"aZ\"", "cp1", "\"d\"", "cp2", "\"ef\""]);
    // A point and a range at one place: the point's letters come first, and join the run before them.
    assert_eq!(after(three_runs(), &[edit(3, 3, "x"), edit(3, 5, "y")]), ["cp0", "\"ab\"", "cp1", "\"cxy\"", "cp2", "\"f\""]);
    // A range and a point at its end.
    assert_eq!(after(three_runs(), &[edit(1, 3, "Z"), edit(3, 3, "q")]), ["cp0", "\"aZ\"", "cp1", "\"qd\"", "cp2", "\"ef\""]);
}

#[test]
fn one_edit_gives_the_drawing_that_start_and_end_give() {
    let parts = vec![TextPart::Cp(0), TextPart::Pp(0), chars("ab"), TextPart::Cp(1), chars("cd"), TextPart::Fld { ix: 0, text: Arc::from("7") }];
    for (start, end, text) in [(0, 0, "X"), (2, 2, "Y"), (4, 4, "Z"), (1, 3, "q"), (0, 4, ""), (0, 4, "new"), (3, 3, "")] {
        let (mut one, mut ranged) = (doc_with(parts.clone()), doc_with(parts.clone()));
        let changed = apply_text_edits(&mut one, 1, 1, &[edit(start, end, text)], &[]).unwrap();
        assert_eq!(changed, set_text_range(&mut ranged, 1, 1, start, end, text).unwrap(), "{start} {end} {text:?}");
        assert_eq!(one, ranged, "{start} {end} {text:?}: cell for cell");
    }
}

#[test]
fn a_change_that_ends_within_the_limit_is_taken_though_a_step_of_it_would_pass_it() {
    let long = "x".repeat(MAX_TEXT_CHARS - 1);
    let mut d = doc_with(vec![chars(&long)]);
    // The last range adds 500 letters and the first takes 600 away: the text ends 101 short of the most, but would pass it between the two.
    let added = "y".repeat(500);
    let n = MAX_TEXT_CHARS - 1;
    assert!(apply_text_edits(&mut d, 1, 1, &[edit(0, 600, ""), edit(n, n, &added)], &[]).unwrap());
    assert_eq!(shown(&d, 1).chars().count(), n - 600 + 500);
    let before = d.clone();
    let problem = apply_text_edits(&mut d, 1, 1, &[edit(0, 0, &"z".repeat(200))], &[]).unwrap_err();
    assert_eq!(problem.message, format!("the text would be more than {MAX_TEXT_CHARS} characters"));
    assert_eq!(d, before);
}

// ---- formats ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_formats_reach_the_new_letters_and_leave_the_runs_beside_them() {
    let (mut s, id) = rich();
    let size = letter(doc(&s), id, 0).look.size.round();
    run(
        &mut s,
        "shape.set_text",
        json!({"id": id, "edits": [{"start": 0, "end": 0, "text": "X"}, {"start": 2, "end": 2, "text": "Y"}],
               "formats": [{"start": 0, "end": 1, "italic": true}, {"start": 3, "end": 4, "size": 18, "bold": true}]}),
    );
    let d = doc(&s);
    assert_eq!(shown(d, id), "XabYcd");
    let read = |at: usize| {
        let seen = letter(d, id, at).look;
        (seen.bold, seen.italic, seen.size.round())
    };
    assert_eq!(read(0), (false, true, size), "the new X is italic");
    assert_eq!(read(1), (false, false, size), "the a beside it is as it was");
    assert_eq!(read(2), (false, false, size), "the b beside the Y is as it was");
    assert_eq!(read(3), (true, false, 18.0), "the new Y is bold and 18 points");
    assert_eq!(read(4), (true, false, size), "the c keeps its bold and size");
    assert_eq!(read(5), (true, false, size), "the d keeps its bold and size");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn formats_that_touch_and_say_the_same_make_one_run() {
    let (mut s, id) = rich();
    run(&mut s, "shape.set_text", json!({"id": id, "text": "plain"}));
    run(
        &mut s,
        "shape.set_text",
        json!({"id": id, "text": "plain", "formats": [{"start": 1, "end": 2, "bold": true}, {"start": 2, "end": 4, "bold": true}]}),
    );
    let runs = words(doc(&s), id).iter().filter(|w| w.starts_with('"')).cloned().collect::<Vec<_>>();
    assert_eq!(runs, ["\"p\"", "\"lai\"", "\"n\""]);
}

#[test]
fn formats_stand_beside_the_whole_text_and_beside_a_range() {
    let (mut s, id) = rich();
    run(&mut s, "shape.set_text", json!({"id": id, "text": "hello", "formats": [{"start": 0, "end": 1, "bold": true}]}));
    assert_eq!(bolds(doc(&s), id), [true, false, false, false, false]);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "J", "start": 0, "end": 1, "formats": [{"start": 4, "end": 5, "bold": true}]}));
    assert_eq!(shown(doc(&s), id), "Jello");
    assert_eq!(bolds(doc(&s), id), [true, false, false, false, true]);
    // Text that is the text the shape shows changes nothing, and the formats still go on it.
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Jello", "formats": [{"start": 1, "end": 2, "bold": true}]}));
    assert_eq!(bolds(doc(&s), id), [true, true, false, false, true]);
    assert_eq!(check_session(&s), Ok(()));
}

// ---- what is refused ----------------------------------------------------------------------------------------------------------------------

/// The params of `shape.set_text` on shape `id` and the words their refusal says.
fn refusals(id: u32) -> Vec<(Value, String)> {
    let edits = |list: Value| json!({"id": id, "edits": list});
    let with = |mut p: Value, key: &str, value: Value| {
        p[key] = value;
        p
    };
    let one = |key: &str, value: Value| json!({"id": id, "text": "abcd", "formats": [{"start": 0, "end": 1, key: value}]});
    let many = |n: usize, entry: fn(usize) -> Value| Value::Array((0..n).map(entry).collect());
    let point = |at: usize, text: &str| json!({"start": at, "end": at, "text": text});
    vec![
        (edits(json!([point(3, "a"), point(1, "b")])), "`edits` must stand in order and must not overlap".into()),
        (
            edits(json!([{"start": 0, "end": 2, "text": "a"}, {"start": 1, "end": 3, "text": "b"}])),
            "`edits` must stand in order and must not overlap".into(),
        ),
        (edits(json!([point(2, "a"), point(2, "b")])), "`edits` has two points at 2".into()),
        (edits(json!([{"start": 0, "end": 99, "text": "a"}])), "not within the text, which has 4 characters".into()),
        (edits(json!([{"start": 3, "end": 2, "text": "a"}])), "not within the text".into()),
        (edits(many(257, |i| json!({"start": i, "end": i, "text": ""}))), "`edits` takes at most 256 ranges".into()),
        (with(edits(json!([point(0, "a")])), "text", json!("x")), "`edits` is not given with `text`, `start` or `end`".into()),
        (with(edits(json!([point(0, "a")])), "start", json!(0)), "`edits` is not given with `text`, `start` or `end`".into()),
        (edits(json!({"start": 0})), "`edits` must be an array".into()),
        (edits(json!([1])), "each entry of `edits` must be an object".into()),
        (edits(json!([{"start": 0, "end": 0, "text": "a", "bold": true}])), "an entry of `edits` has an unknown key `bold`".into()),
        (edits(json!([{"start": 0, "end": 0}])), "missing `text`".into()),
        (edits(json!([{"end": 0, "text": "a"}])), "missing `start`".into()),
        (edits(json!([point(0, "\u{1}")])), "control characters".into()),
        (json!({"id": id}), "missing `text`".into()),
        (json!({"id": id, "formats": [{"start": 0, "end": 1, "bold": true}]}), "missing `text`".into()),
        (one("align", json!("right")), "`formats` takes the formats of letters, not `align`".into()),
        (one("valign", json!("top")), "`formats` takes the formats of letters, not `valign`".into()),
        (one("language", json!("fr-FR")), "`formats` takes the formats of letters, not `language`".into()),
        (one("size", json!(0)), "`size` must be more than 0".into()),
        // The words are those `text.format` says for the same value.
        (one("color", json!("none")), "`color` must be a color like".into()),
        (json!({"id": id, "text": "abcd", "formats": [{"start": 0, "end": 1}]}), "an entry of `formats` names no format".into()),
        (json!({"id": id, "text": "abcd", "formats": [{"end": 1, "bold": true}]}), "missing `start`".into()),
        (json!({"id": id, "text": "abcd", "formats": [{"start": 0, "end": 5, "bold": true}]}), "not within the text, which has 4 characters".into()),
        // A format past the text as it is after the edits.
        (
            json!({"id": id, "edits": [{"start": 0, "end": 4, "text": "a"}], "formats": [{"start": 0, "end": 2, "bold": true}]}),
            "not within the text, which has 1 characters".into(),
        ),
        (
            json!({"id": id, "text": "abcd", "formats": many(257, |_| json!({"start": 0, "end": 1, "bold": true}))}),
            "`formats` takes at most 256".into(),
        ),
    ]
}

#[test]
fn what_is_refused_says_why_and_changes_nothing() {
    let (mut s, id) = rich();
    let before = snapshot(&s);
    for (params, words) in refusals(id) {
        let error = s.execute("shape.set_text", &params).unwrap_err();
        assert!(matches!(error, EngineError::BadParams { .. }), "{words}: {error:?}");
        assert!(bad_params_msg(&error).contains(&words), "{words}: {}", bad_params_msg(&error));
        assert_eq!(snapshot(&s), before, "{words}: nothing changed and no step");
    }
}

#[test]
fn the_engine_function_leaves_the_document_as_it_was_when_it_refuses() {
    let (s, id) = rich();
    let mut d = doc(&s).clone();
    let before = d.clone();
    let edits = [edit(0, 0, "new ")];
    for formats in [vec![format(0, 99, bold())], vec![format(0, 1, bold()), format(5, 4, bold())]] {
        let problem = apply_text_edits(&mut d, 1, id, &edits, &formats).unwrap_err();
        assert!(problem.bad_params && problem.message.contains("not within the text"), "{}", problem.message);
        assert_eq!(d, before);
    }
    let many: Vec<TextEdit> = (0..257).map(|i| edit(i, i, "")).collect();
    assert!(apply_text_edits(&mut d, 1, id, &many, &[]).unwrap_err().message.contains("at most 256"));
    let formats = vec![format(0, 1, bold()); 257];
    assert!(apply_text_edits(&mut d, 1, id, &[], &formats).unwrap_err().message.contains("at most 256"));
    assert_eq!(d, before);
}

#[test]
fn a_locked_shape_takes_no_formats_in_the_words_of_text_format() {
    let (mut s, id) = rich();
    lock(&mut s, id, "LockFormat", "1");
    let words = match s.execute("text.format", &json!({"ids": [id], "bold": true})).unwrap_err() {
        EngineError::Failed { msg, .. } => msg,
        other => panic!("{other:?}"),
    };
    assert!(words.contains("locked against formatting"), "{words}");
    let before = snapshot(&s);
    let params = json!({"id": id, "edits": [{"start": 0, "end": 0, "text": "X"}], "formats": [{"start": 0, "end": 1, "bold": true}]});
    match s.execute("shape.set_text", &params).unwrap_err() {
        EngineError::Failed { msg, .. } => assert_eq!(msg, words),
        other => panic!("{other:?}"),
    }
    assert_eq!(snapshot(&s), before);
    let mut d = doc(&s).clone();
    let problem = apply_text_edits(&mut d, 1, id, &[], &[format(0, 1, bold())]).unwrap_err();
    assert_eq!(problem.message, words);
    // Without formats the lock stands in the way of no text.
    run(&mut s, "shape.set_text", json!({"id": id, "edits": [{"start": 0, "end": 0, "text": "X"}]}));
    assert_eq!(shown(doc(&s), id), "Xabcd");
}

// ---- one step -----------------------------------------------------------------------------------------------------------------------------

#[test]
fn five_edits_and_three_formats_are_one_step_named_set_text() {
    let (mut s, id) = rich();
    let (before, steps) = (doc(&s).clone(), s.history().unwrap().undo_len());
    run(
        &mut s,
        "shape.set_text",
        json!({"id": id, "edits": [{"start": 0, "end": 0, "text": "1"}, {"start": 1, "end": 1, "text": "2"}, {"start": 2, "end": 2, "text": "3"},
                                   {"start": 3, "end": 3, "text": "4"}, {"start": 4, "end": 4, "text": "5"}],
               "formats": [{"start": 0, "end": 1, "italic": true}, {"start": 2, "end": 3, "underline": true}, {"start": 8, "end": 9, "strike": true}]}),
    );
    assert_eq!(shown(doc(&s), id), "1a2b3c4d5");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Set Text"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn edits_that_change_nothing_make_no_step() {
    let (mut s, id) = rich();
    let before = snapshot(&s);
    for params in [
        json!({"id": id, "edits": []}),
        json!({"id": id, "edits": [{"start": 1, "end": 1, "text": ""}, {"start": 3, "end": 3, "text": ""}]}),
        json!({"id": id, "edits": [{"start": 1, "end": 2, "text": "b"}, {"start": 2, "end": 3, "text": "c"}]}),
        json!({"id": id, "edits": [{"start": 0, "end": 0, "text": ""}], "formats": []}),
        // A format of a point formats no letter, and one the letters have already changes nothing.
        json!({"id": id, "text": "abcd", "formats": [{"start": 1, "end": 1, "bold": true}, {"start": 2, "end": 4, "bold": true}]}),
    ] {
        assert_eq!(run(&mut s, "shape.set_text", params.clone()), json!({"page": 1, "id": id}), "{params}");
        assert_eq!(snapshot(&s).undo_steps, before.undo_steps, "{params}");
        assert_eq!(snapshot(&s).document, before.document, "{params}");
    }
}

// ---- masters, groups and boxes ------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_that_shows_its_masters_text_and_a_member_of_a_group_take_edits() {
    let label = vec![TextPart::Cp(0), TextPart::Pp(0), chars("Label")];
    let inner = vec![TextPart::Cp(0), TextPart::Pp(0), chars("Inner")];
    let top = ShapeBuilder::new(5).group().text_parts(label).child(ShapeBuilder::new(6).text_parts(inner));
    let group = ShapeBuilder::new(1).master(1).group().child(ShapeBuilder::new(2).master_shape(6));
    let mut d = DocBuilder::new().master(1, MasterBuilder::new().shape(top)).page(1, PageBuilder::new().shape(group)).build();
    // The group shows its master's label and its member the text of the master's member: each takes its edits as its own.
    assert!(apply_text_edits(&mut d, 1, 2, &[edit(0, 0, "An "), edit(5, 5, "most")], &[format(0, 2, bold())]).unwrap());
    assert_eq!(shown(&d, 2), "An Innermost");
    assert_eq!(bolds(&d, 2)[..4], [true, true, false, false]);
    assert!(apply_text_edits(&mut d, 1, 1, &[edit(0, 1, "l"), edit(5, 5, "!")], &[]).unwrap());
    assert_eq!(shown(&d, 1), "label!");
    assert_eq!(shown(&d, 2), "An Innermost", "the member is as it was");
}

#[test]
fn a_text_box_takes_formats_across_and_vertical() {
    for vertical in [false, true] {
        let mut s = blank_session();
        let steps = s.history().unwrap().undo_len();
        let made = run(
            &mut s,
            "text.box",
            json!({"page": 1, "x": 3, "y": 4, "text": "abc", "vertical": vertical, "formats": [{"start": 0, "end": 1, "bold": true}]}),
        );
        let id = id_of(&made);
        assert_eq!(bolds(doc(&s), id), [true, false, false], "vertical {vertical}");
        assert_eq!(s.history().unwrap().undo_len(), steps + 1);
        assert_eq!(s.history().unwrap().next_undo_label(), Some("Set Text"));
        run(&mut s, "edit.undo", json!({}));
        assert!(shown_text_view(doc(&s), 1, id).is_none(), "one Undo takes the box away");
        let before = snapshot(&s);
        for bad in [json!([{"start": 0, "end": 9, "bold": true}]), json!([{"start": 0, "end": 1, "align": "right"}])] {
            let params = json!({"page": 1, "x": 3, "y": 4, "text": "abc", "vertical": vertical, "formats": bad});
            let error = s.execute("text.box", &params).unwrap_err();
            assert!(matches!(error, EngineError::BadParams { .. }), "{error:?}");
            assert_eq!(snapshot(&s), before, "no box");
        }
    }
}

#[test]
fn the_preview_of_a_box_not_yet_made_shows_its_formats() {
    let s = blank_session();
    let formats = [format(0, 1, bold())];
    let (copy, id) = s.preview_text_box(1, (3.0, 4.0), (None, None), "abc", false, (&formats, &[])).unwrap();
    assert_eq!(bolds(&copy, id), [true, false, false]);
    let (plain, id) = s.preview_text_box(1, (3.0, 4.0), (None, None), "abc", false, (&[], &[])).unwrap();
    assert_eq!(bolds(&plain, id), [false, false, false]);
}

// ---- the files ----------------------------------------------------------------------------------------------------------------------------

/// The text of the shape of the first page that says `wanted`, and what each of its letters shows.
fn runs_of(d: &Document, wanted: &str) -> (String, Vec<Shown>) {
    let page = d.pages.get(0).unwrap();
    let says = |id: u32| shown_text_view(d, page.id, id).map(|view| view.chars);
    let id = page.shapes.iter().map(|shape| shape.id).find(|id| says(*id).as_deref() == Some(wanted));
    let id = id.unwrap_or_else(|| panic!("no shape says {wanted:?}"));
    let runs = (0..wanted.chars().count())
        .map(|at| {
            let l = look_of_range(d, page.id, &[id], at, at + 1).unwrap().look;
            (l.bold, l.italic, l.underline, l.strike, l.size.round() as i64, format!("{:?}", l.color))
        })
        .collect();
    (wanted.to_owned(), runs)
}

#[test]
fn the_runs_are_the_same_after_a_save_and_an_open_in_each_format() {
    let (mut s, id) = rich();
    run(
        &mut s,
        "shape.set_text",
        json!({"id": id, "edits": [{"start": 0, "end": 0, "text": "X"}, {"start": 4, "end": 4, "text": "Y"}],
               "formats": [{"start": 0, "end": 1, "italic": true, "size": 18}, {"start": 5, "end": 6, "underline": true, "color": "#ff0000"}]}),
    );
    assert_eq!(shown(doc(&s), id), "XabcdY");
    let wanted = runs_of(doc(&s), "XabcdY");
    for file in ["a.diacraft", "a.vsdx", "a.odg"] {
        let dir = crate::stencil::store::stencil_open::Dir::new();
        let path = dir.path(file);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        assert_eq!(runs_of(doc(&again), "XabcdY"), wanted, "{file}");
    }
}

// ---- the letter keys ----------------------------------------------------------------------------------------------------------------------

/// The `Character` rows of shape `id`, for a comparison.
fn character_rows(d: &Document, id: u32) -> String {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    format!("{:?}", d.shape(&at).unwrap().sheet.section(&SectionKey::new("Character", None)))
}

/// A value for every key of `text.format` but the ones that say which letters.
fn samples() -> Vec<(&'static str, Value)> {
    vec![
        ("font", json!("Courier New")),
        ("size", json!(20)),
        ("bold", json!(true)),
        ("italic", json!(true)),
        ("underline", json!(true)),
        ("double_underline", json!(true)),
        ("strike", json!(true)),
        ("double_strike", json!(true)),
        ("color", json!("#ff0000")),
        ("align", json!("right")),
        ("valign", json!("top")),
        ("bullet", json!(1)),
        ("indent", json!("increase")),
        ("case", json!("all_caps")),
        ("direction", json!("rtl")),
        ("vertical", json!(true)),
        ("position", json!("superscript")),
        ("language", json!("fr-FR")),
        ("no_proofing", json!(true)),
        ("transparency", json!(50)),
        ("scale", json!(150)),
        ("spacing", json!(2)),
        ("ind_left", json!(1)),
        ("ind_right", json!(1)),
        ("ind_first", json!(1)),
        ("space_before", json!(6)),
        ("space_after", json!(6)),
        ("line_spacing", json!(150)),
        ("line_height", json!(20)),
        ("bullet_chars", json!("*")),
        ("bullet_size", json!(150)),
        ("bullet_points", json!(10)),
        ("text_position", json!(1)),
        ("tabs", json!([{"position": 2}])),
        ("tabs_add", json!([{"position": 3}])),
        ("tabs_slots", json!({"from": [], "to": [{"position": 2}]})),
        ("default_tab", json!(1)),
        ("margin_left", json!(9)),
        ("margin_right", json!(9)),
        ("margin_top", json!(9)),
        ("margin_bottom", json!(9)),
    ]
}

/// A rectangle that says `ab`.
fn two_letters() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "ab"}));
    (s, id)
}

#[test]
fn the_keys_formats_takes_are_the_letter_keys_of_text_format() {
    let mut named: Vec<&str> = param_keys(find_command("text.format").unwrap().params)
        .unwrap()
        .into_iter()
        // (`unit` says in which units lengths show, and is no format.)
        .filter(|key| !["ids", "page", "start", "end", "label", "unit"].contains(key))
        .collect();
    let mut sampled: Vec<&str> = samples().iter().map(|(key, _)| *key).collect();
    named.sort_unstable();
    sampled.sort_unstable();
    assert_eq!(sampled, named, "every key of text.format has a value here");
    for (key, value) in samples() {
        let (mut by_format, id) = two_letters();
        let before = character_rows(doc(&by_format), id);
        run(&mut by_format, "text.format", json!({"ids": [id], "start": 0, "end": 1, key: value}));
        let of_a_letter = character_rows(doc(&by_format), id) != before;
        let (mut by_text, id) = two_letters();
        let params = json!({"id": id, "text": "ab", "formats": [{"start": 0, "end": 1, key: value}]});
        if of_a_letter && key != "language" {
            run(&mut by_text, "shape.set_text", params);
            assert_eq!(character_rows(doc(&by_text), id), character_rows(doc(&by_format), id), "{key}: what text.format writes");
        } else {
            let error = by_text.execute("shape.set_text", &params).unwrap_err();
            assert_eq!(bad_params_msg(&error), format!("`formats` takes the formats of letters, not `{key}`"), "{key}");
        }
    }
}

// ---- the look of a letter not typed yet ---------------------------------------------------------------------------------------------------

/// Formats a letter may wait for, each as the engine takes it and as an entry of `formats` says it.
fn waiting() -> Vec<(TextFormat, Value)> {
    let color = |word: &str| TextFormat { color: Some(TextPaint::parse(word).unwrap()), ..TextFormat::default() };
    vec![
        (bold(), json!({"bold": true})),
        (TextFormat { size: Some(24.0), ..TextFormat::default() }, json!({"size": 24})),
        (color("theme:accent2"), json!({"color": "theme:accent2"})),
        (color("default"), json!({"color": "default"})),
        (TextFormat { font: Some("DejaVu Sans Mono".to_owned()), ..TextFormat::default() }, json!({"font": "DejaVu Sans Mono"})),
    ]
}

/// Holds the typed look of each waiting format at `at` to the look read after `shape.set_text` types a letter there with it.
fn check_typed_look(s: &mut Session, id: u32, at: usize) {
    for (format, mut entry) in waiting() {
        let seen = typed_look(doc(s), 1, id, at, &format).unwrap_or_else(|p| panic!("{format:?} at {at}: {}", p.message));
        entry["start"] = json!(at);
        entry["end"] = json!(at + 1);
        run(s, "shape.set_text", json!({"id": id, "text": "x", "start": at, "end": at, "formats": [entry]}));
        assert_eq!(seen, look_of_range(doc(s), 1, &[id], at, at + 1).unwrap(), "{format:?} at {at}");
        run(s, "edit.undo", json!({}));
    }
}

#[test]
fn the_typed_look_is_the_look_of_the_letter_typed_with_that_format() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let id = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    // A shape with no text, and then one with a plain run and a bold red one.
    check_typed_look(&mut s, id, 0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "abcd"}));
    run(&mut s, "text.format", json!({"ids": [id], "start": 2, "end": 4, "bold": true, "color": "#ff0000"}));
    for at in [0, 3, 4] {
        check_typed_look(&mut s, id, at);
    }
}

#[test]
fn the_typed_look_refuses_a_locked_shape_and_a_place_past_the_text() {
    let (mut s, id) = rich();
    let problem = typed_look(doc(&s), 1, id, 9, &bold()).unwrap_err();
    assert!(problem.message.contains("not within the text, which has 4 characters"), "{}", problem.message);
    lock(&mut s, id, "LockFormat", "1");
    let words = match s.execute("text.format", &json!({"ids": [id], "bold": true})).unwrap_err() {
        EngineError::Failed { msg, .. } => msg,
        other => panic!("{other:?}"),
    };
    for format in [bold(), TextFormat::default()] {
        assert_eq!(typed_look(doc(&s), 1, id, 1, &format).unwrap_err().message, words);
    }
}
