use super::*;

fn chars(s: &str) -> TextPart {
    TextPart::Chars(s.into())
}

#[test]
fn what_is_put_in_splits_by_the_slot_each_character_reads() {
    let got = stretches_of("é中ش").expect("three stretches");
    assert_eq!(
        got,
        [
            Stretch { slot: FontSlot::Latin, start: 0, end: 1 },
            Stretch { slot: FontSlot::Asian, start: 1, end: 2 },
            Stretch { slot: FontSlot::Complex, start: 2, end: 3 },
        ]
    );
}

#[test]
fn characters_of_one_slot_stand_in_one_stretch_and_common_ones_read_the_latin_slot() {
    let got = stretches_of("ab 1中文").expect("two stretches");
    assert_eq!(got, [Stretch { slot: FontSlot::Latin, start: 0, end: 4 }, Stretch { slot: FontSlot::Asian, start: 4, end: 6 }]);
    assert!(stretches_of("").expect("none").is_empty());
}

#[test]
fn more_stretches_than_one_call_formats_are_refused() {
    let most = "a中".repeat(MAX_FACE_STRETCHES / 2);
    assert_eq!(stretches_of(&most).expect("at the limit").len(), MAX_FACE_STRETCHES);
    assert!(stretches_of(&format!("{most}a")).is_err());
}

#[test]
fn a_character_is_in_the_run_the_last_marker_before_it_names() {
    let parts = [chars("ab"), TextPart::Cp(3), chars("cd"), TextPart::Cp(1), chars("e")];
    assert_eq!([0, 1, 2, 3, 4, 9].map(|at| run_of(&parts, at)), [0, 0, 3, 3, 1, 1]);
    assert_eq!(run_of(&[], 0), 0);
}
