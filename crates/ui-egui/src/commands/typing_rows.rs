//! The window commands of two choices about typing: what Enter does on the page, and whether the mini toolbar shows for selected words.

use super::UiCommand;

/// The mini toolbar's setting of the General page.
pub(super) const MINI_TOOLBAR_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.miniToolbarOnSelection",
    label: "Show Mini Toolbar on selection",
    menu: &["File", "Options", "General"],
    shortcut: None,
    params: "on: true or false, and without it the setting is turned on or off (File, Options, General, Show Mini Toolbar on selection). One of the person's settings, on at first and \
             kept with them. On, words selected in open text by a drag, a double click or a triple click show the mini toolbar 0.2 s later, with no menu. Off, a right click alone shows it",
}];

/// How text is typed on the page.
pub(super) const TYPING_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.enterEndsText",
    label: "Pressing ENTER commits shape text",
    menu: &["File", "Options", "Advanced"],
    shortcut: None,
    params: "on: true or false, and without it the setting is turned on or off (File, Options, Advanced, Pressing ENTER commits shape text). One of the person's settings, off at first and \
             kept with them. On, Enter ends the text being typed on the page as Ctrl+Enter does (Command+Enter on a Mac), and Shift+Enter starts a new line. Off, Enter starts a new line",
}];
