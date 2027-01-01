//! **Where a text ends for a person who edits it.** The `Text` of a file ends in a line feed that draws nothing, the mark at the end of the text. A person knows
//! nothing of it: the caret, a click and a selection end behind the last letter, what is typed there goes on with the last line, and Enter there starts one new line. The file keeps the mark.

use std::path::Path;

use diacraft_engine::Session;
use diacraft_engine::doc::{Document, TextPart};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape_with};
use egui::{Event, Key, Modifiers, Rect};
use serde_json::json;

use crate::edit::clipboard::clipboard_shapes::send;
use crate::edit::text::autocorrect::turn_off;
use crate::edit::text::editing::{click_at, click_with, drag_with, edit_window_on, frame_of, key, shape_ids, type_text};
use crate::edit::text::table_cells;
use crate::edit::text::text_edit::page_xml;
use crate::edit::text::two_places::{boxed, close, composed, composing, edit, undo_steps};
use crate::files::saving::ctrl;
use crate::support::{Rest, TempDir, Window, run_command};

/// Two rows of letters: of 12 points for the words, and of 24 for the end of the text.
const ROWS: &str = r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1666666666666667"/></Row><Row IX="1"><Cell N="Size" V="0.3333333333333333"/></Row></Section>"#;

/// The text `one` whose end has a row of its own.
const MARKED: &str = "<cp IX=\"0\"/>one<cp IX=\"1\"/>\n";

// ---- the same as in a text without the line feed ----------------------------------------------------------------------------------------------

/// Everything a person does at the end of a text and with the whole of it.
const ACTIONS: [Action; 23] = [
    ("End", end),
    ("Ctrl+End", ctrl_end),
    ("Ctrl+Right", |w| {
        home(w);
        for _ in 0..4 {
            key(w, Key::ArrowRight, ctrl());
        }
    }),
    ("the right arrow key past the end", |w| {
        home(w);
        for _ in 0..9 {
            right(w);
        }
    }),
    ("the down arrow key", |w| {
        home(w);
        key(w, Key::ArrowDown, Modifiers::NONE);
    }),
    ("a click behind the last letter", |w| click_beside(w, 0.0)),
    ("a click under the words", |w| click_beside(w, 0.7)),
    ("a double click on a word", |w| {
        let (x, y, width, height) = frame_of(w, shape_ids(w)[0]);
        click_at(w, x + width / 2.0, y + height / 2.0);
        click_at(w, x + width / 2.0, y + height / 2.0);
    }),
    ("a drag over all of it", |w| {
        let (x, y, width, height) = frame_of(w, shape_ids(w)[0]);
        drag_with(w, (x + width / 2.0 - 0.8, y + height / 2.0), (x + width / 2.0 + 0.8, y + 0.3), Modifiers::NONE);
    }),
    ("Shift+End", |w| {
        home(w);
        key(w, Key::End, Modifiers::SHIFT);
    }),
    ("Shift and a click under the words", |w| {
        home(w);
        let (x, y, width, height) = frame_of(w, shape_ids(w)[0]);
        click_with(w, (x + width / 2.0 + 0.8, y + 0.3 * height / 2.0), Modifiers::SHIFT);
    }),
    ("Ctrl+Shift+End", |w| {
        home(w);
        key(w, Key::End, ctrl() | Modifiers::SHIFT);
    }),
    ("Ctrl+Shift+Right", |w| {
        home(w);
        for _ in 0..4 {
            key(w, Key::ArrowRight, ctrl() | Modifiers::SHIFT);
        }
    }),
    ("Shift+Right past the end", |w| {
        home(w);
        for _ in 0..9 {
            key(w, Key::ArrowRight, Modifiers::SHIFT);
        }
    }),
    ("a composition at the end", |w| {
        ctrl_end(w);
        composing(w, "k");
        composed(w, "\u{304B}");
    }),
    ("Select All", select_all),
    ("Select All and Delete", |w| {
        select_all(w);
        key(w, Key::Delete, Modifiers::NONE);
    }),
    ("Select All and Backspace", |w| {
        select_all(w);
        key(w, Key::Backspace, Modifiers::NONE);
    }),
    ("Backspace at the end", |w| {
        ctrl_end(w);
        key(w, Key::Backspace, Modifiers::NONE);
    }),
    ("Delete at the end", |w| {
        ctrl_end(w);
        key(w, Key::Delete, Modifiers::NONE);
    }),
    ("Cut of all", |w| {
        select_all(w);
        send(w, Event::Cut);
        w.rest();
    }),
    ("Cut of all and Paste", |w| {
        select_all(w);
        let (cut, _) = send(w, Event::Cut);
        w.rest();
        send(w, Event::Paste(cut.concat()));
        w.rest();
    }),
    ("Enter at the end", |w| {
        ctrl_end(w);
        enter(w);
    }),
];

/// What a person does in a text just opened, and what comes of it: the characters selected, where the caret stands, and the characters of the shape once `x` is typed and the edit has ended.
type Case = (&'static str, fn(&mut Window), &'static str);

/// What a person does in a text just opened.
type Action = (&'static str, fn(&mut Window));

/// A session with a `.vsdx` drawing open whose one box has the text `one` and the line feed that a file ends it with.
fn file() -> Session {
    file_with("one\n").0
}

/// A session with a `.vsdx` drawing open, `one.vsdx` in the folder given, whose one box has the `Text` `words`.
fn file_with(words: &str) -> (Session, TempDir) {
    file_of(r#" Type="Shape""#, &format!("{ROWS}<Text>{words}</Text>"))
}

/// [`file_with`] of a box with the attributes `kind` that holds `inside` beside its place.
fn file_of(kind: &str, inside: &str) -> (Session, TempDir) {
    let place = [("PinX", 5.5), ("PinY", 4.25), ("Width", 3.0), ("Height", 2.0), ("LocPinX", 1.5), ("LocPinY", 1.0)];
    let cells: String = place.iter().map(|(name, v)| cell(name, &v.to_string())).collect();
    let sheet = format!("{}{}", cell("PageWidth", "11"), cell("PageHeight", "8.5"));
    let page = PageSpec::new(1, "Page-1").sheet(&sheet).shapes(&shape_with(1, kind, &format!("{cells}{inside}")));
    let dir = TempDir::new("text-end");
    std::fs::write(dir.file("one.vsdx"), VsdxBuilder::new().page(page).build()).unwrap();
    (opened(&dir.file("one.vsdx")), dir)
}

fn opened(path: &Path) -> Session {
    let mut session = Session::isolated();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    session
}

/// All characters of the first shape, the mark at the end too.
fn characters(w: &Window) -> String {
    let doc = w.state().session().document().unwrap();
    let text = doc.pages.get(0).unwrap().shapes.get(0).unwrap().text.clone().expect("the shape has a text");
    text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.to_string()) } else { None }).collect()
}

/// The text of the first shape with a mark `<n>` where a run of the row `n` starts and the result of each field between braces.
fn marked(doc: &Document) -> String {
    let text = doc.pages.get(0).unwrap().shapes.get(0).unwrap().text.clone();
    let said = |part: &TextPart| match part {
        TextPart::Cp(row) => format!("<{row}>"),
        TextPart::Chars(chars) => chars.to_string(),
        TextPart::Fld { text, .. } => format!("{{{text}}}"),
        _ => String::new(),
    };
    text.iter().flat_map(|text| text.parts.iter()).map(said).collect()
}

fn words(w: &Window) -> String {
    marked(w.state().session().document().unwrap())
}

/// The characters selected, and where the caret stands: `home` is where it stands before the first letter.
fn caret(w: &Window, home: Rect) -> String {
    let (from, to) = w.state().edited_text_selection().expect("the text is open");
    let place = match w.state().edited_text_caret().map(|caret| caret.center() - home.center()) {
        None => "nowhere",
        Some(by) if by.y > 3.0 => "on the next line",
        Some(by) if by.y < -8.0 => "on a line above",
        Some(by) if by.x > 5.0 => "behind the words",
        Some(_) => "before the words",
    };
    format!("{from}..{to} {place}")
}

/// A window on `session` with the text of its first shape open and AutoCorrect off.
fn open(session: Session) -> Window {
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    turn_off(&mut w);
    let id = shape_ids(&w)[0];
    edit(&mut w, id);
    w
}

fn end(w: &mut Window) {
    key(w, Key::End, Modifiers::NONE);
}

fn ctrl_end(w: &mut Window) {
    key(w, Key::End, ctrl());
}

fn enter(w: &mut Window) {
    key(w, Key::Enter, Modifiers::NONE);
}

/// A click to the right of the words in the middle of the first shape, `down` of the way from there to its lower edge.
fn click_beside(w: &mut Window, down: f64) {
    let (x, y, width, height) = frame_of(w, shape_ids(w)[0]);
    click_at(w, x + width / 2.0 + 0.8, y + height / 2.0 * (1.0 - down));
}

/// Does each of `cases` in a window of its own on what `session` gives, and compares all at the end.
#[track_caller]
fn compare(cases: &[Case], session: impl Fn() -> Session) {
    let mut first = open(session());
    key(&mut first, Key::Home, ctrl());
    let home = first.state().edited_text_caret().expect("a caret before the first letter");
    let mut wrong = Vec::new();
    for (what, go, want) in cases {
        let mut w = open(session());
        go(&mut w);
        let stands = caret(&w, home);
        type_text(&mut w, "x");
        close(&mut w);
        let got = format!("{stands}, then {:?}", characters(&w));
        if got != *want {
            wrong.push(format!("{what}\n    is:     {got}\n    wanted: {want}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
}

#[test]
fn the_end_of_a_text_of_a_file_is_behind_its_last_letter() {
    let cases: [Case; 9] = [
        ("End", end, r#"3..3 behind the words, then "onex\n""#),
        ("Ctrl+End", ctrl_end, r#"3..3 behind the words, then "onex\n""#),
        ("the right arrow key", |w| key(w, Key::ArrowRight, Modifiers::NONE), r#"3..3 behind the words, then "onex\n""#),
        ("a click behind the last letter", |w| click_beside(w, 0.0), r#"3..3 behind the words, then "onex\n""#),
        ("a click under the words", |w| click_beside(w, 0.7), r#"3..3 behind the words, then "onex\n""#),
        ("Select All", |w| key(w, Key::A, ctrl()), r#"0..3 behind the words, then "x\n""#),
        (
            "End and Enter",
            |w| {
                end(w);
                enter(w);
            },
            r#"4..4 on the next line, then "one\nx\n""#,
        ),
        (
            "Ctrl+End and Enter",
            |w| {
                ctrl_end(w);
                enter(w);
            },
            r#"4..4 on the next line, then "one\nx\n""#,
        ),
        (
            "a click behind the last letter and Enter",
            |w| {
                click_beside(w, 0.0);
                enter(w);
            },
            r#"4..4 on the next line, then "one\nx\n""#,
        ),
    ];
    compare(&cases, file);
}

#[test]
fn the_end_of_a_text_typed_here_is_behind_its_last_letter() {
    let cases: [Case; 3] = [
        ("End", end, r#"3..3 behind the words, then "onex""#),
        ("a click under the words", |w| click_beside(w, 0.8), r#"3..3 behind the words, then "onex""#),
        (
            "End and Enter",
            |w| {
                end(w);
                enter(w);
            },
            r#"4..4 on the next line, then "one\nx""#,
        ),
    ];
    compare(&cases, || boxed("one", &[]).0);
}

/// Enter and nothing behind it leaves an empty last line, which the shape shows and an edit opened again finds. The last line feed of a text draws nothing, so there are two.
#[test]
fn a_text_that_a_person_ends_with_enter_keeps_its_empty_last_line() {
    for (what, session) in [("a file", file()), ("a text typed here", boxed("one", &[]).0)] {
        let mut w = open(session);
        key(&mut w, Key::End, Modifiers::NONE);
        key(&mut w, Key::Enter, Modifiers::NONE);
        close(&mut w);
        assert_eq!(characters(&w), "one\n\n", "{what}");
        let id = shape_ids(&w)[0];
        edit(&mut w, id);
        assert_eq!(w.state().edited_text(), Some("one\n"), "{what}: the edit opened again");
    }
}

// ---- the file --------------------------------------------------------------------------------------------------------------------------------

fn right(w: &mut Window) {
    key(w, Key::ArrowRight, Modifiers::NONE);
}

fn home(w: &mut Window) {
    key(w, Key::Home, Modifiers::NONE);
}

fn select_all(w: &mut Window) {
    key(w, Key::A, ctrl());
}

/// Does `go` in a text whose end has a format of its own and ends the edit: the shape has the runs `want`, also in the file saved and opened again, where its text is `height` points high.
#[track_caller]
fn edited_and_saved((what, go, want): Case, height: f64) {
    let (session, dir) = file_with(MARKED);
    let mut w = open(session);
    go(&mut w);
    close(&mut w);
    assert_eq!(words(&w), want, "{what}");
    run_command(&mut w, "file.save_as", json!({"path": dir.file("saved.vsdx").to_str().unwrap()}));
    w.rest();
    let mut again = opened(&dir.file("saved.vsdx"));
    assert_eq!(marked(again.document().unwrap()), want, "{what}: saved and opened again");
    let formula = json!({"page": 1, "id": 1, "formula": "TEXTHEIGHT(TheText,Width)-TopMargin-BottomMargin"});
    let points = again.execute("sheet.evaluate", &formula).unwrap()["value"].as_f64().unwrap() * 72.0;
    assert!((points - height).abs() < 0.02, "{what}: {points} points high");
}

/// Each kind of edit in the middle, at the end and of the whole of a text whose end has a format of its own.
#[test]
fn an_edit_of_a_text_of_a_file_keeps_the_end_of_it_and_the_format_of_that() {
    // The last line is as high as the 24 points of the end ask for, 28.8 points, and a line before it is 14.4 points high.
    let cases: [(Case, f64); 6] = [
        (
            (
                "a letter in the middle",
                |w| {
                    home(w);
                    right(w);
                    type_text(w, "x");
                },
                "<0>oxne<1>\n",
            ),
            28.8,
        ),
        (
            (
                "a letter at the end",
                |w| {
                    ctrl_end(w);
                    type_text(w, "x");
                },
                "<0>onex<1>\n",
            ),
            28.8,
        ),
        (
            (
                "Backspace at the end",
                |w| {
                    ctrl_end(w);
                    key(w, Key::Backspace, Modifiers::NONE);
                },
                "<0>on<1>\n",
            ),
            28.8,
        ),
        (
            (
                "a letter in place of all",
                |w| {
                    select_all(w);
                    type_text(w, "x");
                },
                "<0>x<1>\n",
            ),
            28.8,
        ),
        (
            (
                "Enter at the end",
                |w| {
                    ctrl_end(w);
                    enter(w);
                },
                "<0>one\n<1>\n",
            ),
            43.2,
        ),
        (
            (
                "Enter and a letter at the end",
                |w| {
                    ctrl_end(w);
                    enter(w);
                    type_text(w, "x");
                },
                "<0>one\nx<1>\n",
            ),
            43.2,
        ),
    ];
    for (case, height) in cases {
        edited_and_saved(case, height);
    }
}

#[test]
fn a_text_that_is_opened_and_left_with_no_change_leaves_the_drawing_as_it_is() {
    for text in ["one\n", MARKED, "one\n\n", "\n", "one"] {
        let (session, dir) = file_with(text);
        let before = page_xml(&dir.file("one.vsdx"));
        let mut w = open(session);
        let (steps, revision) = (undo_steps(&w), w.state().session().revision());
        ctrl_end(&mut w);
        select_all(&mut w);
        home(&mut w);
        close(&mut w);
        let after = (undo_steps(&w), w.state().session().revision(), w.state().session().is_dirty());
        assert_eq!(after, (steps, revision, false), "{text:?}: no step, no change");
        run_command(&mut w, "file.save_as", json!({"path": dir.file("saved.vsdx").to_str().unwrap()}));
        w.rest();
        assert_eq!(page_xml(&dir.file("saved.vsdx")), before, "{text:?}: the page as the file had it");
    }
}

#[test]
fn an_undo_after_typing_at_the_end_gives_the_text_of_the_file_back() {
    let mut w = open(file_with(MARKED).0);
    let was = words(&w);
    ctrl_end(&mut w);
    type_text(&mut w, "x");
    close(&mut w);
    assert_eq!(words(&w), "<0>onex<1>\n");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(words(&w), was);
    run_command(&mut w, "edit.redo", json!({}));
    assert_eq!(words(&w), "<0>onex<1>\n");
}

// ---- an empty last line, and a line feed alone ------------------------------------------------------------------------------------------------

#[test]
fn of_two_line_feeds_at_the_end_one_starts_an_empty_line_that_the_caret_reaches() {
    let cases: [Case; 3] = [
        ("Ctrl+End", ctrl_end, r#"4..4 on the next line, then "one\nx\n""#),
        ("a click under the words", |w| click_beside(w, 0.7), r#"4..4 on the next line, then "one\nx\n""#),
        ("Select All", select_all, r#"0..4 on the next line, then "x\n""#),
    ];
    compare(&cases, || file_with("one\n\n").0);
    let mut w = open(file_with("one\n\n").0);
    assert_eq!(w.state().edited_text(), Some("one\n"));
    ctrl_end(&mut w);
    key(&mut w, Key::Backspace, Modifiers::NONE);
    assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some("one"), Some((3, 3))), "Backspace on the empty line");
    close(&mut w);
    assert_eq!(characters(&w), "one\n", "the empty line is gone and the end is there");
}

#[test]
fn a_text_of_a_line_feed_alone_is_empty_and_its_first_letter_has_the_format_of_the_end() {
    for (text, want) in [("\n", "x\n"), ("<cp IX=\"0\"/><cp IX=\"1\"/>\n", "<0><1>x\n")] {
        let mut w = open(file_with(text).0);
        assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some(""), Some((0, 0))), "{text:?}");
        type_text(&mut w, "x");
        close(&mut w);
        assert_eq!(words(&w), want, "{text:?}");
    }
}

/// What `go` does to the text `text` of a file: where the caret stands and what is selected after it, and the characters the shape is left with, with nothing more typed and with `x` typed.
fn done(text: &str, go: fn(&mut Window), type_more: bool) -> (Option<(usize, usize)>, String) {
    let mut w = open(file_with(text).0);
    go(&mut w);
    let selected = w.state().edited_text_selection();
    if type_more {
        type_text(&mut w, "x");
    }
    close(&mut w);
    (selected, words(&w))
}

/// Does each of [`ACTIONS`] in `text` with the line feed at its end and without: the same characters are selected, and the shape is left with the same characters and the line feed behind them.
#[track_caller]
fn with_and_without_the_end(text: &str, type_more: bool) {
    let mut wrong = Vec::new();
    for (what, go) in ACTIONS {
        let (selected, plain) = done(text, go, type_more);
        let (selected_too, with_end) = done(&format!("{text}\n"), go, type_more);
        // A text of which nothing is left has no end, and one that a person ends with an empty line has it in both.
        let want = if plain.is_empty() || plain.ends_with('\n') { plain } else { format!("{plain}\n") };
        if (selected_too, &with_end) != (selected, &want) {
            wrong.push(format!("{what}\n    is:     {selected_too:?} {with_end:?}\n    wanted: {selected:?} {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), ACTIONS.len(), wrong.join("\n"));
}

#[test]
fn each_action_leaves_the_same_words_with_and_without_the_line_feed_at_the_end() {
    with_and_without_the_end("one two\nthree", false);
}

#[test]
fn a_letter_typed_after_each_action_goes_to_the_same_place_with_and_without_the_line_feed_at_the_end() {
    with_and_without_the_end("one", true);
}

/// A field put at the end stands before the end of the text, and what is done to the whole text leaves both.
#[test]
fn a_text_that_ends_in_a_field_keeps_its_end_behind_it() {
    let with_field = || {
        let (mut session, id) = boxed("Page \n", &[]);
        session.execute("text.insert_field", &json!({"id": id, "page": 1, "category": "page", "field": "page_number"})).unwrap();
        session
    };
    assert_eq!(marked(with_field().document().unwrap()), "Page {1}\n");
    let cases: [Case; 4] = [
        (
            "a letter in place of the letters",
            |w| {
                select_all(w);
                type_text(w, "x");
            },
            "x{1}\n",
        ),
        (
            "Select All and Delete",
            |w| {
                select_all(w);
                key(w, Key::Delete, Modifiers::NONE);
            },
            "{1}\n",
        ),
        (
            "Backspace at the end",
            |w| {
                ctrl_end(w);
                key(w, Key::Backspace, Modifiers::NONE);
            },
            "Page{1}\n",
        ),
        ("nothing", ctrl_end, "Page {1}\n"),
    ];
    for (what, go, want) in cases {
        let mut w = open(with_field());
        go(&mut w);
        close(&mut w);
        assert_eq!(words(&w), want, "{what}");
    }
}

/// Cut, and Cut and Paste, of the whole of a text that ends in a field leave the same with the line feed behind the field and without.
#[test]
fn a_text_that_ends_in_a_field_is_cut_and_pasted_the_same_with_and_without_the_line_feed_at_its_end() {
    let after = |text: &str, go: fn(&mut Window)| {
        let (mut session, id) = boxed(text, &[]);
        session.execute("text.insert_field", &json!({"id": id, "page": 1, "category": "page", "field": "page_number"})).unwrap();
        let mut w = open(session);
        go(&mut w);
        close(&mut w);
        words(&w)
    };
    for (what, go) in ACTIONS.into_iter().filter(|(what, _)| what.starts_with("Cut")) {
        assert_eq!(after("Page \n", go), format!("{}\n", after("Page ", go)), "{what}");
    }
}

#[test]
fn the_whole_text_is_copied_without_its_end_and_pasted_into_another_shape() {
    let (mut session, _dir) = file_with("one\n");
    let other = session.execute("text.box", &json!({"page": 1, "x": 5.5, "y": 1.5, "text": "two\n"})).unwrap()["id"].as_u64().unwrap();
    let mut w = open(session);
    let (copied, _) = send(&mut w, Event::Copy);
    w.rest();
    assert_eq!(copied, ["one"]);
    close(&mut w);
    edit(&mut w, u32::try_from(other).unwrap());
    ctrl_end(&mut w);
    send(&mut w, Event::Paste(copied.concat()));
    w.rest();
    close(&mut w);
    let doc = w.state().session().document().unwrap();
    let text = doc.pages.get(0).unwrap().shapes.get(1).unwrap().text.clone().unwrap();
    assert_eq!(text.parts, [TextPart::Chars("twoone\n".into())]);
}

// ---- groups, connectors, cells and other files ------------------------------------------------------------------------------------------------

#[test]
fn the_text_of_a_group_and_of_a_connector_ends_behind_its_last_letter_too() {
    let member = shape_with(2, r#" Type="Shape""#, &format!("{}{}", cell("Width", "1"), cell("Height", "1")));
    let group = file_of(r#" Type="Group""#, &format!("<Text>one\n</Text><Shapes>{member}</Shapes>")).0;
    let mut line = diacraft_testkit::fixtures::landscape_session();
    let ends = json!({"page": 1, "from": {"x": 2.0, "y": 4.0}, "to": {"x": 8.0, "y": 4.0}});
    let id = line.execute("connector.add", &ends).unwrap()["id"].as_u64().unwrap();
    line.execute("shape.set_text", &json!({"page": 1, "id": id, "text": "one\n"})).unwrap();
    for (what, session) in [("a group", group), ("a connector", line)] {
        let mut w = open(session);
        end(&mut w);
        type_text(&mut w, "x");
        close(&mut w);
        assert_eq!(characters(&w), "onex\n", "{what}");
    }
}

#[test]
fn the_text_of_a_table_cell_ends_behind_its_last_letter() {
    let (mut w, _, cells, _dir) = table_cells::open();
    edit(&mut w, cells[2]);
    end(&mut w);
    type_text(&mut w, "x");
    close(&mut w);
    assert_eq!(table_cells::words_of(&w, cells[2]), "dx");
}

/// A `.drawio` label ends with no line feed, or with two where its last block is empty, and an `.odg` text with none.
#[test]
fn a_text_of_a_draw_io_or_an_odg_drawing_goes_on_behind_its_last_letter() {
    let drawio = |label: &str| {
        let cell = format!(
            "<mxCell id=\"b\" value=\"{label}\" style=\"whiteSpace=wrap;html=1;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"300\" y=\"300\" width=\"200\" height=\"80\" as=\"geometry\"/></mxCell>"
        );
        let root = format!("<root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cell}</root>");
        format!("<mxfile><diagram id=\"p\" name=\"Page-1\"><mxGraphModel>{root}</mxGraphModel></diagram></mxfile>")
    };
    let odg = |paragraphs: &str| {
        let frame = table_cells::drawing();
        let (start, stop) = (frame.find("<draw:frame").unwrap(), frame.find("</draw:frame>").unwrap() + "</draw:frame>".len());
        let shape = format!("<draw:rect svg:x=\"6cm\" svg:y=\"12cm\" svg:width=\"8cm\" svg:height=\"4cm\">{paragraphs}</draw:rect>");
        format!("{}{shape}{}", &frame[..start], &frame[stop..])
    };
    for (name, bytes, want) in [
        ("a.drawio", drawio("one"), "onex"),
        ("b.drawio", drawio("one&lt;div&gt;&lt;br&gt;&lt;/div&gt;"), "one\nx\n"),
        ("a.fodg", odg("<text:p>one</text:p>"), "onex"),
        ("b.fodg", odg("<text:p>one</text:p><text:p>two</text:p>"), "one\ntwox"),
        ("c.fodg", odg("<text:p>one</text:p><text:p/>"), "onex\n"),
    ] {
        let dir = TempDir::new("text-end-other");
        std::fs::write(dir.file(name), bytes).unwrap();
        let mut w = open(opened(&dir.file(name)));
        ctrl_end(&mut w);
        type_text(&mut w, "x");
        close(&mut w);
        assert_eq!(characters(&w), want, "{name}");
        // A flat drawing is saved as a package.
        let saved = dir.file(&format!("saved-{}", name.replace(".fodg", ".odg")));
        run_command(&mut w, "file.save_as", json!({"path": saved.to_str().unwrap()}));
        w.rest();
        let again = opened(&saved);
        let shape = again.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().text.clone().unwrap();
        let chars: String = shape.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect();
        // A draw.io label says the lines and nothing of the line feed that ends the text.
        let lines = |chars: &str| chars.strip_suffix('\n').unwrap_or(chars).to_owned();
        assert_eq!(lines(&chars), lines(want), "{name}: saved and opened again");
    }
}

/// A text typed here has no line feed at its end, before and after a save.
#[test]
fn a_text_typed_here_goes_on_as_it_was_after_a_save() {
    let mut w = open(boxed("one", &[]).0);
    end(&mut w);
    type_text(&mut w, "x");
    close(&mut w);
    let dir = TempDir::new("text-end-own");
    let path = dir.file("own.vsdx");
    run_command(&mut w, "file.save_as", json!({"path": path.to_str().unwrap()}));
    w.rest();
    let mut again = open(opened(&path));
    assert_eq!(again.state().edited_text(), Some("onex"));
    end(&mut again);
    type_text(&mut again, "y");
    close(&mut again);
    assert_eq!(characters(&again), "onexy");
}
