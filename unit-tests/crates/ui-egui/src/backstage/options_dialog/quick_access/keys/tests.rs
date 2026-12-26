use super::*;

#[test]
fn the_keys_move_within_the_list_and_stop_at_its_ends() {
    assert_eq!(moved(Key::ArrowDown, Some(0), 3, 8), Some(1));
    assert_eq!(moved(Key::ArrowDown, Some(2), 3, 8), Some(2));
    assert_eq!(moved(Key::ArrowUp, Some(0), 3, 8), Some(0));
    assert_eq!(moved(Key::Home, Some(2), 3, 8), Some(0));
    assert_eq!(moved(Key::End, Some(0), 3, 8), Some(2));
    assert_eq!(moved(Key::PageDown, Some(1), 30, 8), Some(9));
    assert_eq!(moved(Key::PageUp, Some(9), 30, 8), Some(1));
    assert_eq!(moved(Key::PageDown, Some(29), 30, usize::MAX), Some(29));
}

#[test]
fn with_no_row_chosen_end_takes_the_last_and_the_others_the_first() {
    assert_eq!(moved(Key::End, None, 3, 8), Some(2));
    assert_eq!(moved(Key::ArrowDown, None, 3, 8), Some(0));
    assert_eq!(moved(Key::ArrowUp, None, 3, 8), Some(0));
}

#[test]
fn an_empty_list_and_another_key_move_nothing() {
    assert_eq!(moved(Key::Home, None, 0, 8), None);
    assert_eq!(moved(Key::A, Some(1), 3, 8), None);
}

#[test]
fn a_letter_goes_to_the_next_name_that_starts_with_it_and_goes_round() {
    let names = ["Bold", "copy", "Cut", "Italic"];
    assert_eq!(next_starting(&names, None, "c"), Some(1));
    assert_eq!(next_starting(&names, Some(1), "C"), Some(2));
    assert_eq!(next_starting(&names, Some(2), "c"), Some(1));
    assert_eq!(next_starting(&names, Some(3), "i"), Some(3), "the only one stays chosen");
    assert_eq!(next_starting(&names, Some(0), "x"), None);
    assert_eq!(next_starting(&names, Some(0), ""), None);
    assert_eq!(next_starting(&[], None, "c"), None);
    assert_eq!(next_starting(&names, Some(usize::MAX), "b"), Some(0));
}
