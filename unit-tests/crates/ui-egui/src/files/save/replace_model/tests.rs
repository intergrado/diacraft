use diacraft_engine::file_access::{AutomationRoots, confine_automation, current};

use super::*;

#[test]
fn replace_runs_the_export_again_with_drop_unread() {
    assert_eq!(dropping_unread(json!({"path": "a.bpmn", "pages": "all"})), json!({"path": "a.bpmn", "pages": "all", "drop_unread": true}));
}

#[test]
fn parameters_that_are_no_object_stay_as_they_were() {
    assert_eq!(dropping_unread(json!("a.bpmn")), json!("a.bpmn"));
}

/// The outcome of an export is read in a frame of the window, which is under no roots: the card keeps the roots of the request that asked for the export.
#[test]
fn a_refused_export_raises_the_card_under_the_roots_of_its_request() {
    let folder = std::env::temp_dir();
    let roots = AutomationRoots::new(&[folder.as_path()], &[folder.as_path()]).unwrap().unwrap();
    let scope = confine_automation(Some(&roots), ScopeHandle::capture);
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    let refusal =
        EngineError::RemovesUnread { cmd: "file.export".to_owned(), msg: "no".to_owned(), words: "why".to_owned(), lines: vec!["one".to_owned()] };
    assert!(app.unless_asked_to_replace(&Context::default(), Err(refusal), Path::new("a.bpmn"), (json!({}), scope)).is_none());
    assert!(current().is_none());
    assert!(app.saving.model_scope.clone().run(|| current().is_some()));
}
