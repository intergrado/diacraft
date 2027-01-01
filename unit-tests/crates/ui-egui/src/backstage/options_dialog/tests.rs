use serde_json::json;

use super::*;

#[test]
fn a_refused_ok_moves_to_the_tab_that_shows_the_error() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    app.execute("file.new", &json!({})).expect("a drawing");
    app.open_options_dialog(OptionsTab::CustomizeRibbon);
    if let Some(dialog) = app.ui.options_dialog.as_mut() {
        dialog.min_gap = "not a distance".to_owned();
    }
    app.apply_options_dialog();
    let dialog = app.ui.options_dialog.as_ref().expect("the dialog stays open");
    assert_eq!(dialog.tab, OptionsTab::Advanced, "the tab that shows the refusal opens");
    assert!(dialog.error.is_some());
}
