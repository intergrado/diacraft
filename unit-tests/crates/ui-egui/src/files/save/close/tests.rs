//! What the close questions say of the changes that are not saved is a text of the lookup.

use diacraft_engine::Session;

use super::*;

#[test]
fn what_a_question_says_of_the_changes_is_looked_up() {
    diacraft_i18n::set_language(diacraft_i18n::catalogs().lang("pseudo").expect("a debug build has the pseudo language"));
    let (_, detail) = DiacraftApp::side_question("Stencil1", "");
    assert!(detail.contains('⟦'), "the card of a stencil or a master window: {detail:?}");
    let app = DiacraftApp::new(Session::isolated(), None);
    let of_a_drawing = app.unsaved_changes_words();
    assert!(of_a_drawing.starts_with('⟦'), "the card of a drawing with no kept version: {of_a_drawing:?}");
}
