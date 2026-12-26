use super::*;
use diacraft_engine::{EngineError, OpenProblem};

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
