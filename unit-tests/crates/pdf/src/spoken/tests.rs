use super::*;

#[test]
fn a_spoken_text_is_one_line_without_control_characters() {
    assert_eq!(spoken("one\ntwo\u{0}three\u{2028}four\tfive", 100), "one two three four five");
    assert_eq!(spoken("\u{feff}Ünïcode 図", 100), " Ünïcode 図");
}

#[test]
fn a_spoken_text_is_cut_at_a_character() {
    assert_eq!(spoken("éàü", 2), "éà");
    assert_eq!(spoken("abc", 0), "");
}
