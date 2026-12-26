//! Keyboard shortcuts: the default shortcut each command carries, mapped to this platform's keys.
//!
//! A command's shortcut is written as in the registry (`Cmd+Shift+Z`): `Cmd` is the platform's command key (Ctrl on
//! Windows and Linux, Command on the Mac), the last word is the key. A shortcut runs its command only if the
//! command can run now, and a key the window used is consumed so that nothing else sees it.

mod key_place;
mod key_text;
mod platform_keys;
mod text_keys;
mod typed_text;

pub use key_place::KeyPlace;
pub use key_text::parse;
pub use typed_text::types_text;

pub(crate) use key_text::shown_key;
pub(crate) use platform_keys::{DESKTOP_ALSO, MAC_ALSO, OFF_MAC_ALSO, WEB_ALSO};
pub(crate) use typed_text::{consume_exact, let_typed_text_win};

use KeyPlace::{Drawing, DrawingAndText, Text};
use diacraft_engine::command_specs;
use diacraft_i18n::n_;
use diacraft_sort::SharedSort as _;
use egui::os::OperatingSystem;
use egui::text_selection::LabelSelectionState;
use egui::{Event, Key, KeyboardShortcut, Modifiers};
use serde_json::{Value, json};
use text_keys::{take_keypad_zoom, text_press};

use crate::app::DiacraftApp;
use crate::commands::{shortcut_allowed, ui_commands};

/// Second shortcuts for commands whose registry entry carries one: the keys a person may reach for first. **Assumed (no spec gives it):** Ctrl+Y redoes, as Ctrl+Shift+Z does (the registry's
/// `edit.redo` has the latter alone). **The zoom keys are the inventory's**:
/// Alt+F6 zooms in, Alt+Shift+F6 zooms out and Ctrl+Shift+W fits the page to the window; the window's own Ctrl+= and Ctrl+- stay beside them. On a Mac, Fit to Window has a key of its own
/// ([`MAC_KEYS`]). **Ctrl+Plus zooms in too** (Command+Plus on a Mac), from the main row and the keypad. No zoom key scales the window itself: egui's window zoom is off (`window/theme/visuals.rs`).
/// A US layout types `+` as Shift+`=`, which a shape's open text takes for Superscript instead (`text_keys.rs`).
const ALSO: &[(&str, &str)] = &[
    ("edit.redo", "Cmd+Y"),
    ("view.zoomIn", "Alt+F6"),
    ("view.zoomIn", "Cmd+Plus"),
    ("view.zoomOut", "Alt+Shift+F6"),
    ("view.fitPage", "Cmd+Shift+W"),
];

/// The Mac's own key for a command whose key there is one the system, the app menu or the Mac's standard keys give to something else: the command, the
/// key it has elsewhere, and its key on a Mac: on macOS no shortcut is one the system or the
/// app menu reserves, and such a command gets another key. **Ours**: no spec gives the reference app's keys on a Mac. The sources are Apple's Human
/// Interface Guidelines ("Keyboards", the table of standard keyboard shortcuts, which asks an app not to repurpose one; read 2026-11-22 and 2026-11-23),
/// Apple's "Mac keyboard shortcuts" (support.apple.com/102650, read 2026-11-23), and winit's app menu (Command+H hides the app, Option+Command+H the
/// others, Command+Q quits: a menu's key is taken before the window sees it). Each Mac key is in no row of those lists, or is the row's own action:
/// - Fit to Window, **Command+0** (Command+Shift+W closes a file and its windows): Command alone, beside Command+= and Command+-, the key the sibling
///   craft apps give their own Fit in Window.
/// - Flip Horizontal, **Shift+Command+H** (Command+H hides DiaCraft), and Flip Vertical, **Option+Command+J** (Command+J scrolls to the selection;
///   Shift+Command+J is Justify): the letters of the other systems' keys, with the modifier that is free.
/// - The Text Block Tool, **Option+Command+4** (Shift+Command+4 takes a screenshot of a part of the screen): beside the other tools' Command+1 to 9.
/// - The Text dialog on its Font tab, **Command+T** (F11 shows the desktop): the Mac's own key to show the fonts, which the sibling craft apps give
///   their own Font dialog.
/// - Center, **Shift+Command+E** (Shift+Command+C shows the Colors window): beside Shift+Command+L, R and J, the other alignments, and a letter every
///   layout has. The Mac's own Command+| cannot be pressed in this window on any common Mac layout but Latin American: with
///   Command held the window takes the character from the layout's Command table, which ignores Option, and on several layouts Shift too. So on the
///   US, British, Portuguese, Brazilian and Dutch layouts, which type `|` with Shift, Shift+Command+\ arrives as `\`; where `|` needs Option (German,
///   Spanish, Italian, the Nordic layouts; Shift and Option on the French ones) it arrives as the digit or letter of its key.
/// - Increase and Decrease Font Size, **Option+Command+.** and **Option+Command+,**: Shift+Command+, cannot be pressed on the French,
///   Belgian and Italian layouts, whose comma has no Shift character of its own (Shift with it types `?`, and the key that types `.` with Shift is
///   taken by Increase); with Option, which the Command table ignores, both keys arrive as the full stop and the comma on every common layout. The two
///   keep the same modifiers.
/// - All Caps, **Option+Command+A** (Shift+Command+A deselects all).
/// - Align Text Bottom, **Option+Command+B** (Shift+Command+V pastes as; Option and Control with V are taken too).
/// - The Format Painter, **Option+Command+C** (Shift+Command+P is Page Setup): the Mac's own key to copy the style of the selection.
/// - Group, **Option+Command+G** (Shift+Command+G finds the previous match): the key a sibling craft app gives its Group.
/// - Search, **Option+Command+F**: the Mac's own key that jumps to a search field, which is what it does; Option
///   with a letter types a character on most Mac layouts, so Alt+Q, the key elsewhere, is not bound there.
/// - Paste Special, **Shift+Command+V** (a proposal, DiaCraft's own; Control+Command+V, Office for Mac's Paste Special key, is reserved
///   on the Mac, and Option+Command+V applies a style to the selection): the Mac's own key to "paste as", which is what Paste Special does, so
///   it has the key; free since Align Text Bottom took Option+Command+B. It never fires on Command+V, nor Command+V's Paste on it: a press must be
///   a shortcut's exactly ([`press_matches`]), and a raw Paste key is Command+V with no Shift (`system_clipboard/window.rs`).
///
/// Every other key stays: a Mac reserves none of them. Command+Shift+W, Command+H, Command+J, Command+Shift+4, F11, Command+Shift+C, Command+Shift+A,
/// Command+Shift+V, Command+Shift+P and Command+Shift+G are then left to the system there.
pub const MAC_KEYS: &[(&str, &str, &str)] = &[
    ("view.fitPage", "Cmd+Shift+W", "Cmd+0"),
    ("arrange.flip", "Cmd+H", "Cmd+Shift+H"),
    ("arrange.flip", "Cmd+J", "Cmd+Alt+J"),
    ("tool.text_block", "Cmd+Shift+4", "Cmd+Alt+4"),
    ("window.textDialog", "F11", "Cmd+T"),
    ("format.text", "Cmd+Shift+C", "Cmd+Shift+E"),
    ("format.size", "Cmd+Shift+.", "Cmd+Alt+."),
    ("format.size", "Cmd+Shift+,", "Cmd+Alt+,"),
    ("format.toggle", "Cmd+Shift+A", "Cmd+Alt+A"),
    ("format.text", "Cmd+Shift+V", "Cmd+Alt+B"),
    ("format.painter", "Cmd+Shift+P", "Cmd+Alt+C"),
    ("shape.group", "Cmd+Shift+G", "Cmd+Alt+G"),
    ("window.pasteSpecial", "Cmd+Alt+V", "Cmd+Shift+V"),
    ("window.search", "Alt+Q", "Cmd+Alt+F"),
];

/// The keys a browser keeps for itself in a tab and never passes to the page: the key as the registry writes it (`Cmd` is the platform's command key, Ctrl on Windows and Linux and Command on a Mac), and
/// what the browser does with it. **Measured** on Chrome 158 and Firefox 160 on Linux, with real key presses (`docs/website.md`, "Measured"); the keys Chromium's own list
/// (`IsReservedCommandOrKey` of `chrome/browser/ui/browser_command_controller.cc`: new tab, new window, new incognito window, close tab, close window, restore tab, select next and previous tab, exit)
/// and Firefox's add are taken from them and from the browsers' own help, and **not measured on a Mac or on Windows**. In a window of its own, and in full screen with the keyboard locked, a
/// browser passes these keys to the page first.
pub const BROWSER_KEPT: &[(&str, &str)] = &[
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Cmd+N", n_!("opens a new browser window")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Cmd+Shift+N", n_!("opens a private browser window")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Cmd+T", n_!("opens a new tab")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Cmd+Shift+T", n_!("opens the tab that was closed last")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Cmd+W", n_!("closes the tab")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Cmd+Shift+W", n_!("closes the browser window")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Ctrl+Tab", n_!("switches to the next tab")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Ctrl+Shift+Tab", n_!("switches to the previous tab")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Ctrl+PageDown", n_!("switches to the next tab")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Ctrl+PageUp", n_!("switches to the previous tab")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Cmd+Q", n_!("quits the browser")),
    // i18n: What a browser does with a key it keeps in a tab; the browser is the subject.
    ("Ctrl+Shift+Q", n_!("quits the browser")),
];

/// The keys of the window. Ctrl+Shift+> and Ctrl+Shift+< are written with the keys they are on, the full stop and the comma, as egui names
/// them (the symbol itself has no key of its own; see [`pressed`]).
pub const WINDOW_KEYS: &[WindowKey] = &[
    key("Cmd+B", "format.toggle", r#"{"what":"bold"}"#, "inventory-shapes: Bold, italic and underline", DrawingAndText),
    key("Cmd+I", "format.toggle", r#"{"what":"italic"}"#, "inventory-shapes: Bold, italic and underline", DrawingAndText),
    key("Cmd+U", "format.toggle", r#"{"what":"underline"}"#, "inventory-shapes: Bold, italic and underline", DrawingAndText),
    key("Cmd+Shift+D", "format.toggle", r#"{"what":"double_underline"}"#, "a-home-font-paragraph R22: Ctrl+Shift+D", DrawingAndText),
    // The two keys of a text: elsewhere both zoom in.
    key("Cmd+=", "format.toggle", r#"{"what":"subscript"}"#, "a-home-font-paragraph R22: Ctrl+=", Text),
    key("Cmd+Shift+=", "format.toggle", r#"{"what":"superscript"}"#, "a-home-font-paragraph R22: Ctrl+Shift+=", Text),
    key("Cmd+Shift+.", "format.size", r#"{"step":"up"}"#, "inventory-shapes: Font and size", DrawingAndText),
    key("Cmd+Shift+,", "format.size", r#"{"step":"down"}"#, "inventory-shapes: Font and size", DrawingAndText),
    key("Cmd+Shift+L", "format.text", r#"{"align":"left"}"#, "inventory-shapes: Horizontal paragraph alignment", DrawingAndText),
    key("Cmd+Shift+C", "format.text", r#"{"align":"center"}"#, "inventory-shapes: Horizontal paragraph alignment", DrawingAndText),
    key("Cmd+Shift+R", "format.text", r#"{"align":"right"}"#, "inventory-shapes: Horizontal paragraph alignment", DrawingAndText),
    key("Cmd+Shift+J", "format.text", r#"{"align":"justify"}"#, "inventory-shapes: Horizontal paragraph alignment", DrawingAndText),
    // The two cases that have a key: each is on or off, as the Case box has them one at a time.
    key("Cmd+Shift+A", "format.toggle", r#"{"what":"all_caps"}"#, "a-home-font-paragraph R10: Ctrl+Shift+A", DrawingAndText),
    key("Cmd+Shift+K", "format.toggle", r#"{"what":"small_caps"}"#, "a-home-font-paragraph R10: Ctrl+Shift+K", DrawingAndText),
    key("Cmd+Shift+T", "format.text", r#"{"valign":"top"}"#, "inventory-shapes: Vertical text alignment", DrawingAndText),
    key("Cmd+Shift+M", "format.text", r#"{"valign":"middle"}"#, "inventory-shapes: Vertical text alignment", DrawingAndText),
    key("Cmd+Shift+V", "format.text", r#"{"valign":"bottom"}"#, "inventory-shapes: Vertical text alignment", DrawingAndText),
    key("Cmd+L", "arrange.rotate", r#"{"by":90}"#, "inventory-shapes: Rotate 90 and flip", Drawing),
    key("Cmd+R", "arrange.rotate", r#"{"by":-90}"#, "inventory-shapes: Rotate 90 and flip", Drawing),
    key("Cmd+H", "arrange.flip", r#"{"axis":"horizontal"}"#, "inventory-shapes: Rotate 90 and flip", Drawing),
    key("Cmd+J", "arrange.flip", r#"{"axis":"vertical"}"#, "inventory-shapes: Rotate 90 and flip", Drawing),
    key("F3", "window.pane", r#"{"pane":"format_shape","shown":true}"#, "inventory-styling: Format Shape pane with live preview", Drawing),
    // F7 alone runs Spelling; Shift+F7, Ctrl+Shift+F7 and Alt+F7 keep their window meanings. It works while a text is edited, which it sends first.
    key("F7", "window.spelling", "{}", "language-proofing: F7 starts the spelling check, as in the other Office programs", DrawingAndText),
    key("F11", "window.textDialog", r#"{"tab":"Font"}"#, "inventory-shapes: Font and size", DrawingAndText),
    key("Shift+F11", "window.insertPage", "{}", "c-keyboard-shortcuts E10: Shift+F11 inserts a page at the end", Drawing),
    key("Alt+F9", "window.snapGlue", r#"{"tab":"General"}"#, "inventory-document: Snap on or off (Alt+F9 opens the dialog)", Drawing),
    key("Shift+F5", "window.pageSetup", r#"{"tab":"Page Size"}"#, "c-keyboard-shortcuts: Page Setup dialog, Shift+F5", Drawing),
    key("Cmd+Shift+F", "arrange.order", r#"{"to":"front"}"#, "inventory-shapes: Bring to front and send to back", Drawing),
    key("Cmd+Shift+B", "arrange.order", r#"{"to":"back"}"#, "inventory-shapes: Bring to front and send to back", Drawing),
    // Double and halve the connection points of the edge under the pointer, else of all edges of the shapes selected: **ours**
    // ("Ctrl+Alt+K", "Command+Option+K on a Mac"). They stand aside in a text box (`Drawing`), and **take
    // their press even then** (`run_shortcuts`): egui lets an extra Alt or Shift match, so Ctrl+Alt+Shift+K would be Small Caps by Ctrl+Shift+K.
    key(
        "Cmd+Alt+K",
        "window.connectionPointsDo",
        r#"{"action":"double"}"#,
        "ours: the owner's key for doubling connection points (CPDOUBLE)",
        Drawing,
    ),
    key(
        "Cmd+Alt+Shift+K",
        "window.connectionPointsDo",
        r#"{"action":"halve"}"#,
        "ours: the owner's key for halving connection points (CPDOUBLE)",
        Drawing,
    ),
];

/// The engine commands that have a key of their own and that the window runs through its own commands, because they take the
/// shapes selected: the engine's id, the window's, and where the key comes from. **Ctrl+C, Ctrl+X, Ctrl+V** are the platform's keys, and ours
/// (names the commands and no key); **Ctrl+D** is named for the web only ("Duplicate command"), so its
/// desktop key is ours; **Ctrl+Shift+G and Ctrl+Shift+U** are the inventory's ("Group and ungroup").
pub const ENGINE_KEYS_FOR_THE_WINDOW: &[(&str, &str, &str)] = &[
    ("edit.copy", "clipboard.copy", "ours: the platform's key"),
    ("edit.cut", "clipboard.cut", "ours: the platform's key"),
    ("edit.paste", "clipboard.paste", "ours: the platform's key"),
    ("shape.duplicate", "clipboard.duplicate", "ours: named for the web only"),
    ("shape.group", "arrange.group", "inventory-shapes: Group and ungroup"),
    ("shape.ungroup", "arrange.ungroup", "inventory-shapes: Group and ungroup"),
    // **Ctrl+Alt+R reverses the ends of the connectors selected**. **Ours**: the reference application keeps Reverse Ends off its ribbon and
    // names no key for it, and its only Ctrl+Alt keys are Ctrl+Alt+P and Ctrl+Alt+F7.
    (
        "connector.reverse_ends",
        "arrange.reverseEnds",
        "ours: DiaCraft's extra; free in the reference's published keys, the Mac's reserved keys and the browser's kept ones",
    ),
];

/// The commands of the window whose key the ribbon and the menus show, in the right edge of a menu row and in the tooltip: the keys that are DiaCraft's own and that no
/// document of the reference application gives (**ours**), so that nothing else tells a person the key. A key the reference publishes is in its own list.
pub(crate) const KEY_SHOWN: &[&str] = &["arrange.reverseEnds"];

/// The key presses the page of the browser version takes from the browser: for the system a browser's user agent names, the keys of [`keys_to_take`], and which `keydown` events are
/// one of them. The page asks it of each `keydown` in the capture phase and calls `preventDefault()` on the ones it takes, so that the browser does not also act on a key it passed to the page
/// (a window of its own, or full screen with the keyboard locked); the window runs the command from the same event as for any other key.
pub struct KeyTaker {
    os: OperatingSystem,
    taken: Vec<KeyboardShortcut>,
}

/// A key that runs a window command on the selection, with the parameters the key stands for.
///
/// The engine has no shortcut for the format and arrange commands: one command with a parameter does the work of several keys, so the
/// window maps them. **Where each key comes from** is in `source`: a line of the feature inventories that names it, or "ours" for a key no
/// specification gives. Where a specification names the keys in the order of the commands (Rotate Left, Rotate Right, Flip Horizontal and Flip
/// Vertical, "also on Ctrl+L, Ctrl+R, Ctrl+H and Ctrl+J"), the letters are matched to the commands in that order: **assumed**, since the page
/// names no letter for a command.
pub struct WindowKey {
    pub shortcut: &'static str,
    pub command: &'static str,
    pub params: &'static str,
    /// Which line of the specifications names the key, or "ours".
    pub source: &'static str,
    /// Where the key works.
    pub place: KeyPlace,
}

/// A key to press: the command it runs, the parameters it runs it with, and the key.
struct Binding {
    id: &'static str,
    params: &'static str,
    shortcut: KeyboardShortcut,
    place: KeyPlace,
}

/// A key of the window: the command it runs, the parameters it runs it with, and the key as the registry writes it (the Mac's own on a Mac).
pub struct Listed {
    pub command: &'static str,
    pub params: &'static str,
    pub key: &'static str,
    place: KeyPlace,
}

impl KeyTaker {
    /// The keys for the system `user_agent` names: the one egui's own web runner takes the window's system from.
    pub fn for_user_agent(user_agent: &str) -> KeyTaker {
        KeyTaker::for_os(OperatingSystem::from_user_agent(user_agent))
    }

    fn for_os(os: OperatingSystem) -> KeyTaker {
        KeyTaker { os, taken: keys_to_take(os) }
    }

    /// Whether the page takes this `keydown`: the event's `key` and `code`, then its `ctrlKey`, `metaKey`, `shiftKey` and `altKey`. The keys of the commands, and the key that shows KeyTips
    /// (`is_keytips_chord`).
    pub fn takes(&self, key: &str, code: &str, ctrl: bool, meta: bool, shift: bool, alt: bool) -> bool {
        let mac = self.os == OperatingSystem::Mac;
        let modifiers = Modifiers { alt, ctrl, shift, mac_cmd: meta, command: if mac { meta } else { ctrl } };
        if is_keytips_chord(self.os, Key::from_name(code), Key::from_name(key), modifiers) {
            return true;
        }
        press_of(self.os, key, code, ctrl, meta, shift, alt).is_some_and(|press| is_taken(self.os, &self.taken, &press))
    }
}

impl DiacraftApp {
    /// Whether a clipboard key is the drawing's: no question on the screen, no File view, and no text box, field or ShapeSheet with the keys.
    pub(crate) fn drawing_takes_the_clipboard(&self, ctx: &egui::Context) -> bool {
        !self.is_modal_open()
            && self.ui.backstage.is_none()
            && !self.ui.edit.editing_text()
            && !self.sheet_keys_held()
            && !self.shape_filter_keys_held()
            && !self.pane_has_the_keys()
            && !ctx.text_edit_focused()
    }

    /// Whether a pane that is for reading has the keyboard: the Help pane, or the grid of the External Data window or of a simulation's results. The keys that change the drawing then leave it alone.
    fn pane_has_the_keys(&self) -> bool {
        self.help_keys_held() || self.external_data_keys_held() || self.simulation_results_keys_held()
    }

    /// Runs the command of each shortcut pressed in this frame.
    ///
    /// **Which keys are free**. With a question on the screen or a file being read, none: the keys are the card's.
    /// With the File view open or a text box open, only the shortcuts of the commands on files (New, Open, Save, Save As, and Close in the browser version): the rest would
    /// change a drawing the person is not looking at (Delete under the File view), or are the box's (Ctrl+Z in a text box undoes typing,
    /// not the drawing). A label being typed is sent when New, Open, Save or Save As run. While the drawing in front is being saved, only those that leave it alone.
    pub(crate) fn run_shortcuts(&mut self, ctx: &egui::Context) {
        let beside_a_save = self.saves_alone_in_the_way();
        if self.is_modal_open() && !beside_a_save {
            return;
        }
        let (editing, backstage) = (self.ui.edit.editing_text(), self.ui.backstage.is_some());
        // While the ShapeSheet has the focus its keys are its own: Delete, Ctrl+A, Ctrl+D and the rest would change a drawing the person is not looking at. Files, the window's
        // own commands and views, and undo and redo (the drawing's, whatever made the step) stay.
        let sheet = self.sheet_keys_held();
        // A text field other than the shape's own box has the keyboard (the Font list's, the Size list's, the box for a colour), **with the shape's box
        // open or not**: its keys are its own.
        let other_box = self.shape_filter_keys_held() || (ctx.text_edit_focused() && ctx.memory(|m| m.focused()) != self.text_box_field());
        // With the Help pane's text selected, Copy is egui's own: the drawing's clipboard stays out while the pane, or the External Data window's grid, has the keyboard.
        if !beside_a_save && !backstage && !other_box && !editing && !ctx.text_edit_focused() && !self.pane_has_the_keys() {
            self.run_clipboard_events(ctx);
        }
        // The keypad's plus zooms in a shape's text too: the two keys of a text are on the main row.
        if editing && !beside_a_save && !backstage && !other_box && take_keypad_zoom(ctx) && self.shortcut_enabled("view.zoomIn", "").is_ok() {
            self.run_shortcut_command(ctx, "view.zoomIn", "");
            ctx.request_repaint();
        }
        for binding in shortcuts_for(ctx.os(), self.in_browser()) {
            let id = binding.id;
            // Close joins the commands on files (the browser version's Ctrl+W): it works in the File view and in a text box, where the label being typed is sent first.
            // The Open page's key (Ctrl+O) is one of them: it works in the File view and in a text box.
            let files = id.starts_with("file.") || id == "app.closeWindow" || id == "window.openView";
            let sheet_allows = !sheet || shortcut_allowed(id);
            // F5 in a shape's text ends the edit, keeping what was typed, then starts Presentation Mode, and Ctrl+D ends it and duplicates the shape; Next,
            // Previous and Close Window send the text and show the other window. Ctrl+Z over a box nothing was typed in takes back a step of the drawing.
            let ends_the_edit = self.runs_over_the_editor(id);
            // F1 is taken before every other key (`help/context.rs`, `run_context_help_key`), and is listed with Help for the help's list of keys.
            // The search key opens the title bar's box from anywhere the title bar shows, a text edit and another box too.
            let searches = id == "window.search";
            // While the Help pane or the External Data window's grid has the keyboard, only the keys that leave the drawing alone run, as while the sheet has it.
            if (beside_a_save && !crate::files::save::job::runs_beside_a_save(id)) || (!shortcut_allowed(id) && self.pane_has_the_keys()) {
                continue;
            }
            let allowed = files || searches || (!backstage && !other_box && sheet_allows && binding.place.allows(editing, ends_the_edit));
            // The keys that double and halve connection points take their press when they stand aside as well (`edit/connectors/conn_edges.rs`): egui lets an extra Alt or Shift match a shortcut, so a press
            // left over would go to Ctrl+Shift+K (Small Caps) or Ctrl+K (Link) instead. They also stand aside while a menu is open. A press that typed a character (AltGr+K is ł on some layouts) never gets here: `let_typed_text_win` takes it out of the frame first.
            let ours = id == "window.connectionPointsDo";
            if !allowed && !ours {
                continue;
            }
            if !pressed(ctx, &binding.shortcut, binding.place) {
                continue;
            }
            if ours && (!allowed || self.menu_open(ctx)) {
                continue;
            }
            // A command that cannot run now is quiet. (The keys of one command may differ in whether they can: a doubling can run where a halving cannot.)
            if self.shortcut_enabled(id, binding.params).is_ok() {
                self.run_shortcut_command(ctx, id, binding.params);
                ctx.request_repaint();
            }
        }
    }

    /// Whether the key `id` runs with `params` (the text of a JSON object) can run now, and if not why. **The same command with another action can differ** (doubling and halving connection points),
    /// so a key asks with its parameters; every other key asks the command alone.
    fn shortcut_enabled(&self, id: &str, params: &str) -> std::result::Result<(), String> {
        // In the browser version Ctrl+O is the page's chooser, which says itself why it cannot open now.
        if id == "window.openView" && self.browser_files() {
            return Ok(());
        }
        // The key closes as the cross of a tab does, the drawing with its last window (`close_front_window`), and waits only with no drawing open.
        if id == "window.closeView" {
            return self.close_drawing_verdict();
        }
        if id == "window.connectionPointsDo" { self.connection_verdict_for(params) } else { self.command_enabled(id) }
    }

    /// The clipboard events `Event::Copy`, `Event::Cut` and `Event::Paste`, taken when no text field has the keyboard, which would want them for its text. **A desktop takes
    /// Ctrl+C, X and V itself** (`clipboard_shortcuts: false`, `run_raw_clipboard_keys`): it asks egui for the event of a copy or a cut, and runs a paste at once. A browser and
    /// the tests send the events. A paste event's text is not used: the paste asks the system clipboard, or takes the session's copy (`clipboard.rs`).
    /// With nothing selected, a Copy while text of a label is selected is the label's: egui copies it, and no page is copied over it.
    fn run_clipboard_events(&mut self, ctx: &egui::Context) {
        let label_text =
            self.ui.edit.selection().is_empty() && ctx.plugin_opt::<LabelSelectionState>().is_some_and(|plugin| plugin.lock().has_selection());
        let (mut copy, mut cut, mut paste) = (false, false, false);
        ctx.input_mut(|i| {
            i.events.retain(|e| {
                match e {
                    Event::Copy if !label_text => copy = true,
                    Event::Cut => cut = true,
                    Event::Paste(_) => paste = true,
                    _ => return true,
                }
                false
            });
        });
        // A paste the page raised itself: its host took the browser's event, which egui then never sees, so the two are never one paste twice.
        paste |= std::mem::take(&mut self.board.page_paste);
        for (asked, id) in [(copy, "clipboard.copy"), (cut, "clipboard.cut"), (paste, "clipboard.paste")] {
            if asked && self.command_enabled(id).is_ok() {
                self.run_shortcut_command(ctx, id, "");
                ctx.request_repaint();
            }
        }
    }

    /// What a shortcut does for the command `id`. Some commands take what only the window knows: a path (the dialogs ask for it), the
    /// selection, a context to ask or to read a file with.
    fn run_shortcut_command(&mut self, ctx: &egui::Context, id: &str, params: &str) {
        match id {
            "file.open" => self.pick_and_open(ctx),
            // Ctrl+O: the Open page on the desktop, the chooser in the browser version, which has no Open page.
            "window.openView" if self.browser_files() => self.pick_and_open(ctx),
            "file.new" => self.ask_then(ctx, crate::files::save::Then::New),
            "file.save" => self.save(ctx),
            "file.save_as" => self.save_as(ctx),
            // Ctrl+P shows the Print view (the engine's `file.print` writes the PDF and has no view to show).
            "file.print" => self.open_print_view(),
            "shape.delete" => self.delete_selection(),
            id if self.key_closes_a_tab(id) => self.close_front_window(ctx),
            // The key's own letter is not typed into the box: the characters of this frame are the key's (copied in idea from WordCraft's `swallow_shortcut_text`).
            "window.search" => {
                ctx.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Text(_))));
                self.search_open();
            }
            _ => {
                // The parameters of a window key are written in the table above; a table entry that is not JSON is a bug the test finds.
                let params: Value = if params.is_empty() { json!({}) } else { serde_json::from_str(params).unwrap_or_else(|_| json!({})) };
                if let Err(e) = self.execute(id, &params) {
                    self.say_failure(&e);
                }
            }
        }
    }
}

/// Whether a browser keeps `shortcut` for itself in a tab ([`BROWSER_KEPT`]): it never reaches the page there, and a command on it needs a window of its own, or full screen with the keyboard locked.
pub fn kept_by_browser(os: OperatingSystem, shortcut: &KeyboardShortcut) -> bool {
    BROWSER_KEPT.iter().any(|(spec, _)| parse(spec).is_some_and(|kept| same_key(os, &kept, shortcut)))
}

/// The modifiers as the platform reads them, as (Command, Control, Shift, Alt): on a Mac `Cmd` is the Command key and `Ctrl` the Control key; elsewhere `Cmd` and `Ctrl` are the one key.
fn modifier_word(os: OperatingSystem, m: Modifiers) -> (bool, bool, bool, bool) {
    let (command, control) = if os == OperatingSystem::Mac { (m.command || m.mac_cmd, m.ctrl) } else { (false, m.ctrl || m.command) };
    (command, control, m.shift, m.alt)
}

/// Whether two shortcuts are the one key press: the key, and the modifiers as the platform reads them (`Cmd` is Ctrl off a Mac).
fn same_key(os: OperatingSystem, a: &KeyboardShortcut, b: &KeyboardShortcut) -> bool {
    a.logical_key == b.logical_key && modifier_word(os, a.modifiers) == modifier_word(os, b.modifiers)
}

/// Whether a press of `key` with `modifiers` runs the command of `shortcut`: **the key and the modifiers must be the shortcut's, exactly**, with `Cmd` read as the platform reads it
/// ([`modifier_word`]). egui's own match (`matches_logically`) lets an extra Alt or Shift stand, and AltGr can arrive as Ctrl and Alt held together (in a browser on Windows, and as Ctrl with the left Alt key on a Windows desktop), so Ctrl+Alt+K ran Ctrl+K, Ctrl+Alt+Shift+K ran
/// Ctrl+Shift+K, and a person who typed ł, € or @ with AltGr ran the Ctrl+key command of the key. A shortcut fires for the press it names and for no other: Ctrl+K never for Ctrl+Alt+K or
/// Ctrl+Shift+K, unless a shortcut of the table lists that combination. **The one allowance is an extra Shift on a key that is a character and no letter** ([`shift_may_be_extra`]: `=`, `-`, `,`,
/// `.`, a digit): a layout that types `=` with Shift (the Portuguese one: Shift and 0) sends Ctrl+= as Ctrl+Shift with the key `=`, and that press is still Zoom In. A letter, a function key and Delete
/// take no extra Shift, and **no key takes an extra Alt**: Alt is Option on a Mac, which types characters there too. The page of the browser version takes a press that the window would run
/// ([`is_taken`]).
pub fn press_matches(os: OperatingSystem, shortcut: &KeyboardShortcut, key: Key, modifiers: Modifiers) -> bool {
    if shortcut.logical_key != key {
        return false;
    }
    let (sc, sk, ss, sa) = modifier_word(os, shortcut.modifiers);
    let (pc, pk, ps, pa) = modifier_word(os, modifiers);
    (sc, sk, sa) == (pc, pk, pa) && (ss == ps || (ps && shift_may_be_extra(key)))
}

/// Whether a key is a character and no letter (a sign or a digit), which a layout may type with Shift held: such a press arrives with Shift in it ([`press_matches`]). A key whose `symbol_or_name` is one
/// character is a sign, a digit or a letter, and an arrow key has a one-character symbol of its own.
fn shift_may_be_extra(key: Key) -> bool {
    let symbol = key.symbol_or_name();
    !matches!(key, Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp)
        && symbol.chars().count() == 1
        && !symbol.chars().all(char::is_alphabetic)
}

/// The key press of a browser's `keydown` event as a shortcut on `os`: `key` and `code` are the event's `key` and `code`, then its `ctrlKey`, `metaKey`, `shiftKey` and `altKey`. `None` for a
/// key that has no name in egui, for a press with the Windows or Super key held off a Mac (it is not ours), and **for a press where AltGr typed a character**: in a browser on Windows AltGr is Ctrl and
/// Alt held together (on Linux a browser holds neither), and with it a layout types a character (`ł`, `€`, `@`), which the browser gives as the event's `key` where the `code` names the key it is on (`KeyK`, `KeyE`, `KeyQ`). That press is the
/// character's, and no shortcut's: the page leaves it to the browser, which has to see it to type the character.
pub(crate) fn press_of(os: OperatingSystem, key: &str, code: &str, ctrl: bool, meta: bool, shift: bool, alt: bool) -> Option<KeyboardShortcut> {
    let mac = os == OperatingSystem::Mac;
    if meta && !mac {
        return None;
    }
    let (named, by_code) = (Key::from_name(key), Key::from_name(code));
    if ctrl && alt && !mac && key.chars().count() == 1 && named != by_code {
        return None;
    }
    let key = named.or(by_code)?;
    Some(KeyboardShortcut::new(Modifiers { alt, ctrl, shift, mac_cmd: meta, command: if mac { meta } else { ctrl } }, key))
}

/// Whether `press` is one of `taken` ([`keys_to_take`]), or a press that the window would run the command of one of them for (an extra Shift on a key that needs it: [`press_matches`]).
pub fn is_taken(os: OperatingSystem, taken: &[KeyboardShortcut], press: &KeyboardShortcut) -> bool {
    taken.iter().any(|t| press_matches(os, t, press.logical_key, press.modifiers))
}

/// Whether a press is the browser version's key for KeyTips: the key at the position of Period with Alt alone, or with Control alone on a Mac (a Shift may be held,
/// as some layouts need it for the sign). **The position decides, not the character**: a US and a German keyboard type `.` there, a French one `:`, and a browser may call the key `Unidentified`. `position` is the key's
/// place on the keyboard (a browser's `code`); the name `key` stands in only where there is none (a key sent by a program). With Ctrl and Alt together the press is AltGr's, off a Mac.
pub(crate) fn is_keytips_chord(os: OperatingSystem, position: Option<Key>, key: Option<Key>, modifiers: Modifiers) -> bool {
    let held = if os == OperatingSystem::Mac {
        modifiers.ctrl && !modifiers.alt && !modifiers.mac_cmd
    } else {
        modifiers.alt && !modifiers.ctrl && !modifiers.mac_cmd
    };
    held && position.or(key) == Some(Key::Period)
}

/// Whether a browser's `keydown` or `keyup` is Alt or F10 alone: Alt itself (and not AltGr, which is `AltGraph`), or F10, with no Ctrl, Meta or Shift. The page takes these from a browser that was measured
/// to be safe ([`crate::ALT_KEYS_SAFE`]).
pub fn is_alt_or_f10_alone(key: &str, code: &str, ctrl: bool, meta: bool, shift: bool) -> bool {
    let named = key == "F10" || (key == "Alt" && matches!(code, "AltLeft" | "AltRight"));
    named && !(ctrl || meta || shift)
}

/// The key press that runs command `id` on `os`, if it has one (its own key before a second one; `web` adds the keys of the browser version). `id` is the engine's own id or the window's.
pub fn shortcut_of(os: OperatingSystem, id: &str, web: bool) -> Option<KeyboardShortcut> {
    key_list(os, web).into_iter().filter(|k| k.command == window_id(id)).find_map(|k| parse(k.key))
}

/// Whether the page takes `shortcut` from the browser, if a command of the window has it: **every chord of the command key** (Ctrl, or Command on a Mac), **every function key** and **Alt+Q** (the search box), **except the
/// clipboard's own** (Ctrl+C, Ctrl+X and Ctrl+V with nothing else held: they are the browser's copy, cut and paste events, which the web runner turns into egui's, and a `preventDefault()` on their
/// keys would stop them). **Why more than the keys a browser keeps in a tab ([`BROWSER_KEPT`]):** a key a tab passes to the page is acted on by the browser too, unless the page prevents it, and
/// eframe's web runner prevents only Ctrl+O, Ctrl+P and Ctrl+S, the arrows, Tab, Backspace and Space. Measured with real key presses in Chrome 158 and Firefox 160 (`docs/website.md`, "Measured"):
/// before this, **Ctrl+R (Rotate Right) reloaded the page and lost the drawing**, Ctrl+U (Underline) opened the page's source in a tab, Ctrl+H (Flip) the history, Ctrl+J (Flip Vertical) the
/// downloads, Ctrl+F (Find) the browser's find bar, Ctrl+D (Duplicate) the bookmark box, and Ctrl+L, Ctrl+K and Ctrl+G moved the keyboard to the address bar or the browser's find; and Ctrl+- (Zoom
/// Out) zoomed the browser's page as well as the drawing.
fn page_takes(shortcut: &KeyboardShortcut) -> bool {
    let m = shortcut.modifiers;
    // The title bar's search key off a Mac: a browser may act on Alt and a letter itself. On a Mac the key is a chord of Command.
    let search = m.alt && shortcut.logical_key == Key::Q;
    let chord = m.command || m.ctrl || m.mac_cmd;
    let function = matches!(
        shortcut.logical_key,
        Key::F1 | Key::F2 | Key::F3 | Key::F4 | Key::F5 | Key::F6 | Key::F7 | Key::F8 | Key::F9 | Key::F10 | Key::F11 | Key::F12
    );
    let clipboard = matches!(shortcut.logical_key, Key::C | Key::X | Key::V) && chord && !m.shift && !m.alt;
    (chord || function || search) && !clipboard
}

/// The keys the page of the browser version must take, so that a press the browser would act on does nothing in the browser and runs the window's command: every key press that a command of the
/// window has on `os` (`WEB_ALSO` included) that [`page_takes`] says the page takes. The browser passes them to the page (in a window of its own, in full screen with the keyboard locked, and,
/// for all but the keys of [`BROWSER_KEPT`], in a tab), and the page calls `preventDefault()` on each (`apps/diacraft-web/src/page/web.rs`).
pub fn keys_to_take(os: OperatingSystem) -> Vec<KeyboardShortcut> {
    let mut taken: Vec<KeyboardShortcut> = Vec::new();
    for shortcut in shortcuts_for(os, true).into_iter().map(|b| b.shortcut).filter(page_takes) {
        // A key of the drawing and a key of the text may be the one press.
        if !taken.contains(&shortcut) {
            taken.push(shortcut);
        }
    }
    taken
}

/// The key a command has on `os`: its own, or the Mac's ([`MAC_KEYS`]). `id` is the command's own id (the engine's for an engine command, before the
/// window's stands in for it).
pub(crate) fn key_on(os: OperatingSystem, id: &str, spec: &'static str) -> &'static str {
    if os != OperatingSystem::Mac {
        return spec;
    }
    MAC_KEYS.iter().find(|(command, elsewhere, _)| *command == id && *elsewhere == spec).map_or(spec, |(_, _, mac)| *mac)
}

const fn key(shortcut: &'static str, command: &'static str, params: &'static str, source: &'static str, place: KeyPlace) -> WindowKey {
    WindowKey { shortcut, command, params, source, place }
}

/// The key to show beside the control that runs the window command `command`, as this system writes it (`Ctrl+Alt+R`, `Option+Cmd+R` on a Mac): `None` for a command whose key is not shown
/// (`KEY_SHOWN`) or that has none. The key is the same in a browser, which only adds keys (`web`), so the browser's set is asked.
pub fn hint_for(ctx: &egui::Context, command: &str) -> Option<String> {
    if !KEY_SHOWN.contains(&command) {
        return None;
    }
    shortcut_of(ctx.os(), command, true).map(|shortcut| shown_key(ctx, &shortcut))
}

/// The window command that stands for the engine command `id` when its key is pressed.
fn window_id(id: &str) -> &str {
    ENGINE_KEYS_FOR_THE_WINDOW.iter().find(|(engine, ..)| *engine == id).map_or(id, |(_, window, _)| *window)
}

/// Every key of the window on `os` (`web` adds the keys of the browser version, `WEB_ALSO`): the engine's and the window's commands, the second keys, and the
/// keys of [`WINDOW_KEYS`]. What presses the keys ([`shortcuts_for`]) and what writes them (the help's Keyboard shortcuts and links) read this one list.
pub(crate) fn key_list(os: OperatingSystem, web: bool) -> Vec<Listed> {
    let engine = command_specs().iter().filter_map(|c| c.shortcut.map(|s| (c.id, s)));
    let window = ui_commands().filter_map(|c| c.shortcut.map(|s| (c.id, s)));
    let also = ALSO.iter().map(|(id, s)| (*id, *s));
    let off_mac_also = OFF_MAC_ALSO.iter().filter(|_| os != OperatingSystem::Mac).map(|(id, s)| (*id, *s));
    let mac_also = MAC_ALSO.iter().filter(|_| os == OperatingSystem::Mac).map(|(id, s)| (*id, *s));
    let web_also = WEB_ALSO.iter().filter(|_| web).map(|(id, s)| (*id, *s));
    let desktop_also = DESKTOP_ALSO.iter().filter(|_| !web).map(|(id, s)| (*id, *s));
    let mut all: Vec<Listed> = engine
        .chain(window)
        .chain(also)
        .chain(off_mac_also)
        .chain(mac_also)
        .chain(web_also)
        .chain(desktop_also)
        .map(|(id, s)| Listed { command: window_id(id), params: "", key: key_on(os, id, s), place: Drawing })
        .collect();
    all.extend(WINDOW_KEYS.iter().map(|k| Listed { command: k.command, params: k.params, key: key_on(os, k.command, k.shortcut), place: k.place }));
    all
}

/// The key of the command `command` run with `args` (the text of a JSON object, or nothing) on `os`, as the registry writes it. A control with no parameters
/// whose command has one key, bound with parameters (the Snap & Glue launcher and Alt+F9), has that key.
pub(crate) fn key_for(os: OperatingSystem, web: bool, command: &str, args: &str) -> Option<&'static str> {
    let read = |text: &str| serde_json::from_str::<Value>(text).ok().filter(|_| !text.is_empty());
    let wanted = read(args);
    let id = window_id(command);
    let mine: Vec<Listed> = key_list(os, web).into_iter().filter(|k| k.command == id).collect();
    if let Some(found) = mine.iter().find(|k| read(k.params) == wanted) {
        return Some(found.key);
    }
    match mine.as_slice() {
        [only] if args.is_empty() => Some(only.key),
        _ => None,
    }
}

/// [`shortcuts`], and where `web` the keys of the browser version too (`WEB_ALSO`).
fn shortcuts_for(os: OperatingSystem, web: bool) -> Vec<Binding> {
    let mut all: Vec<Binding> = key_list(os, web)
        .into_iter()
        .filter_map(|k| parse(k.key).map(|shortcut| Binding { id: k.command, params: k.params, shortcut, place: k.place }))
        .collect();
    let count = |m: &Modifiers| [m.alt, m.ctrl, m.shift, m.command, m.mac_cmd].into_iter().filter(|b| *b).count();
    all.shared_sort_by_key(|b| std::cmp::Reverse(count(&b.shortcut.modifiers)));
    all
}

/// Whether `shortcut` was pressed in this frame, and takes the press: **the press must be the shortcut's exactly** ([`press_matches`]), and every such press of the frame is taken, so that nothing
/// else reads it. **A key the layout types with Shift held** (`>` on the full stop's key, `<` on the comma's) comes from the desktop as the symbol, which egui has no key for, with the physical key
/// beside it: the physical key stands in.
fn pressed(ctx: &egui::Context, shortcut: &KeyboardShortcut, place: KeyPlace) -> bool {
    // Before the input is borrowed: `Context::os` reads the context, which `input_mut` holds.
    let os = ctx.os();
    let by_position = matches!(shortcut.logical_key, Key::Period | Key::Comma);
    ctx.input_mut(|i| {
        let mut found = false;
        i.events.retain(|e| {
            let Event::Key { key, physical_key, pressed: true, modifiers, .. } = e else { return true };
            // A key of a text is matched by where on the keyboard it was typed too.
            let hit = if place == Text {
                text_press(os, shortcut, *key, *physical_key, *modifiers)
            } else {
                press_matches(os, shortcut, *key, *modifiers)
                    || (by_position && *physical_key == Some(shortcut.logical_key) && press_matches(os, shortcut, shortcut.logical_key, *modifiers))
            };
            found |= hit;
            !hit
        });
        found
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/commands/shortcuts/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/commands/shortcuts/kani_k23.rs"]
mod kani_k23;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/commands/shortcuts/seams.rs"]
pub mod seams;
