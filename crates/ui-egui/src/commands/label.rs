//! The name of a command, of a menu and of a step of the undo history in the window's language. The names in the engine, in `engine.commands` and in files stay English.

use crate::window::i18n::ribbon_label_in;

/// The context of those rows in a catalog.
pub(crate) const COMMAND: &str = "command";

/// `label`, the English name, in the window's language: the row of the context `command`, else the ribbon's row of the same text, else the English.
pub(crate) fn command_label(label: &str) -> &str {
    ribbon_label_in(COMMAND, label)
}
