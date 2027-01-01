//! Which action formulas run.

use super::{ADD_ONS, Effect, MACROS, NOT_FROM_A_MENU, Reason, Runs, runs};

fn of(text: &str) -> Result<Runs, Reason> {
    runs(&diacraft_formula::parse(text), &mut 10_000)
}

#[test]
fn a_formula_that_sets_cells_runs_wherever_the_call_stands() {
    for text in [
        "SETF(GETREF(User.n),1)",
        "=setf(getref(User.n),1)",
        "SETF(GETREF(Width),3)+SETF(GETREF(Height),2)&SETF(\"User.n\",\"1\")",
        "IF(User.n>3,SETF(GETREF(User.n),1),0)",
        "MAX(1,-SETF(GETREF(User.n),1))",
        "SETF(GETREF(User.n),1)+DOCMD(1312)",
        "DOCMD(1058)&SETF(GETREF(User.n),1)",
        // Text is no call.
        "SETF(GETREF(User.n),\"RUNADDON(1)\")",
    ] {
        assert_eq!(of(text), Ok(Runs::Cells), "{text}");
    }
}

#[test]
fn a_formula_that_is_one_known_command_runs_it() {
    for (text, effect) in [
        ("DOCMD(1312)", Effect::ShapeData),
        ("docmd(1057)", Effect::FlipVertical),
        ("=DOCMD( 1058 )", Effect::FlipHorizontal),
        ("DOCMD(1045)", Effect::BringForward),
        ("DOCMD(1046)", Effect::BringToFront),
        ("DOCMD(1047)", Effect::SendBackward),
        ("DOCMD(1048)", Effect::SendToBack),
    ] {
        assert_eq!(of(text), Ok(Runs::Command(effect)), "{text}");
    }
    // White space is no part of a formula, however much there is.
    assert_eq!(of(&format!("DOCMD(1312){}", " ".repeat(100_000))), Ok(Runs::Command(Effect::ShapeData)));
}

/// The call that opens a group's window runs as the whole formula, in either spelling and any letter case, and never beside anything else.
#[test]
fn the_call_that_opens_the_window_of_a_group_runs_alone() {
    for text in ["OPENGROUPWIN()", "=openGroupWin()", "_OPENGROUPWIN()"] {
        assert_eq!(of(text), Ok(Runs::Command(Effect::GroupWindow)), "{text}");
    }
    for text in [
        "OPENGROUPWIN(1)",
        "Sheet.2!OPENGROUPWIN()",
        "1+OPENGROUPWIN()",
        "SETF(GETREF(User.n),1)+OPENGROUPWIN()",
        "DOCMD(1312)+OPENGROUPWIN()",
        "HYPERLINK(\"x\")+OPENGROUPWIN()",
    ] {
        assert_eq!(of(text), Err(Reason::NotFromAMenu("OPENGROUPWIN")), "{text}");
    }
    assert_eq!(of("OPENGROUPWIN()+RUNADDON(\"x\")"), Err(Reason::AddOn));
}

/// A call of code anywhere in the formula keeps all of it from running, in a branch that would not be reached too.
#[test]
fn a_call_of_outside_code_anywhere_keeps_the_whole_formula_from_running() {
    for (names, reason) in [(&ADD_ONS[..], Reason::AddOn), (&MACROS[..], Reason::Macro)] {
        for name in names {
            for text in [
                format!("{name}(\"x\")"),
                format!("SETF(GETREF(User.n),1)+{}(\"x\")", name.to_ascii_lowercase()),
                format!("IF(FALSE,{name}(\"x\"),SETF(GETREF(User.n),1))"),
                format!("SETF(GETREF(User.n),_{name}(\"x\"))"),
                format!("SETF(GETREF({name}(1)!Width),1)"),
                format!("SETF(GETREF(User.n),LISTSHEETREF({name}(1))!Width)"),
                format!("SETF(GETREF(User.n),1)+Sheet.2!{name}(\"x\")"),
            ] {
                assert_eq!(of(&text), Err(reason), "{text}");
            }
        }
    }
    assert_eq!(of("CALLTHIS(\"x\")+RUNADDON(\"x\")+HYPERLINK(\"y\")"), Err(Reason::AddOn), "an add-on is said before the others");
}

#[test]
fn the_other_functions_that_act_are_named_in_the_reason() {
    for name in NOT_FROM_A_MENU {
        for text in [format!("{name}(\"x\")"), format!("SETF(GETREF(User.n),1)+_{name}(\"x\")")] {
            let why = of(&text).unwrap_err();
            assert_eq!(why, Reason::NotFromAMenu(name), "{text}");
            assert!(why.words().contains(name), "{}", why.words());
        }
    }
}

#[test]
fn a_command_with_no_number_written_out_does_not_run() {
    for argument in ["", ",", "1,2", "-1", "1.5", "1312 in", "\"1312\"", "Width", "4294967296", "1e400", "1312+0"] {
        for text in [format!("DOCMD({argument})"), format!("SETF(GETREF(User.n),1)+DOCMD({argument})")] {
            assert!(matches!(of(&text), Err(Reason::CommandNotWrittenOut | Reason::NoEffect)), "{text}: {:?}", of(&text));
        }
    }
    assert_eq!(of("Sheet.1!DOCMD(1312)+SETF(GETREF(User.n),1)"), Err(Reason::CommandNotWrittenOut));
    assert_eq!(of("DOCMD(64999)"), Err(Reason::UnknownCommand(64_999)));
    assert_eq!(of("SETF(GETREF(User.n),1)+DOCMD(64999)"), Err(Reason::UnknownCommand(64_999)));
}

#[test]
fn a_formula_that_sets_nothing_does_not_run() {
    for text in [
        "1",
        "DOCMD",
        "DOCMD(1312)+0",
        "-DOCMD(1312)",
        "IF(1,DOCMD(1312))",
        "\"DOCMD(1312)\"",
        "\"SETF(1,2)\"",
        "NOT(Actions.Go.Action)",
        "SETF(",
        "Width*2",
    ] {
        assert_eq!(of(text), Err(Reason::NoEffect), "{text}");
    }
}

/// The walk is bounded by what the menu has left, and what it looked at is taken off.
#[test]
fn a_formula_past_what_the_menu_may_look_at_does_not_run() {
    let formula = diacraft_formula::parse("SETF(GETREF(User.n),1)+SETF(GETREF(User.n),2)");
    let mut left = 100;
    assert_eq!(runs(&formula, &mut left), Ok(Runs::Cells));
    let used = 100 - left;
    assert!(used > 0 && used <= formula.node_count(), "{used}");
    let mut left = used - 1;
    assert_eq!((runs(&formula, &mut left), left), (Err(Reason::TooLong), 0));
}

/// No reason quotes the file: its add-on, its macro, its address and its rows are in none of them.
#[test]
fn a_reason_holds_no_text_of_the_file() {
    for text in
        ["RUNADDON(\"Quorlet\")", "CALLTHIS(\"Quorlet\")", "HELP(\"Quorlet\")", "DOCMD(User.Quorlet)", "User.Quorlet", "Quorlet(1)", "\"Quorlet\""]
    {
        let words = of(text).unwrap_err().words();
        assert!(!words.contains("Quorlet") && !words.is_empty(), "{text}: {words}");
    }
}
