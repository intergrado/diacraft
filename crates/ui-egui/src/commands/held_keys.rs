//! Which shortcuts still run while a window of its own holds the keyboard: the ShapeSheet, the Help pane or the grid of the External Data window.

/// Whether the shortcut of the command `id` still runs while one of them has the keyboard: files, the window's own commands and views, tools, and undo and redo (the drawing's,
/// whatever made the step). The commands that change the drawing wait: the keys are the holder's. `window.insertPage` and `window.connectionPointsDo` are commands of the
/// window that change the drawing at once, with no box to say yes in, so they wait too.
pub(crate) fn shortcut_allowed(id: &str) -> bool {
    if matches!(id, "window.insertPage" | "window.connectionPointsDo") {
        return false;
    }
    matches!(id, "edit.undo" | "edit.redo") || ["file.", "view.", "window.", "app.", "tool."].iter().any(|prefix| id.starts_with(prefix))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/commands/held_keys/tests.rs"]
mod tests;
