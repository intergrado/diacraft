//! What the close questions say of the changes that are not saved is a text of the lookup.

use diacraft_engine::Session;

use super::*;

#[test]
fn what_a_question_says_of_the_changes_is_looked_up() {
    diacraft_i18n::set_language(diacraft_i18n::catalogs().lang("pseudo").expect("a debug build has the pseudo language"));
    let app = DiacraftApp::new(Session::isolated(), None);
    let (id, title) = ("file-1".to_owned(), "Stencil1".to_owned());
    for about in [Subject::Stencil { id: id.clone(), title: title.clone() }, Subject::Master { id, title }] {
        let question = app.question_of(&Then::Close, &about);
        assert!(question.heading.contains('⟦') && question.detail.contains('⟦'), "{about:?}: {:?} {:?}", question.heading, question.detail);
    }
    let of_a_drawing = app.unsaved_changes_words();
    assert!(of_a_drawing.starts_with('⟦'), "the card of a drawing with no kept version: {of_a_drawing:?}");
}
