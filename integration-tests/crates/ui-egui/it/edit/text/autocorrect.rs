//! What a person types in a shape's text is put right as it is typed, Ctrl+Z takes back the correction alone, and each correction is a step of its own in the drawing. The keys, the paste
//! and an input method's events are given to egui as a person's would be.

use std::sync::Arc;

use diacraft_engine::doc::{OdfLinkPlace, OdfLinks, OdfParagraph, OdfRun, OdfText, Owner, RawAttrs, RawElement, stamp_characters};
use diacraft_engine::draw::shown_text_view;
use diacraft_engine::formatting::{Position, look_of_range};
use egui::{Event, Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::text::editing::{click_at, edit_window_on, key, shape_ids, type_text};
use crate::edit::text::two_places::{
    boxed, close, composed, composing, drawing, edit, last_command, open, page_one_of_five, picture, pressed, put_caret, select_chars, send,
    type_last, undo_steps, wait_a_moment,
};
use crate::files::saving::{ctrl, ctrl_shift};
use crate::support::{Rest, Window, as_shipped, click, run_command};
use crate::window::mini_toolbar::mini_toolbar::right_click;

/// The page of every drawing here.
const PAGE: u32 = 1;

/// Turns every switch of AutoCorrect off, for a test that types what it would correct and is about something else. The command ends a text that is open.
pub(crate) fn turn_off(w: &mut Window) {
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
    .map(|switch| (switch.to_owned(), json!(false)))
    .collect();
    run_command(w, "autocorrect.options", off.into());
}

/// Types `text` a key at a time.
fn keys(w: &mut Window, text: &str) {
    for letter in text.chars() {
        type_text(w, &letter.to_string());
    }
}

/// A window on a box that says `text`, with its text open and the caret behind the last letter.
fn at_the_end_of(text: &str) -> (Window, u32) {
    let (mut w, id) = open(boxed(text, &[]));
    key(&mut w, Key::End, ctrl());
    (w, id)
}

/// A window with the text of a rectangle open, which holds nothing.
fn empty_text() -> (Window, u32) {
    empty_text_with(&json!({}))
}

/// [`empty_text`] of a rectangle formatted with `format`, the parameters of `text.format`.
fn empty_text_with(format: &Value) -> (Window, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let answer = s.execute("shape.drop", &json!({"master": "rectangle", "page": PAGE, "x": 5.0, "y": 5.0})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    if let Some(keys) = format.as_object().filter(|keys| !keys.is_empty()) {
        let mut params = keys.clone();
        params.insert("ids".to_owned(), json!([id]));
        params.insert("page".to_owned(), json!(PAGE));
        s.execute("text.format", &params.into()).unwrap();
    }
    open((s, id))
}

fn text(w: &Window) -> &str {
    w.state().edited_text().expect("the box is open")
}

/// The names of the steps made since there were `before`, the last first.
fn steps_since(w: &Window, before: usize) -> Vec<String> {
    let history = w.state().session().history().unwrap();
    history.undo_labels().take(history.undo_len() - before).map(str::to_owned).collect()
}

fn names(steps: &[&str]) -> Vec<String> {
    steps.iter().map(|step| (*step).to_owned()).collect()
}

/// Undoes one step of the drawing after another. → the text of shape `id` after each, as long as the shape is there.
fn undone(w: &mut Window, id: u32, count: usize) -> Vec<Option<String>> {
    let mut texts = Vec::new();
    for _ in 0..count {
        run_command(w, "edit.undo", json!({}));
        texts.push(shown_text_view(w.state().session().document().unwrap(), PAGE, id).map(|view| view.chars));
    }
    texts
}

fn some(texts: &[&str]) -> Vec<Option<String>> {
    texts.iter().map(|text| Some((*text).to_owned())).collect()
}

/// Whether the letters `from..to` are raised in the picture of the open editor.
fn raised_in_the_picture(w: &Window, from: usize, to: usize) -> bool {
    let (doc, id) = w.state().edited_text_drawing().expect("the editor has been drawn");
    look_of_range(&doc, PAGE, &[id], from, to).unwrap().look.position == Position::Superscript
}

/// Whether the letters `from..to` of shape `id` are raised in the drawing.
fn raised(w: &Window, id: u32, from: usize, to: usize) -> bool {
    look_of_range(w.state().session().document().unwrap(), PAGE, &[id], from, to).unwrap().look.position == Position::Superscript
}

/// Clicks the control named `name`.
fn click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

// ---- as it is typed ------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_word_is_corrected_when_the_space_is_typed() {
    let (mut w, id) = empty_text();
    keys(&mut w, "teh");
    assert_eq!(text(&w), "teh", "the word is not ended yet");
    keys(&mut w, " ");
    assert_eq!((text(&w), w.state().edited_text_selection()), ("The ", Some((4, 4))));
    keys(&mut w, "adn 1/2 ");
    assert_eq!((text(&w), w.state().edited_text_selection()), ("The and \u{bd} ", Some((10, 10))), "the caret goes with a text that gets shorter");
    assert_eq!(picture(&w), "The and \u{bd} ");
    close(&mut w);
    assert_eq!(drawing(&w, id), "The and \u{bd} ");
}

#[test]
fn a_word_before_other_words_is_corrected_with_the_caret_behind_it() {
    let (mut w, _) = at_the_end_of("See the end");
    put_caret(&mut w, 4);
    keys(&mut w, "teh ");
    assert_eq!((text(&w), w.state().edited_text_selection()), ("See the the end", Some((8, 8))));
}

#[test]
fn enter_ends_a_word_too() {
    let (mut w, _) = at_the_end_of("See ");
    keys(&mut w, "teh");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), Some("See the\n"));
}

/// What a slow machine gives the window in one frame is corrected key by key.
#[test]
fn a_word_and_what_came_behind_it_in_one_frame_is_corrected() {
    let (mut w, _) = at_the_end_of("See ");
    send(&mut w, ["teh", " ", "x"].map(|text| Event::Text(text.to_owned())));
    assert_eq!((text(&w), w.state().edited_text_selection()), ("See the x", Some((9, 9))));
    // Moved away within the frame: the text did not change at the caret.
    send(&mut w, [Event::Text(" teh ".to_owned()), pressed(Key::Home, ctrl())]);
    assert_eq!(text(&w), "See the x teh ");
}

#[test]
fn pasted_text_is_left() {
    let (mut w, id) = empty_text();
    send(&mut w, [Event::Paste("teh ".to_owned())]);
    assert_eq!(text(&w), "teh ");
    close(&mut w);
    assert_eq!(drawing(&w, id), "teh ");
}

#[test]
fn a_composed_word_is_corrected_when_it_is_committed() {
    let (mut w, _) = empty_text();
    for part in ["t", "teh", "teh "] {
        composing(&mut w, part);
        assert_eq!(text(&w), part, "while it is composed");
    }
    composed(&mut w, "teh ");
    assert_eq!(text(&w), "The ");
}

#[test]
fn a_field_beside_the_word_stays() {
    let (mut w, id) = open(page_one_of_five());
    let steps = undo_steps(&w);
    put_caret(&mut w, 5);
    keys(&mut w, "teh ");
    assert_eq!(picture(&w), "Page the {1} of 5", "in the picture while typing");
    close(&mut w);
    assert_eq!(drawing(&w, id), "Page the {1} of 5");
    assert_eq!(undo_steps(&w), steps + 2);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(drawing(&w, id), "Page teh {1} of 5");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(drawing(&w, id), "Page {1} of 5");
}

// ---- taken back in the box -----------------------------------------------------------------------------------------------------------------

#[test]
fn ctrl_z_takes_back_the_correction_only() {
    let (mut w, id) = empty_text();
    let steps = undo_steps(&w);
    keys(&mut w, "teh ");
    key(&mut w, Key::Z, ctrl());
    assert_eq!((text(&w), w.state().edited_text_selection()), ("teh ", Some((4, 4))), "as it was typed");
    // The same word ended again is left as the person has it.
    key(&mut w, Key::Backspace, Modifiers::NONE);
    keys(&mut w, " ");
    assert_eq!(text(&w), "teh ");
    // Another letter in it makes it another word.
    key(&mut w, Key::Backspace, Modifiers::NONE);
    key(&mut w, Key::Backspace, Modifiers::NONE);
    keys(&mut w, "h ");
    assert_eq!(text(&w), "The ");
    key(&mut w, Key::Z, ctrl());
    close(&mut w);
    assert_eq!((drawing(&w, id).as_str(), steps_since(&w, steps)), ("teh ", names(&["Set Text"])), "a correction taken back is no step");
}

#[test]
fn ctrl_z_goes_on_after_the_correction_and_redo_makes_it_again() {
    let (mut w, _) = empty_text();
    keys(&mut w, "teh ");
    wait_a_moment(&mut w);
    keys(&mut w, "x");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(text(&w), "The ", "what was typed since goes first");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(text(&w), "teh ");
    key(&mut w, Key::Y, ctrl());
    assert_eq!(text(&w), "The ");
    key(&mut w, Key::Z, ctrl());
    key(&mut w, Key::Z, ctrl());
    let left = text(&w);
    assert!("teh ".starts_with(left) && left != "teh ", "the letters go as the box's Undo takes them: {left:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the steps of the drawing --------------------------------------------------------------------------------------------------------------

#[test]
fn the_drawing_has_two_steps() {
    let (mut w, id) = empty_text();
    let steps = undo_steps(&w);
    keys(&mut w, "teh ");
    assert_eq!(undo_steps(&w), steps, "nothing is sent while the box is open");
    close(&mut w);
    assert_eq!(steps_since(&w, steps), ["AutoCorrect", "Set Text"]);
    let (command, params) = last_command(&w);
    assert_eq!(command, "text.autocorrect");
    assert_eq!(params["changes"], json!([{"start": 0, "end": 3, "text": "The"}]));
    assert_eq!(undone(&mut w, id, 2), some(&["teh ", ""]));
    // With nothing corrected it is one step.
    edit(&mut w, id);
    let steps = undo_steps(&w);
    keys(&mut w, "The cat ");
    close(&mut w);
    assert_eq!(steps_since(&w, steps), ["Set Text"]);
}

#[test]
fn each_corrected_word_has_two_steps_and_what_follows_one() {
    let (mut w, id) = empty_text();
    let steps = undo_steps(&w);
    keys(&mut w, "teh adn ");
    close(&mut w);
    assert_eq!(steps_since(&w, steps), ["AutoCorrect", "Set Text", "AutoCorrect", "Set Text"]);
    assert_eq!(undone(&mut w, id, 4), some(&["The adn ", "The ", "teh ", ""]));
    edit(&mut w, id);
    keys(&mut w, "teh cat");
    close(&mut w);
    assert_eq!(steps_since(&w, steps), ["Set Text", "AutoCorrect", "Set Text"]);
    assert_eq!(undone(&mut w, id, 3), some(&["The ", "teh ", ""]));
}

#[test]
fn a_later_edit_of_a_corrected_word_is_the_persons() {
    let (mut w, id) = empty_text();
    let steps = undo_steps(&w);
    keys(&mut w, "teh ");
    select_chars(&mut w, 0, 3);
    keys(&mut w, "them");
    assert_eq!(text(&w), "them ");
    close(&mut w);
    assert_eq!((drawing(&w, id).as_str(), steps_since(&w, steps)), ("them ", names(&["Set Text"])));
}

#[test]
fn an_ordinal_is_raised_while_typed_and_after() {
    let (mut w, id) = empty_text();
    let steps = undo_steps(&w);
    keys(&mut w, "1st");
    assert!(!raised_in_the_picture(&w, 1, 3));
    keys(&mut w, " ");
    assert_eq!(text(&w), "1st ");
    assert!(raised_in_the_picture(&w, 1, 3) && !raised_in_the_picture(&w, 0, 1) && !raised_in_the_picture(&w, 3, 4));
    // The text is the same with it and without, and Ctrl+Z takes back the correction alone all the same.
    key(&mut w, Key::Z, ctrl());
    assert_eq!((text(&w), raised_in_the_picture(&w, 1, 3)), ("1st ", false));
    for redo in [(Key::Y, ctrl()), (Key::Z, ctrl_shift())] {
        key(&mut w, redo.0, redo.1);
        assert_eq!((text(&w), raised_in_the_picture(&w, 1, 3)), ("1st ", true));
        key(&mut w, Key::Z, ctrl());
        assert!(!raised_in_the_picture(&w, 1, 3));
    }
    key(&mut w, Key::Y, ctrl());
    keys(&mut w, "x");
    close(&mut w);
    assert_eq!(steps_since(&w, steps), ["Set Text", "AutoCorrect", "Set Text"]);
    assert!(raised(&w, id, 1, 3) && !raised(&w, id, 3, 5));
    assert_eq!(undone(&mut w, id, 1), some(&["1st "]));
    assert!(raised(&w, id, 1, 3));
    assert_eq!(undone(&mut w, id, 1), some(&["1st "]));
    assert!(!raised(&w, id, 1, 3), "the step AutoCorrect raised them");
}

// ---- every kind of text ------------------------------------------------------------------------------------------------------------------

#[test]
fn a_connector_and_a_new_box_are_corrected() {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let line = json!({"from": {"x": 2.0, "y": 7.0}, "to": {"x": 9.0, "y": 7.0}, "page": PAGE});
    let connector = u32::try_from(s.execute("connector.add", &line).unwrap()["id"].as_u64().unwrap()).unwrap();
    let mut w = edit_window_on(s, [1280.0, 900.0]);
    edit(&mut w, connector);
    let steps = undo_steps(&w);
    keys(&mut w, "teh ");
    assert_eq!(picture(&w), "The ");
    close(&mut w);
    assert_eq!((drawing(&w, connector).as_str(), steps_since(&w, steps)), ("The ", names(&["AutoCorrect", "Set Text"])));

    let (before, steps) = (shape_ids(&w), undo_steps(&w));
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 4.0, 3.0);
    keys(&mut w, "teh 1st ");
    assert_eq!(text(&w), "The 1st ");
    assert!(raised_in_the_picture(&w, 5, 7));
    close(&mut w);
    let made = shape_ids(&w).into_iter().find(|id| !before.contains(id)).expect("the box is made");
    assert_eq!(w.state().selection(), [made]);
    assert_eq!(steps_since(&w, steps), ["AutoCorrect", "Set Text", "AutoCorrect", "Set Text"]);
    assert_eq!(drawing(&w, made), "The 1st ");
    assert!(raised(&w, made, 5, 7) && !raised(&w, made, 0, 5));
    let mut left = some(&["The 1st ", "The ", "teh "]);
    left.push(None);
    assert_eq!(undone(&mut w, made, 4), left, "the first step made the box");
}

#[test]
fn f4_after_a_corrected_new_box_makes_another_box() {
    let mut w = edit_window_on(diacraft_testkit::fixtures::landscape_session(), [1280.0, 900.0]);
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 4.0, 3.0);
    keys(&mut w, "teh cat adn dog");
    assert_eq!(text(&w), "The cat and dog", "two words were corrected");
    close(&mut w);
    let before = shape_ids(&w);
    assert_eq!(before.len(), 1, "one box was made");
    click_at(&mut w, 8.0, 2.0);
    key(&mut w, Key::F4, Modifiers::NONE);
    let after = shape_ids(&w);
    assert_eq!(after.len(), 2, "F4 made a second box");
    let made = after.into_iter().find(|id| !before.contains(id)).expect("the second box");
    assert_eq!(drawing(&w, made), "The cat and dog");
}

/// The words stand in the paragraphs' own order, whichever way they read.
#[test]
fn a_word_in_a_right_to_left_paragraph_is_corrected() {
    let (mut session, id) = boxed("\u{5D0}\u{5D1}", &[]);
    session.execute("text.format", &json!({"ids": [id], "page": PAGE, "direction": "rtl"})).unwrap();
    let (mut w, _) = open((session, id));
    // The bundled faces draw no Hebrew letter: the shipped window shows a box for one.
    as_shipped(&w);
    type_last(&mut w, " teh");
    keys(&mut w, " ");
    assert_eq!((text(&w), w.state().edited_text_selection()), ("\u{5D0}\u{5D1} the ", Some((7, 7))));
}

#[test]
fn a_shape_with_no_proofing_is_not() {
    let (mut w, id) = empty_text_with(&json!({"no_proofing": true}));
    keys(&mut w, "teh 1st ");
    assert_eq!(text(&w), "teh 1st ");
    close(&mut w);
    assert_eq!(drawing(&w, id), "teh 1st ");
    assert!(!raised(&w, id, 5, 7));
}

/// Letters may not be formatted there, and words may be written.
#[test]
fn a_shape_whose_format_is_locked_has_its_words_corrected_and_no_letters_raised() {
    let (mut w, id) = empty_text();
    close(&mut w);
    run_command(&mut w, "sheet.set_cell", json!({"page": PAGE, "id": id, "cell": "LockFormat", "formula": "1"}));
    edit(&mut w, id);
    let steps = undo_steps(&w);
    keys(&mut w, "teh 1st ");
    assert_eq!(text(&w), "The 1st ");
    assert!(!raised_in_the_picture(&w, 5, 7));
    close(&mut w);
    assert_eq!((drawing(&w, id).as_str(), steps_since(&w, steps)), ("The 1st ", names(&["Set Text", "AutoCorrect", "Set Text"])));
}

#[test]
fn nothing_is_corrected_with_the_options_off() {
    let (mut w, id) = empty_text();
    turn_off(&mut w);
    edit(&mut w, id);
    keys(&mut w, "teh 1st ");
    assert_eq!(text(&w), "teh 1st ");
    assert!(!raised_in_the_picture(&w, 5, 7));
}

/// A shape's text alone is corrected: a value of Shape Data, a page's name and the words to find stay as they are typed.
#[test]
fn no_other_text_box_is_corrected() {
    let (mut w, id) = empty_text();
    close(&mut w);
    w.state_mut().select(&[id]);
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "name": "Owner", "type": "string"}]}));
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    click_on(&mut w, "pane.data.Owner");
    key(&mut w, Key::A, ctrl());
    keys(&mut w, "teh x");
    key(&mut w, Key::Enter, Modifiers::NONE);
    let fields = w.state_mut().execute("shapedata.list", &json!({"id": id})).unwrap()["fields"].clone();
    assert_eq!(fields.as_array().unwrap().iter().find(|field| field["row"] == "Owner").unwrap()["value"], "teh x");

    let tab = w.state().element("page-tab.1").expect("the page has a tab").rect.center();
    right_click(&mut w, tab);
    click_on(&mut w, "page-menu.Rename");
    keys(&mut w, "teh x");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state_mut().execute("page.setup", &json!({})).unwrap()["name"], "teh x");

    run_command(&mut w, "window.find", json!({"mode": "find"}));
    click_on(&mut w, "find.what");
    keys(&mut w, "teh x");
    assert_eq!(w.state().window_state()["find"]["what"], "teh x");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window on a box with an English run and a German run, with a link over the characters `link` of the German run.
fn english_and_german_box(link: Option<(u32, u32)>) -> (Window, u32) {
    let words = "Hello Welt aus Deutschland und weitere Worte";
    let (mut s, id) = boxed(words, &[]);
    let end = u32::try_from(words.chars().count()).unwrap();
    s.execute("text.format", &json!({"ids": [id], "page": PAGE, "language": "en-US"})).unwrap();
    s.execute("text.format", &json!({"ids": [id], "page": PAGE, "start": 6, "end": end, "language": "de-DE"})).unwrap();
    if let Some((from, to)) = link {
        s.edit("test: a link behind the place", |doc| {
            let page = doc.pages.get(0).unwrap().id;
            let at = doc.find_shape(Owner::Page(page), id).unwrap();
            let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
            let shape = Arc::make_mut(page.shapes.get_mut(at.path[0] as usize).unwrap());
            let mut text = (**shape.text.as_ref().unwrap()).clone();
            let attrs = RawAttrs::from_pairs([("xlink:href", "https://example.org/")]);
            let element = RawElement { name: Arc::from("text:a"), attrs, children: Vec::new() };
            let run = OdfRun { from: 0, to: 1, element: Some(Arc::new(element)), ..OdfRun::default() };
            let places = vec![OdfLinkPlace { paragraph: 0, run: 0, at: 0, from, to }];
            let list = OdfLinks { characters: stamp_characters(&text), lost: 0, places };
            text.ext.make_mut().odf = OdfText {
                paragraphs: vec![OdfParagraph { runs: vec![run], ..OdfParagraph::default() }],
                links: Some(Arc::new(list)),
                ..OdfText::default()
            };
            shape.text = Some(Arc::new(text));
            Ok(())
        })
        .unwrap();
    }
    open((s, id))
}

/// The box's words after twenty letters and a quotation mark are typed at the end of its English run.
fn words_after_a_quotation_mark(link: Option<(u32, u32)>) -> String {
    let (mut w, _) = english_and_german_box(link);
    put_caret(&mut w, 5);
    keys(&mut w, &"a".repeat(20));
    keys(&mut w, "\"");
    text(&w).to_owned()
}

#[test]
fn a_quotation_mark_at_the_end_of_an_english_run_in_two_languages_is_english() {
    let wanted = format!("Hello{}\u{201d} Welt aus Deutschland und weitere Worte", "a".repeat(20));
    assert_eq!(words_after_a_quotation_mark(None), wanted);
}

#[test]
fn a_quotation_mark_at_the_end_of_an_english_run_with_a_link_behind_is_english() {
    let wanted = format!("Hello{}\u{201d} Welt aus Deutschland und weitere Worte", "a".repeat(20));
    assert_eq!(words_after_a_quotation_mark(Some((20, 35))), wanted);
}
