//! A formula that was typed and saved once: the save that writes its value notes what it wrote.

use super::{CASES, Case, FORMS, Form, ROUNDED, changed, without};
use crate::write::plan::write_core::open_bytes;

fn cases() -> impl Iterator<Item = &'static Case> {
    CASES.iter().chain(&ROUNDED)
}

/// The file as one of an older program, which made the stamps of a cell in the save after the one that wrote its formula.
fn without_stamps(bytes: &[u8]) -> Vec<u8> {
    without(bytes, "fp-c-")
}

#[test]
fn a_formula_saved_once_goes_just_when_the_value_is_another() {
    let mut wrong = Vec::new();
    for case in cases() {
        // Whatever the style said before the formula was typed.
        for before in FORMS {
            let saved = case.typed(before, None);
            assert_eq!(case.read(&saved), case.kept(), "{} as it was saved over {before:?}", case.cell);
            // A file says no size of a line end that is not there. So the end that another program adds says one where none was said, and the formula goes for the same size as well.
            let is_of_no_end = before.is_none() && case.cell.ends_with("ArrowSize");
            for now in 0..case.forms.len() {
                let read = case.read(&changed(&saved, case, Some(now), None));
                let stays = now == 0 && !is_of_no_end;
                if read != if stays { case.kept() } else { (None, Some(case.forms[now].1.to_owned())) } {
                    wrong.push(format!("{} {}: over {before:?}, then {now}: {read:?}", case.cell, case.forms[0].1));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// Nothing says of a formula with no stamp what the attribute was, so it stands.
#[test]
fn a_formula_with_no_stamp_stays_whatever_another_program_writes() {
    for case in cases().filter(|case| case.cell != "FillGradientEnabled") {
        let saved = without_stamps(&case.typed(Some(0), None));
        for now in [Some(0), Some(1)] as [Form; 2] {
            assert_eq!(case.read(&changed(&saved, case, now, None)), case.kept(), "{} then {now:?}", case.cell);
        }
    }
}

#[test]
fn a_second_save_of_the_same_drawing_is_the_file_itself() {
    for case in cases() {
        for bytes in [case.typed(Some(0), None), case.typed(None, Some(1)), without_stamps(&case.typed(Some(0), None))] {
            let again = case.saved(open_bytes(bytes.clone()), |_| ());
            assert!(again == bytes, "{} is another file after a save with no edit", case.cell);
        }
    }
}
