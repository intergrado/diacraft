//! `edit.find` and `edit.replace` with Match character width and Match Kana type, in every place a
//! search looks in: shape text, a shape's name, shape data and user-defined cells.
//!
//! The drawings are built in code from the specification's XML and opened through `file.open`, so a text's runs are the ones a reader makes.

use diacraft_doc::{Owner, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape_with};
use serde_json::{Value, json};

use crate::support::odg_build::Dir;
use crate::{bad_params_msg, check_session, run, snapshot};

/// The word every place holds: both widths of letters, and Katakana, Hiragana and half-width Katakana with a sound mark.
const PLACE: &str = "ABC ａｂｃ ガス がす ｶﾞｽ";

/// A drawing of one shape `1` on page `1`, whose text is `text`, opened in a session.
fn drawing(attrs: &str, inner: &str) -> (Session, Dir) {
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "One").shapes(&shape_with(1, attrs, inner))).build();
    let dir = Dir::new();
    let path = dir.write("width.vsdx", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, dir)
}

/// A shape whose name, text, shape data row `Note` and user-defined cell `Tag` all hold [`PLACE`].
fn every_place() -> (Session, Dir) {
    let attrs = format!(r#" Type="Shape" Name="{PLACE}" NameU="{PLACE}""#);
    let row = |section: &str, name: &str| format!(r#"<Section N="{section}"><Row N="{name}">{}</Row></Section>"#, cell("Value", PLACE));
    let inner = format!("{}{}<Text>{PLACE}</Text>", row("Property", "Note"), row("User", "Tag"));
    drawing(&attrs, &inner)
}

/// A match as a short word: `shape_data[Note] 0-3`.
fn word(m: &Value) -> String {
    let place = m["place"].as_str().unwrap();
    let row = m.get("row").and_then(Value::as_str).map(|r| format!("[{r}]")).unwrap_or_default();
    format!("{place}{row} {}-{}", m["start"], m["end"])
}

fn found(s: &mut Session, mut params: Value) -> Vec<String> {
    params["in"] = json!(["text", "shape_name", "shape_data", "user_cell"]);
    run(s, "edit.find", params)["matches"].as_array().unwrap().iter().map(word).collect()
}

/// The spans `spans` in every place, in the order a search lists them.
fn in_every_place(spans: &[(usize, usize)]) -> Vec<String> {
    ["shape_name", "text", "shape_data[Note]", "user_cell[Tag]"]
        .iter()
        .flat_map(|place| spans.iter().map(move |(a, b)| format!("{place} {a}-{b}")))
        .collect()
}

/// The parts of shape `1`'s text as short words: the characters as they are, and a run's marker as `cp<n>`.
fn parts(s: &Session) -> Vec<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), 1).unwrap();
    doc.shape(&at)
        .unwrap()
        .text
        .as_ref()
        .unwrap()
        .parts
        .iter()
        .map(|p| match p {
            TextPart::Chars(c) => c.to_string(),
            TextPart::Cp(i) => format!("cp{i}"),
            other => format!("{other:?}"),
        })
        .collect()
}

#[test]
fn each_box_decides_what_is_found_in_every_place() {
    type Case = (&'static str, bool, bool, bool, &'static [(usize, usize)]);
    let (mut s, _dir) = every_place();
    let cases: [Case; 8] = [
        ("abc", false, false, false, &[(0, 3), (4, 7)]),
        ("abc", false, true, false, &[(0, 3)]),
        ("abc", true, false, false, &[(4, 7)]),
        ("abc", true, true, false, &[]),
        ("ガス", false, false, false, &[(8, 10), (11, 13), (14, 17)]),
        ("ガス", false, false, true, &[(8, 10), (14, 17)]),
        ("ガス", false, true, false, &[(8, 10), (11, 13)]),
        ("ガス", false, true, true, &[(8, 10)]),
    ];
    for (what, match_case, match_width, match_kana, spans) in cases {
        let params = json!({"what": what, "match_case": match_case, "match_width": match_width, "match_kana": match_kana});
        assert_eq!(found(&mut s, params.clone()), in_every_place(spans), "{params}");
    }
}

/// Replace All of the three forms of one word is one undo step, and the runs' formats are kept around a match of three characters.
#[test]
fn replace_all_of_the_forms_of_a_word_is_one_step_and_keeps_the_runs() {
    let (mut s, _dir) = drawing("", r#"<Text><cp IX="0"/>ガス <cp IX="1"/>ｶﾞ<cp IX="2"/>ｽ がす</Text>"#);
    let steps = s.history().unwrap().undo_len();
    let parts_before = parts(&s);
    let done = run(&mut s, "edit.replace", json!({"what": "ガス", "with": "ｶﾞｽ!"}));
    assert_eq!((done["replaced"].clone(), done["skipped_total"].clone()), (json!(3), json!(0)));
    assert_eq!(parts(&s), ["cp0", "ｶﾞｽ! ", "cp1", "ｶﾞｽ!", "cp2", " ｶﾞｽ!"]);
    assert_eq!(check_session(&s), Ok(()));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step for all three");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(parts(&s), parts_before);
}

/// `at` takes a match as `edit.find` listed it, whose length is not the pattern's.
#[test]
fn replace_at_takes_a_match_that_is_longer_than_what_was_typed() {
    let (mut s, _dir) = drawing("", "<Text>ガス ｶﾞｽ がす</Text>");
    let listed = run(&mut s, "edit.find", json!({"what": "ガス"}));
    let second = listed["matches"][1].clone();
    assert_eq!((second["start"].clone(), second["end"].clone()), (json!(3), json!(6)), "three characters for a pattern of two");
    let done = run(&mut s, "edit.replace", json!({"what": "ガス", "with": "x", "at": second}));
    assert_eq!(done["replaced"], 1);
    assert_eq!(parts(&s), ["ガス x がす"]);
}

/// A place between a letter and its mark is a place after the mark.
#[test]
fn after_a_place_between_a_letter_and_its_mark_the_search_goes_on_after_the_mark() {
    let (mut s, _dir) = drawing("", "<Text>ｶﾞｽ ｶﾞｽ</Text>");
    let from = |s: &mut Session, offset: u64| {
        let params = json!({"what": "^?", "wrap": false, "after": {"page": 1, "id": 1, "place": "text", "offset": offset}});
        run(s, "edit.find", params)["matches"].as_array().unwrap().iter().map(word).collect::<Vec<_>>()
    };
    assert_eq!(from(&mut s, 1), ["text 2-3", "text 3-4", "text 4-6", "text 6-7"]);
    assert_eq!(from(&mut s, 5), ["text 6-7"]);
}

#[test]
fn a_box_that_is_not_true_or_false_is_refused_in_words() {
    let (mut s, _dir) = drawing("", "<Text>x</Text>");
    let before = snapshot(&s);
    for (id, extra) in [("edit.find", json!({})), ("edit.replace", json!({"with": "y"}))] {
        for name in ["match_width", "match_kana"] {
            let mut params = extra.clone();
            params["what"] = json!("x");
            params[name] = json!(1);
            let message = bad_params_msg(&s.execute(id, &params).unwrap_err()).to_owned();
            assert!(message.contains(&format!("`{name}` must be true or false")), "{id}: {message}");
        }
    }
    assert_eq!(snapshot(&s), before);
}
