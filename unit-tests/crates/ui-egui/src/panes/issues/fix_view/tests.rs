use diacraft_engine::validate::fixes::fixes;

use super::*;

fn fix(action: &str) -> FixView {
    FixView { action: action.to_owned(), command: String::new(), params: Value::Null }
}

#[test]
fn a_fix_has_the_words_of_its_button() {
    let words = [
        ("delete_connector", "Delete Connector"),
        ("change_to_message_flow", "Change to Message Flow"),
        ("change_to_sequence_flow", "Change to Sequence Flow"),
        ("select_both", "Select Both"),
        ("select_all", "Select All of Them"),
        ("edit_text", "Edit Text"),
        ("create_page", "Create Its Page"),
    ];
    for (action, expected) in words {
        assert_eq!(fix(action).words(), Some(expected), "{action}");
    }
    // An action that this build does not know shows no button.
    assert_eq!(fix("other").words(), None);
}

#[test]
fn every_action_of_the_table_of_fixes_has_words() {
    for (_, rule, held) in fixes() {
        assert!(fix(held.action()).words().is_some(), "{rule}: {}", held.action());
    }
}
