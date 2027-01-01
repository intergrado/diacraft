use super::*;

#[test]
fn a_code_typed_while_a_new_face_is_read_is_taken_when_the_face_lacks_the_character_chosen_before() {
    let mut dialog = SymbolDialog::new(1, 1, None, false, "New".to_owned());
    dialog.choose('\u{20ac}');
    dialog.code = "41".to_owned();
    dialog.code_edited = true;
    dialog.code_wanted = true;
    dialog.settle(&FaceData::empty());
    assert_eq!(dialog.code, "41", "the typed code is kept");
    assert_eq!(dialog.note.as_deref(), Some("U+0041 is not in New"), "the typed code is taken and says why it went nowhere");
    assert_eq!(dialog.selected, None, "the character chosen before is let go");
}
