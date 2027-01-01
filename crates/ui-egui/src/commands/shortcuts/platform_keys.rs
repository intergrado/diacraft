//! The second keys that depend on the platform: off a Mac, on a Mac, on the desktop and in the browser version.

/// Second keys everywhere but on a Mac. **Ctrl+G groups**, as Ctrl+Shift+G, the registry's own key, does ("Group, Ctrl+G or
/// Ctrl+Shift+G", documented). On a Mac Command+G is the system's "find the next one", so Group keeps Option+Command+G there ([`MAC_KEYS`](super::MAC_KEYS)).
///
/// **Ctrl+Tab and Ctrl+Shift+Tab go to the next window and the one before it**, beside Ctrl+F6 and Ctrl+Shift+F6, the keys of the command ("Snap and glue, pages, windows,
/// zoom"). A Mac keeps both for the system's own use (the next group of controls), and the window's keys there are Command+F6 and Shift+Command+F6 alone. A browser keeps Ctrl+Tab in a
/// tab ([`BROWSER_KEPT`](super::BROWSER_KEPT)), so there Ctrl+F6 is the key that works.
///
/// **Ctrl+F4 closes the window in front**, as the cross of its tab does. **Ours**: no spec gives the key.
pub(crate) const OFF_MAC_ALSO: &[(&str, &str)] =
    &[("shape.group", "Cmd+G"), ("window.nextView", "Ctrl+Tab"), ("window.previousView", "Ctrl+Shift+Tab"), ("window.closeView", "Ctrl+F4")];

/// Second keys on a Mac only: **Backspace deletes the selection**, beside Delete, since the key a Mac keyboard marks delete sends Backspace and Delete is Fn+Delete there (Forward Delete).
/// **Ours**: no spec gives the reference app's keys on a Mac. Backspace runs as Delete does, only while no text is being edited: with a shape's text open, or any other text field, the key is the
/// text's. Windows and Linux keep Delete alone, the key the shortcut list names.
pub(crate) const MAC_ALSO: &[(&str, &str)] = &[("shape.delete", "Backspace")];

/// Keys of the desktop only: **Ctrl+W (Command+W on a Mac) closes the window in front**, as the cross of its tab does; the program keeps running. **Ours**: no specification gives a key
/// for closing a drawing window. A browser keeps Ctrl+W for its own tab, and the browser version has its own meaning for it ([`WEB_ALSO`]).
pub(crate) const DESKTOP_ALSO: &[(&str, &str)] = &[("window.closeView", "Cmd+W")];

/// Keys of the browser version only: the command and its key, written as the registry writes it. **Ctrl+W (Cmd+W on a Mac) closes the tab in front when the row has several, and with one
/// tab the window**, as it does in a browser's tab and in an installed web app's window, asking about unsaved changes first (`app.closeWindow`). **Ours**: no specification gives a key for closing in the reference application (Alt+F4 closes the active
/// window). On the desktop the same key closes the window of a drawing ([`DESKTOP_ALSO`]).
pub(crate) const WEB_ALSO: &[(&str, &str)] = &[("app.closeWindow", "Cmd+W")];
