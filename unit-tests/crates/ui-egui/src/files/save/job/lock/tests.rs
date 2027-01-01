use super::*;

#[test]
fn what_changes_the_drawing_waits_for_the_save() {
    for id in [
        "shape.drop",
        "page.add",
        "edit.undo",
        "edit.redo",
        "command.batch",
        "document.run",
        "bpmn.resource_add",
        "window.settings.set",
        "file.save",
        "file.save_as",
        "clipboard.paste",
        "tool.rectangle",
    ] {
        assert!(is_held(id), "{id} waits");
    }
}

#[test]
fn what_leaves_the_drawing_alone_goes_on() {
    for id in
        ["document.inspect", "file.export", "edit.copy", "view.zoomIn", "window.showView", "window.openDrawing", "tool.pointer", "nothing.known"]
    {
        assert!(!is_held(id), "{id} goes on");
    }
}

/// Every key that works beside a save is the key of a command that is there.
#[test]
fn the_keys_beside_a_save_are_of_known_commands() {
    for id in BESIDE_A_SAVE {
        assert!(find_command(id).is_some() || crate::commands::find_ui_command(id).is_some(), "{id}");
        assert!(!is_held(id), "{id} is not refused");
    }
}
