//! AutoCorrect as commands, the corrector a text editor asks, and a correction as a step of its own.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diacraft_engine::draw::shown_text_view;
use diacraft_engine::formatting::{Position, look_of_range};
use diacraft_engine::prefs::{EnginePrefs, LocaleSource, Location, Profile, ProfileChange};
use diacraft_engine::proof::ProofingSetup;
use diacraft_engine::{AutoCorrectSetup, Session, TypedText, find_command, param_keys};
use diacraft_proof::autocorrect::Replacements;
use serde_json::{Value, json};

use crate::proof::proof_common::{drawing, refused, shape, text_of};
use crate::support::native_common::Dir;
use crate::support::odg_build::{Dir as OdgDir, Drawing, id_of, open_drawing, rect};
use crate::{blank_session, check_session, run};

type Kept = Arc<Mutex<Profile<EnginePrefs>>>;

/// A session on `profile`, which saves each change there as the command line does.
fn session_on(profile: Profile<EnginePrefs>) -> (Session, Kept) {
    let mut s = blank_session();
    s.set_proofing(ProofingSetup::from_profile(&profile));
    let kept = Arc::new(Mutex::new(profile));
    let sink = Arc::clone(&kept);
    s.set_profile_sink(Arc::new(move |change| {
        let mut profile = sink.lock().unwrap();
        profile.save_change(change).map_err(|e| e.to_string())?;
        profile.flush().map_err(|e| e.to_string())
    }));
    (s, kept)
}

/// A session on the settings of the folder `folder`.
fn at(folder: &Path) -> (Session, Kept) {
    session_on(Profile::<EnginePrefs>::open(Location::Dir(folder.to_path_buf())).0)
}

/// The changes a session records, taken with a sink.
fn recording(s: &mut Session) -> Arc<Mutex<Vec<ProfileChange>>> {
    let seen: Arc<Mutex<Vec<ProfileChange>>> = Arc::default();
    let kept = Arc::clone(&seen);
    s.set_profile_sink(Arc::new(move |change| {
        kept.lock().unwrap().push(change.clone());
        Ok(())
    }));
    seen
}

/// The entries of the list of `language`: what is typed, what it becomes and whether it is the person's.
fn entries(s: &mut Session, language: &str) -> Vec<(String, String, bool)> {
    let answer = run(s, "autocorrect.entries", json!({ "language": language }));
    let text = |entry: &Value, key: &str| entry[key].as_str().unwrap().to_owned();
    answer["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| (text(entry, "typed"), text(entry, "replacement"), entry["own"].as_bool().unwrap()))
        .collect()
}

fn list_file(folder: &str, language: &str) -> String {
    std::fs::read_to_string(Path::new(folder).join("proofing").join("autocorrect").join(format!("{language}.tsv"))).unwrap()
}

/// The text after the correction of the last character of `text`, as the shape `id` of page 1 holds it, or `None`.
fn corrected(s: &mut Session, id: Option<u32>, text: &str) -> Option<String> {
    let caret = text.chars().count();
    s.autocorrect(&TypedText { page: 1, id, text, caret, changes: &[] }).map(|fix| fix.applied_to(text))
}

fn language(tag: &str) -> String {
    format!(r#"<Section N="Character"><Row IX="0"><Cell N="LangID" V="{tag}"/></Row></Section>"#)
}

/// A drawing of one shape with `text` in the language `tag`.
fn written_in(tag: &str, text: &str) -> (Session, Dir) {
    drawing(&shape(1, &language(tag), text))
}

#[test]
fn the_params_docs_name_the_keys_of_the_autocorrect_commands() {
    let keys = |id: &str| param_keys(find_command(id).unwrap().params).unwrap();
    assert_eq!(
        keys("autocorrect.options"),
        [
            "two_initial_capitals",
            "sentence_capitals",
            "day_names",
            "caps_lock",
            "replace_text",
            "smart_quotes",
            "fractions",
            "ordinals",
            "dashes",
            "arrows_and_faces"
        ]
    );
    assert_eq!(keys("autocorrect.entries"), ["language"]);
    assert_eq!(keys("autocorrect.set_entry"), ["language", "typed", "replacement"]);
    assert_eq!(keys("autocorrect.remove_entry"), ["language", "typed"]);
    assert_eq!(keys("autocorrect.exceptions"), ["list", "add", "remove"]);
    assert_eq!(keys("text.autocorrect"), ["id", "changes", "superscript", "page"]);
}

// ---- the settings ------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_options_answer_all_ten_and_the_names_of_what_changed() {
    let mut s = blank_session();
    let (steps, dirty) = (s.history().unwrap().undo_len(), s.is_dirty());
    let seen = recording(&mut s);
    let all = run(&mut s, "autocorrect.options", json!({}));
    assert_eq!((all["changed"].clone(), all["saved"].clone()), (json!([]), json!(true)), "{all}");
    assert_eq!(all.as_object().unwrap().len(), 12, "ten switches, `changed` and `saved`: {all}");
    assert!(seen.lock().unwrap().is_empty(), "a read saves nothing");
    let answer = run(&mut s, "autocorrect.options", json!({ "smart_quotes": false, "dashes": false, "fractions": true }));
    assert_eq!(answer["changed"], json!(["smart_quotes", "dashes"]), "{answer}");
    assert_eq!((answer["smart_quotes"].clone(), answer["dashes"].clone(), answer["fractions"].clone()), (json!(false), json!(false), json!(true)));
    let changes = seen.lock().unwrap();
    assert!(matches!(&changes[..], [ProfileChange::AutoCorrect(now)] if !now.smart_quotes && !now.dashes && now.fractions), "{changes:?}");
    assert_eq!((s.history().unwrap().undo_len(), s.is_dirty()), (steps, dirty), "no setting is an edit of the drawing");
}

#[test]
fn a_wrong_parameter_is_refused_in_words() {
    let mut s = blank_session();
    let cases = [
        ("autocorrect.options", json!({ "smart_quotes": "no" }), "`smart_quotes` must be true or false"),
        ("autocorrect.set_entry", json!({ "language": "en", "replacement": "b" }), "missing `typed`"),
        ("autocorrect.set_entry", json!({ "language": "zzzz!", "typed": "a", "replacement": "b" }), "language tag"),
        ("autocorrect.set_entry", json!({ "language": "x-none", "typed": "a", "replacement": "b" }), "must be a language"),
        ("autocorrect.remove_entry", json!({ "language": "en" }), "missing `typed`"),
        ("autocorrect.entries", json!({ "language": "x-none" }), "must be a language"),
        ("autocorrect.exceptions", json!({ "list": "other" }), "initial_caps or first_letter"),
        ("autocorrect.exceptions", json!({ "add": "a" }), "missing `list`"),
        ("text.autocorrect", json!({ "id": 1 }), "missing `changes`"),
    ];
    for (id, params, words) in cases {
        let message = refused(&mut s, id, params.clone());
        assert!(message.contains(words), "{id} {params}: {message}");
    }
}

#[test]
fn a_row_past_its_limit_is_refused() {
    let mut s = blank_session();
    let long = |n: usize| "a".repeat(n);
    let typed = refused(&mut s, "autocorrect.set_entry", json!({ "language": "en", "typed": long(65), "replacement": "b" }));
    assert!(typed.contains("at most 64 characters"), "{typed}");
    let replacement = refused(&mut s, "autocorrect.set_entry", json!({ "language": "en", "typed": "a", "replacement": long(1_025) }));
    assert!(replacement.contains("at most 1,024 characters"), "{replacement}");
    run(&mut s, "autocorrect.set_entry", json!({ "language": "it", "typed": long(64), "replacement": long(1_024) }));
}

#[test]
fn a_list_of_more_than_ten_thousand_rows_is_refused() {
    let rows = |n: usize| (0..n).map(|i| format!("w{i}\tx\n")).collect::<String>().into_bytes();
    for (held, words) in [(10_000, "more than 10,000 rows"), (10_001, "cannot be read")] {
        let mut s = blank_session();
        let autocorrect = AutoCorrectSetup { lists: vec![("it".to_owned(), rows(held))], ..AutoCorrectSetup::default() };
        s.set_proofing(ProofingSetup { autocorrect, ..ProofingSetup::default() });
        let message = refused(&mut s, "autocorrect.set_entry", json!({ "language": "it", "typed": "new", "replacement": "row" }));
        assert!(message.contains(words), "{held}: {message}");
        let answer = run(&mut s, "autocorrect.entries", json!({ "language": "it" }));
        assert_eq!(answer["list_error"].as_str().is_some(), held > 10_000, "{held}: {answer}");
    }
}

/// The tags and names of the languages an `autocorrect.entries` answer lists.
fn listed(answer: &Value) -> Vec<(String, String)> {
    let text = |language: &Value, key: &str| language[key].as_str().unwrap().to_owned();
    answer["languages"].as_array().unwrap().iter().map(|language| (text(language, "tag"), text(language, "name"))).collect()
}

#[test]
fn the_entries_answer_names_the_languages_with_a_list_and_the_drawings() {
    let mut s = blank_session();
    let pair = |tag: &str, name: &str| (tag.to_owned(), name.to_owned());
    assert_eq!(listed(&run(&mut s, "autocorrect.entries", json!({}))), [pair("en", "English")]);
    run(&mut s, "autocorrect.set_entry", json!({ "language": "de-DE", "typed": "aaq", "replacement": "a" }));
    assert_eq!(listed(&run(&mut s, "autocorrect.entries", json!({ "language": "it" }))), [pair("de", "German"), pair("en", "English")]);
    run(&mut s, "document.language", json!({ "language": "fr-FR" }));
    let answer = run(&mut s, "autocorrect.entries", json!({}));
    assert_eq!(answer["language"], "fr", "{answer}");
    assert_eq!(listed(&answer), [pair("de", "German"), pair("en", "English"), pair("fr", "French")]);
}

#[test]
fn a_change_writes_the_whole_list_and_a_row_removed_stays_removed() {
    let dir = Dir::new();
    let folder = dir.path("settings");
    let carried = Replacements::default_for("en");
    let (gone, _) = carried.rows().next().unwrap();
    {
        let (mut s, _kept) = at(Path::new(&folder));
        let added = run(&mut s, "autocorrect.set_entry", json!({ "language": "en-US", "typed": "zzq", "replacement": "zz top" }));
        assert_eq!((added["language"].clone(), added["changed"].clone(), added["saved"].clone()), (json!("en"), json!(true), json!(true)));
        let removed = run(&mut s, "autocorrect.remove_entry", json!({ "language": "en", "typed": gone }));
        assert_eq!((removed["changed"].clone(), removed["saved"].clone()), (json!(true), json!(true)), "{removed}");
    }
    let file = list_file(&folder, "en");
    assert_eq!(file.lines().count(), carried.len(), "one row added and one removed");
    assert!(file.lines().any(|line| line == "zzq\tzz top"), "{file}");
    let (mut s, _kept) = at(Path::new(&folder));
    let rows = entries(&mut s, "en");
    assert!(!rows.iter().any(|(typed, ..)| typed == gone), "`{gone}` is back");
    assert_eq!(rows.iter().filter(|(.., own)| *own).map(|(typed, ..)| typed.as_str()).collect::<Vec<_>>(), ["zzq"]);
    assert_eq!(run(&mut s, "autocorrect.remove_entry", json!({ "language": "en", "typed": gone }))["changed"], false);
}

#[test]
fn the_changes_of_two_programs_are_both_kept() {
    let dir = Dir::new();
    let folder = dir.path("settings");
    let (mut first, _a) = at(Path::new(&folder));
    let (mut second, _b) = at(Path::new(&folder));
    run(&mut first, "autocorrect.set_entry", json!({ "language": "it", "typed": "aaq", "replacement": "a" }));
    run(&mut second, "autocorrect.set_entry", json!({ "language": "it", "typed": "bbq", "replacement": "b" }));
    assert_eq!(list_file(&folder, "it"), "aaq\ta\nbbq\tb\n");
}

#[test]
fn a_run_that_keeps_no_settings_says_that_nothing_is_written() {
    let (mut s, _kept) = session_on(Profile::<EnginePrefs>::in_memory(LocaleSource::Fixed(None)));
    let added = run(&mut s, "autocorrect.set_entry", json!({ "language": "it", "typed": "aaq", "replacement": "a" }));
    assert_eq!((added["changed"].clone(), added["saved"].clone()), (json!(true), json!(false)), "{added}");
    assert!(added["save_error"].as_str().unwrap().contains("keeps no settings"), "{added}");
    assert_eq!(entries(&mut s, "it"), [("aaq".to_owned(), "a".to_owned(), true)], "the session holds it");
    let options = run(&mut s, "autocorrect.options", json!({ "dashes": false }));
    assert_eq!(options["saved"], false, "{options}");
}

#[test]
fn a_list_that_cannot_be_read_is_told_and_is_not_written_over() {
    let dir = Dir::new();
    let folder = dir.path("settings");
    std::fs::create_dir_all(Path::new(&folder).join("proofing").join("autocorrect")).unwrap();
    std::fs::write(Path::new(&folder).join("proofing").join("autocorrect").join("en.tsv"), "a row with no tab\n").unwrap();
    let (mut s, _kept) = at(Path::new(&folder));
    let answer = run(&mut s, "autocorrect.entries", json!({ "language": "en" }));
    assert!(answer["list_error"].as_str().unwrap().contains("line 1"), "{answer}");
    assert_eq!(answer["count"].as_u64().unwrap(), Replacements::default_for("en").len() as u64, "the carried list stands for it");
    let message = refused(&mut s, "autocorrect.set_entry", json!({ "language": "en", "typed": "a", "replacement": "b" }));
    assert!(message.contains("not written over"), "{message}");
    assert_eq!(list_file(&folder, "en"), "a row with no tab\n");
}

#[test]
fn the_exceptions_are_added_to_those_diacraft_carries() {
    let mut s = blank_session();
    let added = run(&mut s, "autocorrect.exceptions", json!({ "list": "first_letter", "add": "Nr." }));
    let words = |answer: &Value, key: &str| answer[key].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert!(words(&added, "first_letter").iter().any(|w| w == "nr.") && words(&added, "first_letter").iter().any(|w| w == "e.g."), "{added}");
    assert_eq!(added["own"]["first_letter"], json!(["Nr."]), "{added}");
    assert_eq!(added["changed"], true);
    assert_eq!(run(&mut s, "autocorrect.exceptions", json!({ "list": "first_letter", "add": "NR." }))["changed"], false);
    let removed = run(&mut s, "autocorrect.exceptions", json!({ "list": "first_letter", "remove": "nr." }));
    assert_eq!((removed["own"]["first_letter"].clone(), removed["changed"].clone()), (json!([]), json!(true)), "{removed}");
    let capitals = run(&mut s, "autocorrect.exceptions", json!({ "list": "initial_caps", "add": "XRs" }));
    assert!(words(&capitals, "initial_caps").iter().any(|w| w == "XRs") && words(&capitals, "initial_caps").iter().any(|w| w == "IDs"));
    let carried = refused(&mut s, "autocorrect.exceptions", json!({ "list": "first_letter", "remove": "e.g." }));
    assert!(carried.contains("cannot be removed"), "{carried}");
    let two = refused(&mut s, "autocorrect.exceptions", json!({ "list": "initial_caps", "add": "two words" }));
    assert!(two.contains("one word"), "{two}");
}

// ---- the corrector of a text editor ------------------------------------------------------------------------------------------------------

#[test]
fn the_list_of_the_runs_language_is_used() {
    let (mut s, _a) = written_in("en-GB", "a teh ");
    assert_eq!(corrected(&mut s, Some(1), "a teh ").as_deref(), Some("a the "));
    assert_eq!(corrected(&mut s, Some(1), "teh ").as_deref(), Some("The "), "the first word of a sentence takes a capital");
    let (mut s, _b) = written_in("it-IT", "a teh ");
    assert_eq!(corrected(&mut s, Some(1), "a teh "), None, "no list for Italian");
}

#[test]
fn a_row_the_person_added_corrects_and_one_removed_does_not() {
    let (mut s, _a) = written_in("en-US", "a zzq ");
    assert_eq!(corrected(&mut s, Some(1), "a zzq "), None);
    run(&mut s, "autocorrect.set_entry", json!({ "language": "en", "typed": "zzq", "replacement": "zz top" }));
    assert_eq!(corrected(&mut s, Some(1), "a zzq ").as_deref(), Some("a zz top "), "the list is read again");
    run(&mut s, "autocorrect.remove_entry", json!({ "language": "en", "typed": "teh" }));
    assert_eq!(corrected(&mut s, Some(1), "a teh "), None);
}

#[test]
fn the_run_at_the_caret_gives_the_language() {
    let rows = r#"<Section N="Character"><Row IX="0"><Cell N="LangID" V="it-IT"/></Row><Row IX="1"><Cell N="LangID" V="en-GB"/></Row></Section>"#;
    let (mut s, _a) = drawing(&shape(1, rows, r#"<cp IX="0"/>a <cp IX="1"/>teh "#));
    assert_eq!(corrected(&mut s, Some(1), "a teh ").as_deref(), Some("a the "));
    let (mut s, _b) = drawing(&shape(1, rows, r#"<cp IX="1"/>a <cp IX="0"/>teh "#));
    assert_eq!(corrected(&mut s, Some(1), "a teh "), None);
}

#[test]
fn a_shape_that_is_not_checked_or_has_no_language_is_left_as_typed() {
    let (mut s, _a) = drawing(&shape(1, r#"<Cell N="NoProofing" V="1"/>"#, "a teh "));
    assert_eq!(corrected(&mut s, Some(1), "a teh "), None, "NoProofing");
    let (mut s, _b) = written_in("x-none", "a teh ");
    assert_eq!(corrected(&mut s, Some(1), "a teh "), None, "no language");
}

#[test]
fn a_later_paragraph_is_corrected_at_its_own_place() {
    let (mut s, _a) = written_in("en-US", "one\nteh ");
    assert_eq!(corrected(&mut s, Some(1), "one\nteh ").as_deref(), Some("one\nThe "));
    let fix = s.autocorrect(&TypedText { page: 1, id: Some(1), text: "one\nteh ", caret: 8, changes: &[] }).unwrap();
    assert_eq!((fix.from, fix.to), (4, 7), "counted in the whole text");
}

#[test]
fn a_box_that_is_not_a_shape_yet_takes_the_drawings_language() {
    let mut s = blank_session();
    assert_eq!(corrected(&mut s, None, "a teh ").as_deref(), Some("a the "));
}

#[test]
fn with_every_switch_off_or_no_drawing_nothing_is_corrected() {
    let (mut s, _a) = written_in("en-US", "a teh ");
    let off: serde_json::Map<String, Value> = [
        "two_initial_capitals",
        "sentence_capitals",
        "day_names",
        "caps_lock",
        "replace_text",
        "smart_quotes",
        "fractions",
        "ordinals",
        "dashes",
        "arrows_and_faces",
    ]
    .into_iter()
    .map(|key| (key.to_owned(), json!(false)))
    .collect();
    run(&mut s, "autocorrect.options", Value::Object(off));
    assert_eq!(corrected(&mut s, Some(1), "a teh "), None);
    assert_eq!(corrected(&mut Session::isolated(), None, "a teh "), None);
}

#[test]
fn nothing_is_corrected_in_or_into_a_link() {
    let cases = [("a teh [x]", Some("a the x")), ("a [teh] x", None), ("[a teh x]", None)];
    for (markup, expected) in cases {
        let marked = markup.replace('[', r#"<text:a xlink:type="simple" xlink:href="https://example.org/page">"#).replace(']', "</text:a>");
        let dir = OdgDir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(&rect("A", (2.0, 3.0, 6.0, 2.0), &marked)));
        let id = id_of(s.document().unwrap(), 0, "A");
        let page = s.document().unwrap().first_foreground_page().unwrap().id;
        assert_eq!(shown_text_view(s.document().unwrap(), page, id).unwrap().chars, "a teh x", "{markup}");
        let got = s.autocorrect(&TypedText { page, id: Some(id), text: "a teh x", caret: 6, changes: &[] }).map(|fix| fix.applied_to("a teh x"));
        assert_eq!(got.as_deref(), expected, "{markup}");
    }
}

/// A text of 65,536 characters whose last paragraph is `x a teh `.
fn long_text() -> String {
    let mut text = "abcdefg\n".repeat(8_191);
    text.push_str("x a teh ");
    assert_eq!(text.chars().count(), 65_536);
    text
}

#[test]
fn a_long_text_is_corrected_in_its_last_paragraph() {
    let text = long_text();
    let (mut s, _a) = written_in("en-US", &text);
    let got = corrected(&mut s, Some(1), &text).unwrap();
    assert!(got.ends_with("\nx a the "), "{}", &got[got.len() - 20..]);
    assert_eq!(got.len(), text.len());
}

#[test]
#[ignore = "a real-time check, for a release build"]
fn a_key_typed_in_a_long_text_is_answered_within_five_milliseconds() {
    let text = long_text();
    let (mut s, _a) = written_in("en-US", &text);
    corrected(&mut s, Some(1), &text).unwrap();
    let start = Instant::now();
    corrected(&mut s, Some(1), &text).unwrap();
    let took = start.elapsed();
    assert!(took < Duration::from_millis(5), "{took:?}");
}

#[test]
fn a_programs_text_is_never_corrected() {
    let (mut s, _a) = written_in("en-US", "x");
    run(&mut s, "shape.set_text", json!({ "id": 1, "text": "teh " }));
    assert_eq!(text_of(&s, 1, 1), "teh ");
}

// ---- the correction as a step ------------------------------------------------------------------------------------------------------------

#[test]
fn two_changes_and_a_raised_ordinal_are_one_step_named_autocorrect() {
    let (mut s, _a) = written_in("en-US", "teh 1st adn ");
    let before = s.document().unwrap().clone();
    let params = json!({
        "id": 1,
        "changes": [{ "start": 0, "end": 3, "text": "The" }, { "start": 8, "end": 11, "text": "and" }],
        "superscript": [[5, 7]],
    });
    assert_eq!(run(&mut s, "text.autocorrect", params), json!({ "page": 1, "id": 1 }));
    assert_eq!(text_of(&s, 1, 1), "The 1st and ");
    let raised: Vec<bool> =
        (4..8).map(|at| look_of_range(s.document().unwrap(), 1, &[1], at, at + 1).unwrap().look.position == Position::Superscript).collect();
    assert_eq!(raised, [false, true, true, false]);
    assert_eq!(s.history().unwrap().undo_len(), 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("AutoCorrect"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().unwrap(), &before, "every character and format is back");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_correction_that_cannot_be_put_in_changes_nothing() {
    let (mut s, _a) = written_in("en-US", "abcdef");
    let change = |start: u32, end: u32| json!({ "start": start, "end": end, "text": "x" });
    let cases = [
        (json!({ "id": 1, "changes": [change(0, 3), change(2, 4)] }), "must not overlap"),
        (json!({ "id": 1, "changes": [change(1, 1), change(1, 1)] }), "must not overlap"),
        (json!({ "id": 1, "changes": [change(4, 2)] }), "ends before it starts"),
        (json!({ "id": 1, "changes": [change(0, 99)] }), ""),
        (json!({ "id": 1, "changes": [{ "start": 0, "end": 1, "text": "x", "bold": true }] }), "unknown key"),
        (json!({ "id": 1, "changes": [change(0, 1)], "superscript": [[3, 3]] }), "`superscript`"),
        (json!({ "id": 1, "changes": [change(0, 1)], "superscript": [[0, 99]] }), ""),
        (json!({ "id": 9, "changes": [change(0, 1)] }), ""),
    ];
    for (params, words) in cases {
        let message = refused(&mut s, "text.autocorrect", params.clone());
        assert!(message.contains(words), "{params}: {message}");
        assert_eq!(text_of(&s, 1, 1), "abcdef", "{params}");
        assert_eq!(s.history().unwrap().undo_len(), 0, "{params}");
    }
}

#[test]
fn a_locked_text_is_not_corrected() {
    let (mut s, _a) = drawing(&shape(1, r#"<Cell N="LockTextEdit" V="1"/>"#, "teh "));
    let message = refused(&mut s, "text.autocorrect", json!({ "id": 1, "changes": [{ "start": 0, "end": 3, "text": "The" }] }));
    assert!(message.contains("the text of shape 1 is locked"), "{message}");
}
