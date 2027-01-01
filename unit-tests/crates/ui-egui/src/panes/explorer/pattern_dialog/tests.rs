use super::*;

fn draft(name: &str, kind: PatternUse, mode: &'static str, scaled: bool) -> Draft {
    Draft { name: name.to_owned(), kind, mode, scaled }
}

fn dialog(pattern: Option<Draft>, draft: Draft) -> PatternDialog {
    PatternDialog { pattern: pattern.map(|was| (7, was)), draft, focus: false, error: None }
}

#[test]
fn a_new_pattern_sends_all_that_was_chosen_and_no_empty_name() {
    let sent = dialog(None, draft("  ", PatternUse::Line, "once", true)).request();
    assert_eq!(sent, Some(("pattern.new", json!({"kind": "line", "mode": "once", "scaled": true}))));
    let sent = dialog(None, draft(" Dots ", PatternUse::Fill, "repeated", false)).request();
    assert_eq!(sent, Some(("pattern.new", json!({"kind": "fill", "mode": "repeated", "scaled": false, "name": "Dots"}))));
}

#[test]
fn properties_send_what_changed_alone() {
    let was = draft("Dots", PatternUse::Fill, "centered", false);
    assert_eq!(dialog(Some(was.clone()), was.clone()).request(), None);
    let sent = dialog(Some(was.clone()), Draft { scaled: true, ..was.clone() }).request();
    assert_eq!(sent, Some(("pattern.properties", json!({"pattern": 7, "scaled": true}))));
    // Another type goes with the way it covers, which is the new type's.
    let mut open = dialog(Some(was.clone()), was);
    open.choose_kind(PatternUse::End);
    assert_eq!(open.request(), Some(("pattern.properties", json!({"pattern": 7, "kind": "line_end", "mode": "turned"}))));
}

/// The words of the ways are those that the engine takes, for every type.
#[test]
fn every_way_of_the_dialog_is_one_that_the_engine_takes() {
    let mut session = diacraft_engine::Session::isolated();
    session.execute("file.new", &json!({})).unwrap();
    for (kind, _, modes) in TYPES {
        for (mode, _) in modes {
            let made = session.execute("pattern.new", &json!({"kind": kind.word(), "mode": mode})).unwrap();
            assert_eq!((&made["kind"], &made["mode"]), (&json!(kind.word()), &json!(mode)));
        }
    }
}
