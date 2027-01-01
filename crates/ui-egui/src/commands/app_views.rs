//! The window commands of the program and its views: windows, full screen, KeyTips, the File view, document properties and the program's settings.

use diacraft_engine::{EngineError, Result, shown};
use serde_json::{Map, Value};

use super::{UiCommand, bad, flag, optional_text, optional_whole, text};
use crate::app::DiacraftApp;
use crate::state::BackstagePage;
use crate::window::theme::ThemeChoice;

/// The recent list, the recovery copies and the opening of exported pictures.
pub(super) const RECOVERY_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.recentNumber",
        label: "Show This Number of Recent Documents",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "count: whole number from 0 to 50, how many recent drawings the File views show. Home shows the first ten at most, the Open view this many, and 0 none. The list keeps \
                 every entry, and the favourites show whatever the number. It is the program-wide setting, 50 at first, saved with the person's settings (File, Options, Advanced)",
    },
    UiCommand {
        id: "window.recoveryInterval",
        label: "AutoRecover Interval",
        menu: &["File", "Options", "Save"],
        shortcut: None,
        params: "minutes: whole number from 0 to 120, how many minutes pass between the recovery copies of a drawing with unsaved changes, and 0 writes none. The Save page's box takes 1 to 120 and its check box maps to 0. The person's setting, 10 at first in the desktop program and 2 in the browser, saved with the settings (File, Options, Save)",
    },
    #[cfg(not(target_arch = "wasm32"))]
    UiCommand {
        id: "window.keepLastVersion",
        label: "Keep the Last Version of a Drawing Closed Without Saving",
        menu: &["File", "Options", "Save"],
        shortcut: None,
        params: "on: true or false, whether the desktop program keeps the last version of a drawing that is closed without saving, for 7 days under File, Recover. Turning it off deletes none of the versions kept, which the Options dialog asks about. The person's setting, on at first, saved with the settings (File, Options, Save)",
    },
    UiCommand { id: "window.recover", label: "Recover Drawings", menu: &["File"], shortcut: None, params: "none" },
    #[cfg(not(target_arch = "wasm32"))]
    UiCommand {
        id: "window.openExported",
        label: "Open a Picture After Exporting It",
        menu: &["File", "Options", "Save"],
        shortcut: None,
        params: "on: true or false, whether the desktop program opens an exported picture (PNG, JPG, GIF, TIFF, BMP, SVG, EMF or WMF) with the system's program for its type, after a person exports it. A program's export opens nothing. The person's setting, on at first, saved with the settings (File, Options, Save)",
    },
];

/// The ribbon's collapse.
pub(super) const RIBBON_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.ribbon",
    label: "Collapse the Ribbon",
    menu: &["Window"],
    shortcut: Some("Cmd+F1"),
    params: "collapsed: true or false, and without it the ribbon is toggled",
}];

/// ScreenTip settings.
pub(super) const TIP_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.screentipStyle",
        label: "ScreenTip Style",
        menu: &["File", "Options", "General"],
        shortcut: None,
        params: "style: descriptions, names or none. What the tips of the ribbon, the Quick Access Toolbar, menus and the File view show: the feature descriptions and Learn more (the default), the names and why a control is off, or no tip. One of the person's settings",
    },
    UiCommand {
        id: "window.otherTips",
        label: "Show Other ScreenTips",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "shown: true or false, and without it the setting is turned on or off. The tips that neither the ScreenTip style nor Show Shapes window ScreenTips governs: those of the status bar, the panes, the page tabs, the dialogs and the hover texts a drawing carries. One of the person's settings, on at first",
    },
    UiCommand {
        id: "window.tipKeys",
        label: "Show Shortcut Keys in ScreenTips",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "shown: true or false, and without it the setting is turned on or off: whether the title of a tip says its key in brackets. One of the person's settings, on at first",
    },
];

/// Display settings and the File view.
pub(super) const FILE_VIEW_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.displayLanguage",
        label: "Display Language",
        menu: &["File", "Options", "Language"],
        shortcut: None,
        params: "code: text, auto (the system's preferred languages) or the code of an offered language (en, de, fr and the others Options lists), in any case. The window shows it from the next frame, \
                 with no restart, and keeps it with the person's settings, auto at first. Another code is refused in words, and no dialog opens (File, Options, Language)",
    },
    UiCommand {
        id: "window.regionalFormat",
        label: "Regional Format",
        menu: &["File", "Options", "Language"],
        shortcut: None,
        params: "format: system or language. How the dates of print headers and footers are written: system by the system's regional settings, language by those of the language of the window. \
                 One of the person's settings, system at first (File, Options, Language)",
    },
    UiCommand {
        id: "window.newScreenOnLaunch",
        label: "Show New Screen on Launch",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is turned on or off. One of the person's settings, off at first, and it takes effect at the next start (File, Options, Advanced)",
    },
    UiCommand {
        id: "window.showActionTags",
        label: "Show Action Tags on Shapes",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is turned on or off. Whether the buttons of action tags show beside the shapes. Off, no button shows, and the rows of the tags stand in the shape's own right-click menu. One of the person's settings, on at first",
    },
    UiCommand {
        id: "window.statusBar",
        label: "Customize Status Bar",
        menu: &["Window"],
        shortcut: None,
        params: "item: text, an item of the Customize Status Bar menu by its name or its key. The keys are page_number, width, height, length, angle, language, permissions, macro_recording, upload_status, zoom_to_fit, pan_zoom_window, switch_windows, view_shortcuts, zoom_slider or zoom; shown: true or false, and without it the item is turned. It is one of the person's settings, and nothing of the drawing",
    },
    UiCommand {
        id: "window.tab",
        label: "Open a Ribbon Tab",
        menu: &["Window"],
        shortcut: None,
        params: "tab: text, the label of the tab (Home, Insert, ...)",
    },
    UiCommand {
        id: "window.theme",
        label: "Theme",
        menu: &["Window"],
        shortcut: None,
        params: "theme: text, system, light or dark (system follows the desktop and is light where the platform reports no colours), kept with your settings",
    },
    UiCommand {
        id: "window.backstage",
        label: "File View",
        menu: &["File"],
        shortcut: None,
        params: "page: text, `Home`, `New`, `Open` (not in the browser version), `Info` or `Print` to open the File view on it, or `close` to leave it",
    },
    UiCommand {
        id: "window.customProperties",
        label: "Custom Properties...",
        menu: &["File"],
        shortcut: None,
        params: "close: true to close the Custom Properties dialog without sending anything, and without it the dialog opens on the drawing's custom properties (OK sends one \
                 `document.set_properties` with the rows changed, and Cancel nothing)",
    },
    UiCommand {
        id: "window.openView",
        label: "Open",
        menu: &["File"],
        shortcut: Some("Cmd+O"),
        // The File view opens on its Open page with the Recent place chosen and the first recent drawing focused; Ctrl+F12 runs file.open's dialog. Not in the browser
        // version, which has no Open page: there Ctrl+O is the page's file chooser.
        params: "none",
    },
    UiCommand {
        id: "window.recent",
        label: "Recent Drawings",
        menu: &["File", "Open"],
        shortcut: None,
        params: "action: text, list, open or remove. `list` answers the recent drawings, most recent first, as drawings (each with path, name, at and favorite) and count. \
                 Through the control channel with --automation-read-root, it answers only those inside the read roots. `open` opens the drawing at path as file.open does, \
                 with no question about unsaved changes and nothing put on the list. Only what a person opens in the window is listed. `remove` takes path off the list of \
                 recent drawings and the favourites, and leaves the file where it is; path: text, the drawing's path as the list keeps it, for open and remove",
    },
    UiCommand {
        id: "window.templateDetail",
        label: "Template Detail",
        menu: &["File", "New"],
        shortcut: None,
        params: "template: text, optional, the id of a template in template.list. The File view opens on `New` with the detail of that template in place \
                 of the gallery, the page a press on its tile shows. Create makes the drawing and Close goes back; close: true to go back to the gallery",
    },
    UiCommand {
        id: "window.sampleDetail",
        label: "Sample Detail",
        menu: &["File", "New"],
        shortcut: None,
        params: "sample: text, optional, the id of a sample in sample.list: the File view opens on `New`, Sample Diagrams, with the \
                 information pane of that sample (Open makes the drawing and Close goes back); close: true to close the information pane",
    },
];

/// Developer mode and KeyTips.
pub(super) const DEVELOPER_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.developer",
        label: "Show the Developer Tab",
        menu: &["Window"],
        shortcut: None,
        params: "on: true or false, and without it the tab is toggled. One of the person's settings, off at first and kept with them, and in no drawing. It is not Run in developer mode, which `window.developerMode` sets",
    },
    UiCommand {
        id: "window.developerMode",
        label: "Run in Developer Mode",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting turns the other way. One of the person's settings, off at first and kept with them, and in no drawing. It is not the Developer tab, which `window.developer` shows",
    },
    UiCommand {
        id: "window.keyTips",
        label: "KeyTips",
        menu: &["Window"],
        shortcut: None,
        params: "show: true or false, optional. True shows the first level of the ribbon's KeyTips as the key that shows them does (over the File view, that view's boxes). False hides the boxes of whatever level shows, with the menu or folded group's card they are in. Without it they turn the other way. On a Mac desktop that holds only once window.macKeyTips chose a key, and not with a dialog or Presentation Mode over the window",
    },
    UiCommand {
        id: "window.undoList",
        label: "Undo Several Steps",
        menu: &["Window"],
        shortcut: None,
        params: "open: true or false, optional (default true). True opens the list of steps beside Undo, with the text being edited sent first, and false shuts it; mark: whole number, optional, the rows to mark from the first, 0 for none. A mark past the last row is refused, with nothing changed",
    },
    UiCommand {
        id: "window.macKeyTips",
        label: "Show KeyTips With",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "key: off, option or shift_option. What shows the ribbon's KeyTips on a Mac: nothing (the default), a tap of Option, or a tap of Shift with Option. One of the person's settings, in the desktop version on a Mac only",
    },
];

/// Options, About and the program's windows.
pub(super) const PROGRAM_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.options",
        label: "Options",
        menu: &["File"],
        shortcut: None,
        params: "tab: text, General, Proofing, Save, Language, Customize Ribbon, Quick Access Toolbar or Advanced (General when left out). The Options dialog opens on it with what the window holds. The General page shows the choice of ScreenTip style, the box Collapse the Search box by default, the Color theme list and the boxes Name and Initials. The Proofing page shows the spelling boxes, and the Save page the AutoRecover row, a check box and a box of minutes, and in the desktop program the box Open a picture after exporting it. \
                 The Language page shows the display language, the editing languages and the regional format, and the Customize Ribbon page the Developer tab's box. The Advanced page shows the boxes Select shapes partially within area, Pressing ENTER commits shape text, Minimum distance between doubled connection points, the box Enable AutoConnect, the Freeform precision slider, the Freeform smoothing slider, the box Zoom with the mouse wheel and the box Maximum number of undos, Show Shapes window ScreenTips, Show other ScreenTips, Show shortcut keys in ScreenTips, Show Action Tags on shapes and Enable transitions. It also shows the box Show this number of Recent Documents, the box `Show New screen on launch`, on a Mac desktop the choice Show KeyTips with, and the box Run in developer mode. The Quick Access Toolbar page shows the commands to choose from and the toolbar, with Add, Remove, Move Up, Move Down, Reset and the box for the place below the ribbon. OK sends `proofing.options`, `window.recoveryInterval`, `window.openExported`, `window.displayLanguage`, `language.editing`, `window.regionalFormat`, \
                 `window.screentipStyle`, `window.collapseSearch`, `window.theme`, `window.developer`, `window.selectPartially`, `window.enterEndsText`, `window.miniToolbarOnSelection`, `window.connectionMinGap`, `window.enableAutoConnect`, `window.freeformPrecision`, `window.zoomWithWheel`, `window.freeformSmoothing`, `window.macKeyTips` (on a Mac desktop), `window.recentNumber`, `window.maxUndos`, `window.shapesTips`, `window.otherTips`, `window.tipKeys`, `window.newScreenOnLaunch`, `window.developerMode`, `window.showActionTags`, `window.transitions`, `window.quickAccess` and `comment.author` for what was changed; close: true to close the dialog without changing anything",
    },
    UiCommand {
        id: "app.about",
        label: "About DiaCraft",
        menu: &["File"],
        shortcut: None,
        params: "close: true to close the panel at once, and without it the panel opens. It is the octopus cover over the whole popup, with the version, the git release, the year and the licence with a link to \
                 each of its two pages. It has a link to the third-party licences, which runs `app.licenses`. It has no timer, and goes on a click outside the links or on Escape, as the splash at the start does",
    },
    UiCommand {
        id: "app.licenses",
        label: "Third-Party Licenses",
        menu: &["File"],
        shortcut: None,
        params: "close: true to close the window at once, and without it the window opens. It shows THIRD-PARTY-LICENSES.txt, the libraries DiaCraft is built from and the licences they are \
                 under, in a list. The list scrolls with the wheel, the bar, Page Up, Page Down, Home, End and the arrow keys. The window needs no drawing and goes on Escape or its Close button",
    },
    UiCommand {
        id: "app.feedback",
        label: "Feedback",
        menu: &["Help"],
        shortcut: None,
        params: "open: true or false, optional (default true). It makes the address for filing an issue on DiaCraft's public repository, with the version, the system and the \
                 language filled in and a heading for the person's words. It opens it in the browser and answers url and opened. DiaCraft sends nothing: the person reads and \
                 edits the page. With false it answers the address and opens nothing. A program's call opens nothing unless DiaCraft was started with --automation-open-links",
    },
    UiCommand { id: "app.ownWindow", label: "Open in Its Own Window", menu: &["File"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.fullScreen",
        label: "Full Screen",
        menu: &["View", "Views"],
        shortcut: None,
        params: "on: true or false, optional: true goes to full screen with the keyboard locked (a click is what lets the browser do it), false leaves it, and without it the window turns the other way from how it is",
    },
    UiCommand { id: "app.closeWindow", label: "Close Window", menu: &["File"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.presentation",
        label: "Presentation Mode",
        menu: &["View", "Views"],
        shortcut: Some("F5"),
        params: "on: true or false, optional. With true, the drawing's pages show one at a time in full screen with nothing but the page, starting on the page on view. When a background page is on view, it starts on the first page that is not a background. With false it ends and gives back the window as it was, and without it the mode turns the other way from how it is",
    },
    UiCommand { id: "window.newView", label: "New Window", menu: &["View", "Window"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.openGroup",
        label: "Open Group",
        menu: &["Home", "Arrange", "Group"],
        shortcut: None,
        params: "id: whole number, optional, the id of a group, and without it the group selected; page: whole number, optional, the id of its page (default: the page on view). A window that shows the members of the group alone comes to the front, opened first where there is none. The answer is {view}, its id among `views` of the window's state",
    },
    UiCommand {
        id: "window.showView",
        label: "Switch Windows",
        menu: &["View", "Window"],
        shortcut: None,
        params: "view: whole number, the id of a window that `views` or `drawings` of the window's state lists, which comes to the front on its page with its zoom and its selection, and brings its drawing with it",
    },
    UiCommand { id: "window.nextView", label: "Next Window", menu: &["View", "Window"], shortcut: Some("Cmd+F6"), params: "none" },
    UiCommand { id: "window.previousView", label: "Previous Window", menu: &["View", "Window"], shortcut: Some("Cmd+Shift+F6"), params: "none" },
    UiCommand {
        id: "window.closeView",
        label: "Close Window",
        menu: &["View", "Window"],
        shortcut: None,
        params: "view: whole number, optional, the id of the window to close, and without it the window in front. Only the window closes and the drawing stays open, and the drawing's only window cannot be closed",
    },
    UiCommand {
        id: "window.arrangeAll",
        label: "Arrange All",
        menu: &["View", "Window"],
        shortcut: Some("Shift+F7"),
        params: "tiling: side_by_side or stacked, optional (default side_by_side). Every window of every open drawing stands beside the others in the drawing area, in columns or in rows, and in a grid \
                 from four windows on. `tiles` of the window's state says which window stands where. Windows that have no room stay in their tabs, those longest behind first",
    },
    UiCommand { id: "window.cascade", label: "Cascade", menu: &["View", "Window"], shortcut: Some("Alt+F7"), params: "none" },
    UiCommand {
        id: "window.maximizeView",
        label: "Maximize Window",
        menu: &["View", "Window"],
        shortcut: Some("Cmd+F10"),
        params: "view: whole number, optional, the id of a window that `views` or `drawings` of the window's state lists, and without it the window in front. It comes to the front and fills the drawing area, and the windows no longer stand together",
    },
    UiCommand { id: "window.restoreView", label: "Restore Window", menu: &["View", "Window"], shortcut: Some("Cmd+F5"), params: "none" },
    UiCommand {
        id: "window.openDrawing",
        label: "Open in a New Tab",
        menu: &["File"],
        shortcut: None,
        params: "path: text, a file that opens as file.open opens it; template: text, the id of a built-in template or the path of a template file; sample: text, the id of a sample diagram. One of the three, and the \
                 drawing opens in a tab of its own in front of the others, which stay as they are. A start drawing that nobody touched gives way to it, and a file that is open already goes to its tab",
    },
    UiCommand {
        id: "window.moveDrawing",
        label: "Move Tab",
        menu: &["View", "Window"],
        shortcut: None,
        params: "drawing: whole number, the number of a drawing that `drawings` of the window's state lists; to: whole number, the place from 1 that it takes in the row of tabs. A place past the end is the end. \
                 The drawing moves with all its windows, the drawing in front stays in front, and nothing of a drawing changes",
    },
    UiCommand {
        id: "window.closeDrawing",
        label: "Close",
        menu: &["File"],
        shortcut: None,
        params: "drawing: whole number, optional, the number of a drawing that `drawings` of the window's state lists, and without it the drawing in front. It closes with all its windows, and after the last drawing \
                 the File view shows Home; discard: true or false, optional (default false). Changes that are not saved are refused in words and nothing is asked, and with true they are let go",
    },
];

impl DiacraftApp {
    /// Whether the program or view command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn app_views_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // The detail of a template and the pane of a sample make the drawing with `file.new`.
            "window.templateDetail" | "window.sampleDetail" => self.command_enabled("file.new"),
            // The Custom Properties dialog sends `document.set_properties`, which needs a document.
            "window.customProperties" => self.command_enabled("document.set_properties"),
            // The browser version's own commands (`page_host.rs`): they need the page of a browser.
            "app.ownWindow" => self.own_window_enabled(),
            "window.fullScreen" => self.full_screen_enabled(),
            "app.closeWindow" => self.close_window_enabled(),
            // Presentation Mode (`presentation.rs`): with a drawing, and not from the File view or a dialog.
            "window.presentation" => self.presentation_enabled(),
            // The views of the open drawings (`drawing_views.rs`): with a drawing, and with the room the limits leave.
            "window.newView" | "window.showView" | "window.nextView" | "window.previousView" | "window.closeView" => self.view_command_enabled(id),
            "window.openGroup" => self.group_to_open().map(|_| ()),
            "window.arrangeAll" | "window.cascade" | "window.maximizeView" | "window.restoreView" => self.tiles_verdict(id),
            "window.closeDrawing" => self.close_drawing_verdict(),
            // The ribbon's KeyTips (`ribbon/keytips.rs`): where a key shows them, with no dialog or Presentation Mode over the window, and shown from nothing not over the File view.
            "window.keyTips" => self.keytips_enabled(),
            "window.macKeyTips" => self.mac_keytips_enabled(),
            // The list beside Undo (`window/title_bar/undo_list.rs`): with a step to take back and nothing over the window.
            "window.undoList" => self.undo_list_enabled(),
            // The Open page is the desktop's: in the browser version Ctrl+O is the page's chooser, which this command does not open (a program's call opens no dialog).
            "window.openView" => self.open_view_enabled(),
            // Recover Drawings lists the copies a start found: with none, it is greyed in the File view and refused here.
            "window.recover" => self.recover_verdict(),
            _ => return None,
        })
    }

    /// Runs the program or view command `id`; `None` for an id of another area.
    pub(super) fn app_views_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.customProperties" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.ui.doc_properties = None;
                } else {
                    self.open_custom_properties()?;
                }
            }
            "window.recover" => self.show_recovery(),
            "window.backstage" => {
                let page = backstage_page(id, text(id, p, "page")?)?;
                if (page == Some(BackstagePage::Print) && !self.can_open_print())
                    || (page == Some(BackstagePage::Info) && self.session().document().is_none())
                {
                    return Err(EngineError::Disabled { cmd: id.to_owned(), reason: "no document open".to_owned() });
                }
                if page == Some(BackstagePage::Open) && self.browser_files() {
                    return Err(EngineError::Disabled { cmd: id.to_owned(), reason: "the browser version has no Open page".to_owned() });
                }
                self.ui.new_page.close_detail();
                self.ui.backstage = page;
            }
            "window.openView" => self.show_open_page(),
            "window.recent" => return self.recent_command(p).map(Some),
            "window.templateDetail" => self.template_detail_command(p)?,
            "window.sampleDetail" => self.sample_detail_command(p)?,
            "window.keyTips" => self.set_keytips(flag(id, p, "show")?),
            "window.undoList" => {
                let (open, mark) = (flag(id, p, "open")?.unwrap_or(true), optional_whole(id, p, "mark")?);
                let mark = mark.map(|n| usize::try_from(n).unwrap_or(usize::MAX));
                self.set_undo_list(open, mark).map_err(|why| bad(id, why))?;
            }
            "window.macKeyTips" => {
                let word = text(id, p, "key")?;
                let choice = crate::ribbon::keytips::MacKeyTips::from_word(word).ok_or_else(|| {
                    let [off, option, shift_option] = crate::ribbon::keytips::MacKeyTips::WORDS;
                    bad(id, format!("`key` must be {off}, {option} or {shift_option}"))
                })?;
                self.set_mac_keytips(choice);
            }
            "app.about" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_splash();
                } else {
                    self.show_about();
                }
            }
            "app.feedback" => return self.feedback_command(p).map(Some),
            "app.ownWindow" => self.run_own_window(),
            "window.fullScreen" => self.run_full_screen(flag(id, p, "on")?),
            "window.showActionTags" => self.set_show_action_tags(flag(id, p, "on")?.unwrap_or(!self.show_action_tags())),
            "app.closeWindow" => self.ask_to_close(),
            "window.presentation" => self.run_presentation(flag(id, p, "on")?),
            "window.newView" | "window.showView" | "window.nextView" | "window.previousView" | "window.closeView" => self.run_view_command(id, p)?,
            "window.openGroup" => return self.open_group_command(p).map(Some),
            "window.arrangeAll" | "window.cascade" | "window.maximizeView" | "window.restoreView" => self.run_tiles_command(id, p)?,
            "window.openDrawing" => return self.open_drawing_command(p).map(Some),
            "window.moveDrawing" => self.move_drawing_command(p)?,
            "window.closeDrawing" => self.close_drawing_command(p)?,
            "app.licenses" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_licenses();
                } else {
                    // The About panel hands over to the window: both are modals, and the window is the one that is wanted.
                    self.close_splash();
                    self.open_licenses();
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Runs the command `id` that changes a setting of the program; `None` for an id of another area.
    pub(super) fn preferences_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.ribbon" => self.ui.ribbon_collapsed = flag(id, p, "collapsed")?.unwrap_or(!self.ui.ribbon_collapsed),
            "window.screentipStyle" => {
                let style = crate::help::ScreenTipStyle::from_word(text(id, p, "style")?)
                    .ok_or_else(|| bad(id, "`style` must be descriptions, names or none"))?;
                self.set_screentip_style(style);
            }
            "window.otherTips" => {
                let shown = flag(id, p, "shown")?.unwrap_or(!self.other_tips());
                self.set_other_tips(shown);
            }
            "window.tipKeys" => {
                let shown = flag(id, p, "shown")?.unwrap_or(!self.tip_keys());
                self.set_tip_keys(shown);
            }
            "window.recentNumber" => {
                let most = crate::backstage::recent_menu::MOST_RECENT_COUNT;
                let wrong = || bad(id, format!("`count` must be a whole number from 0 to {most}"));
                let count = optional_whole(id, p, "count").map_err(|_| wrong())?.filter(|n| *n <= most).ok_or_else(wrong)?;
                self.set_recent_count(count);
            }
            "window.maxUndos" => self.run_max_undos(p)?,
            "window.recoveryInterval" => {
                let wrong = || bad(id, "minutes must be a whole number from 0 to 120");
                let minutes = optional_whole(id, p, "minutes")
                    .map_err(|_| wrong())?
                    .filter(|value| *value <= u32::from(crate::host::prefs_host::MOST_RECOVERY_MINUTES))
                    .and_then(|value| u16::try_from(value).ok())
                    .ok_or_else(wrong)?;
                self.set_recovery_interval(minutes);
            }
            #[cfg(not(target_arch = "wasm32"))]
            "window.keepLastVersion" => self.set_keep_last_version(on_or_off(id, p)?),
            #[cfg(not(target_arch = "wasm32"))]
            "window.openExported" => self.set_open_exported_picture(on_or_off(id, p)?),
            "window.displayLanguage" => self.set_display_language(text(id, p, "code")?).map_err(|words| bad(id, words))?,
            "window.regionalFormat" => {
                let format = crate::window::i18n::RegionalFormat::from_word(text(id, p, "format")?)
                    .ok_or_else(|| bad(id, "`format` must be system or language"))?;
                self.set_regional_format(format);
            }
            "window.newScreenOnLaunch" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.new_screen_on_launch());
                self.set_new_screen_on_launch(on);
            }
            "window.statusBar" => {
                let name = text(id, p, "item")?;
                let item = crate::window::status_menu::StatusItem::find(name)
                    .ok_or_else(|| bad(id, format!("`item` must be an item of the Customize Status Bar menu, not `{}`", shown(name, 40))))?;
                self.turn_status_item(item, flag(id, p, "shown")?);
            }
            "window.tab" => self.open_tab(text(id, p, "tab")?)?,
            "window.theme" => {
                let word = text(id, p, "theme")?;
                let choice = ThemeChoice::from_word(word)
                    .ok_or_else(|| bad(id, format!("`theme` must be system, light or dark, not `{}`", shown(word, 32))))?;
                self.set_theme_choice(choice);
            }
            "window.developer" => self.turn_developer_tab(flag(id, p, "on")?.unwrap_or(!self.developer_tab())),
            "window.developerMode" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.developer_mode());
                self.set_developer_mode(on);
            }
            "window.enterEndsText" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.enter_ends_text());
                self.set_enter_ends_text(on);
            }
            "window.miniToolbarOnSelection" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.mini_on_selection());
                self.set_mini_on_selection(on);
            }
            "window.options" => self.options_window(id, p)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// `window.developer`: turned off while it is in front, the Developer tab gives way to Home.
    fn turn_developer_tab(&mut self, on: bool) {
        self.set_developer_tab(on);
        if !on && self.ui.tab == crate::ribbon::spec::DEVELOPER_TAB {
            self.ui.tab = crate::state::FIRST_TAB.to_owned();
        }
    }

    /// `window.options {tab?, close?}`: opens the Options dialog on the tab named (General when left out), or closes it.
    fn options_window(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_options_dialog();
        } else {
            let tab = match optional_text(id, p, "tab")? {
                None => crate::backstage::options_dialog::OptionsTab::General,
                Some(name) => crate::backstage::options_dialog::OptionsTab::from_name(name).ok_or_else(|| {
                    let names: Vec<&str> = crate::backstage::options_dialog::OptionsTab::ALL.iter().map(|tab| tab.name()).collect();
                    bad(id, format!("no tab `{}`; the tabs that work are: {}", shown(name, 32), names.join(", ")))
                })?,
            };
            self.open_options_dialog(tab);
        }
        Ok(())
    }

    fn open_tab(&mut self, label: &str) -> Result<()> {
        // What decides whether a tab of the drawing's shows is read as a frame draws the ribbon. A program that drops a position and asks for its tab at once
        // has seen no frame since.
        self.refresh_container_view();
        self.refresh_swimlane_view();
        self.refresh_org_view();
        let names = crate::ribbon::spec::tab_names(self.tab_context());
        match names.iter().find(|n| n.eq_ignore_ascii_case(label)) {
            Some(&crate::ribbon::spec::FILE_TAB) => self.ui.backstage = Some(BackstagePage::Home),
            Some(name) => {
                self.ui.tab = (*name).to_owned();
                self.ui.ribbon_collapsed = false;
            }
            None => return Err(bad("window.tab", format!("no tab `{}`; the tabs are: {}", shown(label, 32), names.join(", ")))),
        }
        Ok(())
    }

    /// The tabs that show now.
    pub fn tab_context(&self) -> crate::ribbon::spec::TabContext {
        crate::ribbon::spec::TabContext {
            developer: self.developer_tab(),
            org_chart: self.org_chart_present(),
            container: self.container_selected(),
            swimlane: self.swimlane_present(),
            sheet: self.sheet_tab_shown(),
        }
    }
}

fn backstage_page(cmd: &str, page: &str) -> Result<Option<BackstagePage>> {
    if page.eq_ignore_ascii_case("close") {
        return Ok(None);
    }
    BackstagePage::from_name(page)
        .map(Some)
        .ok_or_else(|| bad(cmd, format!("no File view page `{}`; the pages are Home, New, Open, Info, Print, or close", shown(page, 32))))
}

/// The `on` of a command that cannot do without it.
#[cfg(not(target_arch = "wasm32"))]
fn on_or_off(cmd: &str, p: &Map<String, Value>) -> Result<bool> {
    flag(cmd, p, "on")?.ok_or_else(|| bad(cmd, "`on` must be true or false"))
}
