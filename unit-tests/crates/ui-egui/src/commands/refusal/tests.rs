use super::*;
use crate::app::DiacraftApp;
use diacraft_engine::{EngineError, OpenProblem, Session};

/// Words that a program or a file may put where a reason is, the marks of the names among them.
const PIECES: [&str; 14] = [
    "the page is locked",
    "`",
    "``",
    "\"",
    ": ",
    " failed: ",
    "(`",
    "`) failed: ",
    "invalid parameters for `",
    "command `",
    "\u{e9}t\u{e9}",
    "\n",
    "x.y",
    " ",
];

const GERMAN: &str = "@msg\tthe page has no shapes\tdie Seite hat keine Shapes\n\
    @msg\tshape {name} is locked\tist das Shape {name} gesperrt?\n";

const CHINESE: &str = "@msg\tthe page has no shapes\t页面没有形状\n@msg\tshape {name} is locked\t形状 {name} 已锁定。\n";

const NAMED_GERMAN: &str = "@msg\tadd the row first (sheet.add_row)\tzuerst die Zeile hinzufügen (sheet.add_row)\n\
    @msg\tthe page has no shapes\tdie Seite hat keine Shapes\n";

const NAMED_JAPANESE: &str = "@msg\tNothing was written. Undo the change (edit.undo) to save into this file.\t何も書き込みませんでした。このファイルに保存するには、変更を元に戻してください（edit.undo）。\n";

fn failed(cmd: &str, msg: &str) -> EngineError {
    EngineError::Failed { cmd: cmd.to_owned(), msg: msg.to_owned() }
}

fn bad(cmd: &str, msg: &str) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.to_owned() }
}

/// What `command.batch` answers when its step `index`, the command `id`, refused with `inner`.
fn batched(index: usize, id: &str, inner: &EngineError) -> EngineError {
    failed("command.batch", &format!("batch step {index} (`{id}`) failed: {inner}"))
}

#[test]
fn a_plain_refusal_is_its_reason_as_a_sentence() {
    assert_eq!(refusal_words(&failed("shape.move", "the page is locked")), "The page is locked.");
    assert_eq!(refusal_reason(&failed("shape.move", "the page is locked")), "the page is locked");
}

#[test]
fn a_bad_parameter_is_its_reason() {
    assert_eq!(refusal_words(&bad("page.size", "`width` must be more than nothing")), "`width` must be more than nothing.");
    assert_eq!(refusal_words(&bad("shape.alt_text", "the title is too long")), "The title is too long.");
}

#[test]
fn a_step_of_a_batch_loses_the_step_and_the_command() {
    let step = batched(0, "shape.move", &failed("shape.move", "the page is locked"));
    assert_eq!(refusal_words(&step), "The page is locked.");
    let step = batched(2, "shape.alt_text", &bad("shape.alt_text", "shape 4 is on layer 1 (\"Held\"), which is locked"));
    assert_eq!(refusal_words(&step), "Shape 4 is on layer 1 (\"Held\"), which is locked.");
    let step = batched(1, "shape.move", &EngineError::Disabled { cmd: "shape.move".to_owned(), reason: "no document open".to_owned() });
    assert_eq!(refusal_words(&step), "No document open.");
}

#[test]
fn a_batch_inside_a_batch_loses_every_name() {
    let inner = batched(1, "shape.move", &failed("shape.move", "the page is locked"));
    let outer = batched(0, "command.batch", &inner);
    assert_eq!(refusal_words(&outer), "The page is locked.");
}

#[test]
fn a_step_of_a_layer_change_loses_the_list_the_place_and_both_commands() {
    let inner = failed("layer.set", "the name is there already");
    let step = failed("layer.apply", &format!("`set` entry 0 failed: {inner}"));
    assert_eq!(refusal_words(&step), "The name is there already.");
    assert_eq!(refusal_words(&batched(0, "layer.apply", &step)), "The name is there already.");
    assert_eq!(without_names(&step.to_string()), "the name is there already", "for a sentence that holds it");
}

#[test]
fn the_names_are_taken_off_no_more_than_four_times() {
    let mut said = "`a.b` failed: `a.b` failed: `a.b` failed: `a.b` failed: `a.b` failed: the page is locked".to_owned();
    assert_eq!(refusal_reason(&failed("x", &said)), "`a.b` failed: the page is locked");
    said.insert_str(0, "`a.b` failed: ");
    assert_eq!(refusal_reason(&failed("x", &said)), "`a.b` failed: `a.b` failed: the page is locked");
}

#[test]
fn a_command_that_is_not_known_keeps_its_name_for_the_name_is_the_reason() {
    let unknown = EngineError::UnknownCommand("no.such".to_owned());
    assert_eq!(refusal_words(&unknown), "Unknown command `no.such`.");
    assert_eq!(refusal_words(&batched(0, "no.such", &unknown)), "Unknown command `no.such`.");
}

#[test]
fn a_stencil_that_has_not_come_yet_is_said_in_its_own_words() {
    let waiting = EngineError::NotLoaded {
        cmd: "shape.drop".to_owned(),
        stencil: "arrows".to_owned(),
        msg: "the Arrow Shapes stencil is not loaded yet".to_owned(),
    };
    assert_eq!(refusal_words(&waiting), "The Arrow Shapes stencil is not loaded yet.");
    let missing = EngineError::StencilUnavailable {
        cmd: "shape.drop".to_owned(),
        stencil: "arrows".to_owned(),
        msg: "Arrow Shapes could not be had".to_owned(),
    };
    assert_eq!(refusal_words(&batched(0, "shape.drop", &missing)), "Arrow Shapes could not be had.");
}

#[test]
fn a_reason_that_holds_failed_comes_out_whole() {
    let file = failed("file.save", "the file \"a failed: b.vsdx\" could not be written: the disk is full");
    assert_eq!(refusal_words(&file), "The file \"a failed: b.vsdx\" could not be written: the disk is full.");
    let system = failed("file.save", "the system said: write failed: no space left");
    assert_eq!(refusal_words(&system), "The system said: write failed: no space left.");
    assert_eq!(refusal_words(&batched(0, "file.save", &system)), "The system said: write failed: no space left.");
}

#[test]
fn a_reason_in_backticks_or_quotes_stands_as_it_is_written() {
    assert_eq!(refusal_words(&failed("sheet.set_cell", "`Width` is guarded")), "`Width` is guarded.");
    assert_eq!(refusal_words(&failed("layer.add", "\"notes\" is the name of a layer already")), "\"notes\" is the name of a layer already.");
}

#[test]
fn a_reason_that_begins_with_the_name_of_a_file_keeps_its_letters() {
    assert_eq!(refusal_words(&failed("data.preview", "absent.xlsx: there is no such file")), "absent.xlsx: there is no such file.");
    assert_eq!(refusal_words(&failed("data.preview", "my list.diacraft: not a list")), "my list.diacraft: not a list.");
    // No file's name: words that end in a colon, a stop in the middle of a sentence and an ending that is none.
    assert_eq!(refusal_words(&failed("file.save", "the disk said: no room")), "The disk said: no room.");
    assert_eq!(refusal_words(&failed("file.save", "it stopped. why: no room")), "It stopped. why: no room.");
    assert_eq!(refusal_words(&failed("file.save", "a.verylongending: no room")), "A.verylongending: no room.");
}

#[test]
fn no_full_stop_follows_a_mark() {
    for said in ["Save the drawing first.", "Which page?", "Stop!", "Choose one of these:", "Wait\u{2026}"] {
        assert_eq!(refusal_words(&failed("x", said)), said);
    }
}

#[test]
fn a_reason_that_is_empty_gives_the_whole_error() {
    for said in ["", "   "] {
        let error = failed("shape.move", said);
        assert_eq!(refusal_reason(&error), error.to_string());
        assert!(refusal_words(&error).contains("`shape.move` failed"), "{}", refusal_words(&error));
    }
    let step = batched(0, "shape.move", &failed("shape.move", ""));
    assert_eq!(refusal_reason(&step), step.to_string(), "nothing is ever silent");
}

#[test]
fn a_bug_is_told_with_its_name_and_its_report() {
    let bug = EngineError::Internal { cmd: "shape.move".to_owned(), msg: "no such row".to_owned() };
    let said = refusal_words(&bug);
    assert!(said.starts_with("Internal error in `shape.move`: no such row"), "{said}");
    assert!(said.contains("please report this bug"), "{said}");
}

#[test]
fn the_other_refusals_say_their_own_words() {
    let words = "the page is too large to recalculate".to_owned();
    let cmd = "shape.move".to_owned();
    let cases = [
        EngineError::PastSteps { cmd: cmd.clone(), msg: words.clone() },
        EngineError::CannotOpen { cmd: cmd.clone(), problem: OpenProblem::Damaged, refusal: None, msg: words.clone() },
        EngineError::ChangedOnDisk { cmd: cmd.clone(), msg: words.clone() },
        EngineError::MacrosNotAllowed { cmd: cmd.clone(), msg: words.clone() },
        EngineError::RemovesUnread { cmd: cmd.clone(), msg: words.clone(), words: String::new(), lines: Vec::new() },
        EngineError::FlowForbidden { cmd: cmd.clone(), reason: "r", kind: "sequence", from: None, to: None, msg: words.clone() },
        EngineError::Disabled { cmd, reason: words.clone() },
    ];
    for error in cases {
        assert_eq!(refusal_words(&error), "The page is too large to recalculate.", "{error:?}");
    }
}

#[test]
fn a_refusal_made_into_text_is_read_the_same() {
    let step = batched(0, "shape.move", &failed("shape.move", "the page is locked"));
    assert_eq!(said_words(&step.to_string()), "The page is locked.");
    assert_eq!(said_words("no document open"), "No document open.");
    assert_eq!(said_words("`x.y` failed: "), "`x.y` failed:");
}

#[test]
fn every_text_gives_words_and_no_step_of_a_batch() {
    let mut texts = vec![String::new()];
    for a in PIECES {
        for b in PIECES {
            for c in PIECES {
                texts.push(format!("{a}{b}{c}"));
            }
        }
    }
    for text in &texts {
        let plain = failed("shape.move", text);
        let once = batched(0, "shape.move", &plain);
        let twice = batched(1, "command.batch", &once);
        for error in [plain, once, twice] {
            let said = refusal_words(&error);
            assert!(!said.is_empty(), "{error:?}");
            // The reason may be empty once its names are gone: then the whole error is said, so that nothing is silent.
            if refusal_reason(&error) != error.to_string() && !text.contains("batch step") {
                assert!(!said.contains("batch step"), "{error:?} gave {said:?}");
            }
        }
        assert!(!said_words(text).is_empty(), "{text:?}");
    }
}

/// Shows the texts of `catalog` in the language `code` from now on (nextest runs each test in a process of its own).
fn show(code: &str, catalog: &str) {
    let catalogs = diacraft_i18n::install(diacraft_i18n::Catalogs::from_owned(code, catalog));
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
    diacraft_i18n::set_language(catalogs.lang(code).unwrap());
}

#[test]
fn a_refusal_is_looked_up_after_its_names_are_gone_and_before_it_is_a_sentence() {
    show("de", GERMAN);
    let step = batched(1, "shape.move", &failed("shape.move", "the page has no shapes"));
    assert_eq!(refusal_words(&step), "Die Seite hat keine Shapes.");
    assert_eq!(refusal_reason(&step), "die Seite hat keine Shapes", "for a sentence that holds it");
    assert_eq!(said_words(&step.to_string()), "Die Seite hat keine Shapes.");
}

#[test]
fn a_translation_that_ends_with_a_mark_gets_no_other_and_its_name_stays() {
    show("de", GERMAN);
    assert_eq!(refusal_words(&failed("x", "shape Pump 3 is locked")), "Ist das Shape Pump 3 gesperrt?");
}

#[test]
fn a_translation_without_capitals_ends_with_the_mark_of_its_script() {
    show("zh-hans", CHINESE);
    assert_eq!(refusal_words(&failed("x", "the page has no shapes")), "页面没有形状。");
    assert_eq!(refusal_words(&failed("x", "shape Pump 3 is locked")), "形状 Pump 3 已锁定。");
}

#[test]
fn a_program_gets_the_english_words_in_any_language() {
    show("de", GERMAN);
    let error = failed("shape.move", "the page has no shapes");
    assert_eq!(english_reason(&error), "the page has no shapes");
    assert_eq!(english_words(&error), "The page has no shapes.");
}

#[test]
fn a_refusal_with_no_row_stays_english() {
    show("de", GERMAN);
    assert_eq!(refusal_words(&failed("x", "the disk is full")), "The disk is full.");
}

/// Two kinds of refusal that Paste Special meets, one of them with a sentence of its own.
#[test]
fn a_command_that_is_off_and_one_past_its_steps_are_said_by_their_reason() {
    let off = EngineError::Disabled { cmd: "x".to_owned(), reason: "Ünïcødé first.".to_owned() };
    assert_eq!(refusal_words(&off), "Ünïcødé first.");
    let past = EngineError::PastSteps { cmd: "edit.paste".to_owned(), msg: "the page is too large to recalculate".to_owned() };
    assert_eq!(refusal_words(&past), "The page is too large to recalculate.");
}

/// A window on a drawing of nothing, as it stands when it starts a frame: the words it says are in its language.
fn window() -> DiacraftApp {
    let mut app = DiacraftApp::new(Session::isolated(), None);
    app.follow_display_language();
    app
}

/// Every command id there is: the engine's and the window's.
fn command_ids() -> Vec<&'static str> {
    diacraft_engine::command_specs().iter().map(|c| c.id).chain(crate::commands::ui_commands().map(|c| c.id)).collect()
}

/// The names of commands that stand between brackets in `words`, of the Latin writing or of Chinese and Japanese.
fn bracketed_names<'a>(words: &'a str, ids: &[&str]) -> Vec<&'a str> {
    words
        .split(['(', '\u{ff08}'])
        .skip(1)
        .filter_map(|after| after.split([')', '\u{ff09}']).next())
        .flat_map(|inside| inside.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.')))
        .map(|word| word.trim_end_matches('.'))
        .filter(|word| ids.contains(word))
        .collect()
}

#[test]
fn a_name_in_brackets_is_not_said_to_a_person() {
    let _app = window();
    let cases = [
        ("Undo the change (edit.undo) to save as an .odg", "Undo the change to save as an .odg."),
        (
            "shape 4 is a container of a design, which is not ungrouped; use Disband Container (container.disband) to take the frame away",
            "Shape 4 is a container of a design, which is not ungrouped; use Disband Container to take the frame away.",
        ),
        ("choose a container style for it first (`container.style`)", "Choose a container style for it first."),
        ("add the row first (sheet.add_row)", "Add the row first."),
        (
            "add the row first (sheet.add_row), after its section (the section is not there either: sheet.add_section)",
            "Add the row first, after its section (the section is not there either).",
        ),
        ("take the data graphic off instead (No Data Graphic, data_graphic.remove)", "Take the data graphic off instead (No Data Graphic)."),
        ("give shapes a data graphic first (Data, Data Graphics, or data_graphic.apply)", "Give shapes a data graphic first (Data, Data Graphics)."),
        ("tie it to a shape first (drag its handle onto one, or callout.attach)", "Tie it to a shape first (drag its handle onto one)."),
        ("no stencil `x` is open (see stencil.list; stencil.open opens a file)", "No stencil `x` is open."),
        ("there is no data graphic called `x` (data_graphic.list lists them)", "There is no data graphic called `x`."),
        ("rows are made by the comments (comment.add), not here", "Rows are made by the comments, not here."),
        ("(edit.undo) takes it back", "Takes it back."),
    ];
    for (engine, person) in cases {
        let error = failed("shape.move", engine);
        assert_eq!(refusal_words(&error), person, "{engine}");
        assert_eq!(said_words(&error.to_string()), person, "{engine}");
        assert_eq!(english_reason(&error), engine, "a program keeps the names: {engine}");
    }
    // Brackets that name no command stay, with what they hold.
    for said in [
        "3 shapes (and 2 more) are locked",
        "see x.y (x.y) for it",
        "choose one in Design (Backgrounds) first",
        "the file (.odg) is read-only",
        "() ()",
    ] {
        assert_eq!(refusal_reason(&failed("shape.move", said)), said);
    }
}

#[test]
fn the_window_says_no_name_wherever_it_looks_a_reason_up() {
    let mut app = window();
    let error = failed("edit.undo", "Nothing was written. Undo the change (edit.undo) to save into this file.");
    app.say_failure(&error);
    assert_eq!(app.notice(), Some("Nothing was written. Undo the change to save into this file."), "the message bar");
    assert_eq!(diacraft_i18n::reason("add the row first (sheet.add_row)"), "add the row first", "a dialog and a tip");
    assert!(error.to_string().contains("(edit.undo)"), "the control channel: {error}");
}

#[test]
fn a_translation_loses_the_name_after_it_is_found() {
    let _app = window();
    show("de", NAMED_GERMAN);
    assert_eq!(refusal_words(&failed("x", "add the row first (sheet.add_row)")), "Zuerst die Zeile hinzufügen.");
    // A note of several sentences is looked up part by part, and no part keeps a name.
    let joined = failed("x", "add the row first (sheet.add_row); the page has no shapes");
    assert_eq!(refusal_reason(&joined), "zuerst die Zeile hinzufügen; die Seite hat keine Shapes");
    let half = failed("x", "add the row first (sheet.add_row); the disk is full");
    assert_eq!(refusal_reason(&half), "add the row first; the disk is full", "a part with no row keeps the whole in English");
}

#[test]
fn a_translation_in_chinese_or_japanese_brackets_loses_the_name_too() {
    let _app = window();
    show("ja", NAMED_JAPANESE);
    let error = failed("edit.undo", "Nothing was written. Undo the change (edit.undo) to save into this file.");
    assert_eq!(refusal_words(&error), "何も書き込みませんでした。このファイルに保存するには、変更を元に戻してください。");
}

/// Every sentence of the list of sentences to translate that names a command between brackets, and every translation of them: a person reads none of the names.
#[test]
fn every_command_a_refusal_names_is_gone_from_what_a_person_reads() {
    let _app = window();
    let ids = command_ids();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/app");
    let source = std::fs::read_to_string(format!("{root}/source.tsv")).unwrap();
    let mut named = std::collections::BTreeSet::new();
    let mut sentences = std::collections::BTreeSet::new();
    for row in source.lines().filter(|row| row.starts_with("@msg\t") || row.starts_with("@plural\t")) {
        let english = row.split('\t').nth(1).unwrap();
        let names = bracketed_names(english, &ids);
        if !names.is_empty() {
            named.extend(names);
            sentences.insert(english);
        }
    }
    for must in ["edit.undo", "edit.redo", "container.disband", "page.design_background", "callout.detach", "sheet.add_row", "stencil.list"] {
        assert!(named.contains(must), "{must} is not named by any sentence: {named:?}");
    }
    let mut said = Vec::new();
    for english in &sentences {
        for part in english.split('|') {
            said.push(diacraft_i18n::reason(part).into_owned());
        }
    }
    let catalogs: Vec<_> = std::fs::read_dir(format!("{root}/locales")).unwrap().map(|entry| entry.unwrap().path().join("diacraft.tsv")).collect();
    assert!(catalogs.len() >= 8, "{catalogs:?}");
    for catalog in &catalogs {
        for row in std::fs::read_to_string(catalog).unwrap().lines() {
            let mut fields = row.split('\t').skip(1);
            if let (Some(english), Some(translated)) = (fields.next(), fields.next())
                && sentences.contains(english)
            {
                said.extend(translated.split('|').map(|part| diacraft_i18n::reason(part).into_owned()));
            }
        }
    }
    assert!(said.len() > sentences.len() * catalogs.len(), "{} sentences, {} catalogs, {} said", sentences.len(), catalogs.len(), said.len());
    let left: Vec<&String> = said.iter().filter(|words| !bracketed_names(words, &ids).is_empty()).collect();
    assert!(left.is_empty(), "{left:#?}");
}
