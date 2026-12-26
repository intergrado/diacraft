use super::*;

/// While the sheet has the focus the shortcuts of the commands that change the drawing wait, and undo, redo and the window's own commands stay.
#[test]
fn the_shortcuts_that_change_the_drawing_wait_while_the_sheet_has_the_focus() {
    for id in ["edit.undo", "edit.redo", "file.save", "view.zoomIn", "window.find", "app.about", "tool.pointer"] {
        assert!(shortcut_allowed(id), "{id}");
    }
    for id in ["shape.delete", "edit.selectAll", "clipboard.copy", "clipboard.paste", "shape.group", "arrange.bringToFront", "edit.duplicate"] {
        assert!(!shortcut_allowed(id), "{id}");
    }
}

/// The two commands of the window that change the drawing as their key is pressed wait with the engine's.
#[test]
fn the_window_commands_that_change_the_drawing_wait_too() {
    for id in ["window.insertPage", "window.connectionPointsDo"] {
        assert!(!shortcut_allowed(id), "{id}");
    }
    for id in ["window.pane", "window.textDialog", "window.spelling", "window.search"] {
        assert!(shortcut_allowed(id), "{id}");
    }
}
