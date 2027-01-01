//! `[interface]`: the settings of the window that are not the engine's.

use diacraft_engine::draw::conn_points::{DEFAULT_MIN_GAP, MAX_MIN_GAP, MIN_MIN_GAP};
use diacraft_engine::draw::pen::DEFAULT_SMOOTHING;
use diacraft_engine::lengths::length_text;
use diacraft_engine::said;
use diacraft_i18n::filled;
use diacraft_units::Unit;
use serde::{Deserialize, Serialize};

use super::comment_author::author_of;
use crate::help::ScreenTipStyle;
use crate::panes::external_data::DataDock;
use crate::ribbon::keytips::MacKeyTips;
use crate::window::i18n::{RegionalFormat, names_a_language};
use crate::window::theme::ThemeChoice;

/// The minutes between recovery copies at first (File, Options, Save; lists AutoRecover's value, every 10 minutes).
pub(crate) const DEFAULT_RECOVERY_MINUTES: u16 = 10;

/// The minutes between recovery copies in the browser at first: a page ends more easily than a program, and the browser may drop one in the background without a word.
pub(crate) const DEFAULT_BROWSER_RECOVERY_MINUTES: u16 = 2;

/// The most minutes between recovery copies: the Save page's box takes 1 to this, and the command 0 (no copies) to this (0 to 120).
pub(crate) const MOST_RECOVERY_MINUTES: u16 = 120;

/// The most of the Freeform precision (File, Options, Advanced): 0 is Tight and 10 is Loose.
pub(crate) const MOST_FREEFORM_PRECISION: u8 = 10;

/// The most of the Freeform smoothing (File, Options, Advanced): 0 is Tight and 10 is Loose.
pub(crate) const MOST_FREEFORM_SMOOTHING: u8 = 10;

/// The most undo steps a drawing keeps (File, Options, Advanced; `window.maxUndos`): 1000 at first, the engine's `History::DEFAULT_LIMIT`.
pub(crate) const MOST_UNDOS: u32 = 1_000;

/// `[interface]`: the settings of the window that are not the engine's. Fields are added here by the designs that need them, each with
/// `#[serde(default)]` and a default, so that a field added changes nothing in the store; a key a build does not know stays in the file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InterfacePrefs {
    /// The language of the window's words (File, Options, Language; `window.displayLanguage`): `auto`, which follows the system's preferred languages (English when none
    /// matches), or the code of an offered language (`en`, `de`). A file that has none reads `auto`. It is separate from the drawing's text language.
    pub language: String,
    /// How the dates of print headers and footers are written (File, Options, Language; `window.regionalFormat`): `system`, by the system's regional settings, or
    /// `language`, by the language the window is shown in. A file that has none reads `system`. A word it does not know is `system`, and said.
    pub region: String,
    /// The least distance between the points a doubling of connection points makes, in paper inches, from [`MIN_MIN_GAP`] to [`MAX_MIN_GAP`] (File, Options, Advanced;  `window.connectionMinGap`).
    /// A file that has none reads the default, 3 mm.
    pub connection_min_gap: f64,
    /// Show Shapes window ScreenTips (File, Options, Advanced; `window.shapesTips`): a master's tile shows its name in a tooltip. A file that has none
    /// reads the default, on.
    pub shapes_window_tips: bool,
    /// Show this number of Recent Documents (File, Options, Advanced; `window.recentNumber`): how many recent drawings the list keeps, 0 to
    /// `crate::recent_menu::MOST_RECENT_COUNT`; 0 keeps none, and the favourites stay. A file that has none reads the default, 50.
    pub recent_count: u32,
    /// Show New screen on launch (File, Options, Advanced; `window.newScreenOnLaunch`): the next start shows the File view on Home, with the new blank drawing behind it.
    /// A file that has none reads the default, off.
    pub new_screen_on_launch: bool,
    /// Show KeyTips with, on a Mac (File, Options, Advanced; `window.macKeyTips`): `off`, `option` or `shift_option`. A file that
    /// has none reads the default, off. A word it does not know is off, and said.
    pub mac_keytips: String,
    /// Save AutoRecover information every this many minutes (File, Options, Save; `window.recoveryInterval`): how often the desktop program writes a recovery copy of a drawing with
    /// unsaved changes, 0 to `MOST_RECOVERY_MINUTES`; 0 writes none (the Save page's box is clear). A file that has none reads the default, ten. The browser has a number of its own.
    pub recovery_minutes: u16,
    /// The same row in the browser: how often a page copies a drawing with unsaved changes into the browser's own storage, 0 to `MOST_RECOVERY_MINUTES`; 0 writes none. A store that has
    /// none reads the default, two.
    pub browser_recovery_minutes: u16,
    /// Open file after publishing (the Publish as PDF card): the tick of the last publish. A file that has none reads the default, off.
    pub open_published: bool,
    /// Keep the last version of a drawing I close without saving (File, Options, Save; `window.keepLastVersion`): the desktop program keeps it for 7 days under File, Recover.
    /// A file that has none reads the default, on. It does not depend on the interval above.
    pub keep_last_version: bool,
    /// Open a picture after exporting it (File, Options, Save; `window.openExported`): the desktop program opens an exported picture with the system's program for its type. A file
    /// that has none reads the default, on.
    pub open_exported_picture: bool,
    /// `[interface.status_bar]`: which items of Customize Status Bar are ticked (a right click on the bar; `window.statusBar`). A file that has none of a key
    /// reads that item's first-run state: ticked, but for Pan & Zoom Window.
    pub(crate) status_bar: crate::window::status_menu::StatusBarPrefs,
    /// The Quick Access Toolbar: its buttons in order, whether it stands below the ribbon and whether it is hidden (`window.quickAccess`).
    pub(crate) quick_access: crate::window::title_bar::QuickAccessPrefs,
    /// The newest version of DiaCraft whose window this person has started (`help/update.rs`), as `0.2.7`, or empty before the first: the start of a
    /// newer one says so once. A file that has none reads the default, empty.
    pub last_seen_version: String,
    /// The commands last run from the title bar's search box, newest first: ids of controls and commands, at most five, each at most 64 bytes.
    /// A file that has none reads none, and an id the window no longer knows is dropped when it is read.
    pub recent_search: Vec<String>,
    /// The files the Data Selector and Quick Import offer again from the arrow of their path box (`features/data/file/recent.rs`): the files imported before, newest first, at most ten, as typed
    /// or chosen. A file that no longer exists stays. A file that has none reads none, and an entry that is empty, too long, repeated or past the tenth is dropped when it is read. The
    /// desktop program keeps and reads the list; the browser keeps the files of its own run only and writes none.
    pub data_files: Vec<String>,
    /// The symbols put into text last, newest first, at most sixteen, each one character (`insert/symbol/recent.rs`), shown under the code box of the Symbol
    /// dialog. A file that has none reads none, and an entry that is not one character, is a control, stands twice or is past the sixteenth is dropped when it is read.
    pub recent_symbols: Vec<String>,
    /// The colors picked from More Colors or from the Recent Colors themselves, newest first, at most ten (`ribbon/palette.rs`), each as `#rrggbb`. A file that has none
    /// reads none, and an entry that is not a color, stands twice or is past the tenth is dropped when it is read.
    pub recent_colors: Vec<String>,
    /// Collapse the Search box by default (File, Options, General): the title bar's search box shrinks to a magnifier. A file that has none reads
    /// the default, off. Read and written through `DiacraftApp::search_collapsed` and
    /// [`DiacraftApp::set_search_collapsed`](crate::app::DiacraftApp::set_search_collapsed).
    pub collapse_search: bool,
    /// The ScreenTip style (File, Options, General; `window.screentipStyle`): `descriptions`, `names` or `none`. A file that has none reads
    /// the default, `descriptions`. A word it does not know is `descriptions`, and said.
    pub screentip_style: String,
    /// Show other ScreenTips (File, Options, Advanced; `window.otherTips`): the tips that neither the ScreenTip style nor Show Shapes window ScreenTips governs. A
    /// file that has none reads the default, on.
    pub other_tips: bool,
    /// Show shortcut keys in ScreenTips (File, Options, Advanced; `window.tipKeys`): a tip's title says its key. A file that has none reads the default, on.
    pub tip_keys: bool,
    /// Where the External Data window was docked last (its header menu, `window.externalData`): `bottom`, below the drawing, or `right`, a pane of the right dock. A
    /// new window docks it there. A file that has none reads the default, `bottom`. A word it does not know is `bottom`, and said.
    pub external_data_dock: String,
    /// `[interface.docks]`: how the panes and the Shapes window are arranged (`panes/dock/kept.rs`): which are open, where each docks or floats, its size, its tabs, and
    /// whether it hides by itself. A file that has none reads the arrangement of a first start. What the window does not know or cannot use is left out, and said.
    pub(crate) docks: crate::panes::DocksPrefs,
    /// Run in developer mode (File, Options, Advanced; `window.developerMode`): the program's own setting, never written into a drawing. A file that has none reads the
    /// default, off. Read and written through [`DiacraftApp::developer_mode`](crate::app::DiacraftApp::developer_mode) and
    /// `DiacraftApp::set_developer_mode`.
    pub developer_mode: bool,
    /// Show the Developer tab (File, Options, Customize Ribbon; `window.developer`): the program's own setting, never written into a drawing. A file that has none
    /// reads the default, off. A value that is not true or false reads off, with no note. Read and written through
    /// [`DiacraftApp::developer_tab`](crate::app::DiacraftApp::developer_tab) and `DiacraftApp::set_developer_tab`. It is separate from Run in developer mode.
    #[serde(default, deserialize_with = "developer_tab_or_off")]
    pub developer_tab: bool,
    /// Show Action Tags on shapes (File, Options, Advanced; `window.showActionTags`). A file that has none reads the default, on. Read and written through
    /// `DiacraftApp::show_action_tags` and `DiacraftApp::set_show_action_tags`.
    pub show_action_tags: bool,
    /// Enable transitions (File, Options, Advanced; `window.transitions`): shapes glide to where a layout puts them. A file that has none reads the
    /// default, on. Read and written through `DiacraftApp::transitions` and `DiacraftApp::set_transitions`.
    pub transitions: bool,
    /// The window's colours (File, Options, General, Color theme; `window.theme`): `system`, the desktop's, `light` or `dark`. A file that has none reads `system`. A word it
    /// does not know is `system`, and said.
    pub theme: String,
    /// Enable AutoConnect (File, Options, Advanced; `window.enableAutoConnect`): the program-wide switch over every drawing's View box. A file that
    /// has none reads the default, on.
    pub enable_autoconnect: bool,
    /// Drawing aids (the Snap & Glue dialog; `window.drawingAids`): a drawn end near a direction from its start is pulled onto it. A file that
    /// has none reads the default, on.
    pub drawing_aids: bool,
    /// How near the curve of the Freeform tool stays to the way of the pointer (File, Options, Advanced; `window.freeformPrecision`): 0 (Tight) to 10 (Loose). A file that
    /// has none reads the default, 5. One that is outside the range, or no number, is 5, and said.
    pub freeform_precision: f64,
    /// Zoom with the mouse wheel (File, Options, Advanced; `window.zoomWithWheel`): the wheel alone zooms about the pointer, Ctrl with the wheel scrolls up and down and
    /// with Shift too across, and a touchpad's two-finger scroll still scrolls where the system tells them apart. A file that has none reads the default, off.
    pub zoom_with_wheel: bool,
    /// How much a stroke of the Freeform tool is smoothed (File, Options, Advanced; `window.freeformSmoothing`): 0 (Tight) to 10 (Loose). A file that
    /// has none reads the default, 5. One that is outside the range, or no number, is 5, and said.
    pub freeform_smoothing: f64,
    /// The most undo steps each drawing keeps (File, Options, Advanced; `window.maxUndos`): 0 to [`MOST_UNDOS`]; 0 keeps no step, and 1000 at first. A file that has none, or a
    /// value that is not a whole number in the range, reads the default, 1000, with no note.
    #[serde(default = "default_max_undos", deserialize_with = "max_undos_or_default")]
    pub max_undos: u32,
    /// Pressing ENTER commits shape text (File, Options, Advanced; `window.enterEndsText`): Enter ends the text being typed on the page, and
    /// Shift+Enter starts a new line. A file that has none reads the default, off.
    pub enter_ends_text: bool,
    /// Show Mini Toolbar on selection (File, Options, General; `window.miniToolbarOnSelection`): words selected in open text by a drag, a double click or a triple click
    /// show the text strip a moment later. A file that has none reads the default, on.
    pub mini_toolbar_on_selection: bool,
    /// Select shapes partially within area (File, Options, Advanced; `window.selectPartially`): a net or a loop takes the shapes it touches as well as those wholly
    /// inside it. A file that has none reads the default, off.
    pub select_partial: bool,
    /// The person's name (File, Options, General): the author of the comments they add; empty gives `Author` and `A`. A file that has none reads the default, empty. One that
    /// `comment.author` refuses is dropped, and said.
    pub user_name: String,
    /// The person's initials (File, Options, General): empty ones are made from the name. A file that has none reads the default, empty. Ones that `comment.author` refuses
    /// are dropped, and said.
    pub user_initials: String,
}

impl InterfacePrefs {
    /// Brings every value into range, and says, in words for the person, what it changed: nothing for values in range.
    pub(super) fn bring_into_range(&mut self) -> Vec<String> {
        let mut notes = Vec::new();
        for minutes in [&mut self.recovery_minutes, &mut self.browser_recovery_minutes] {
            if *minutes > MOST_RECOVERY_MINUTES {
                *minutes = MOST_RECOVERY_MINUTES;
                let most = MOST_RECOVERY_MINUTES.to_string();
                notes.push(filled(said!("the AutoRecover interval was more than {minutes} minutes; it is {minutes} now"), &[("minutes", &most)]));
            }
        }
        if !names_a_language(&self.language) {
            let sentence =
                said!("the language of the window's words (interface.language) was not auto or a language code such as de or pt-BR; it is {now} now");
            notes.push(filled(sentence, &[("now", diacraft_i18n::DEFAULT_SETTING)]));
            self.language = diacraft_i18n::DEFAULT_SETTING.to_owned();
        }
        if RegionalFormat::from_word(&self.region).is_none() {
            let [system, language] = [RegionalFormat::System.word(), RegionalFormat::DisplayLanguage.word()];
            let sentence = said!("how dates are written (interface.region) was not {system} or {language}; it is {system} now");
            notes.push(filled(sentence, &[("system", system), ("language", language)]));
            self.region = system.to_owned();
        }
        let min_gap = bounded_min_gap(self.connection_min_gap);
        if min_gap != self.connection_min_gap {
            self.connection_min_gap = min_gap;
            let sentence = said!(
                "the minimum distance between doubled connection points (interface.connection_min_gap) was not a distance {range}; it is {now} now"
            );
            // With the point, as the settings file that the sentence speaks of has its numbers.
            let now = length_text(min_gap, Unit::Millimetre);
            notes.push(filled(sentence, &[("range", &crate::edit::min_gap_range()), ("now", &now)]));
        }
        let most = crate::backstage::recent_menu::MOST_RECENT_COUNT;
        if self.recent_count > most {
            let sentence =
                said!("the number of recent drawings (interface.recent_count) was {count}, more than the {most} the list keeps; it is {most} now");
            notes.push(filled(sentence, &[("count", &self.recent_count.to_string()), ("most", &most.to_string())]));
            self.recent_count = most;
        }
        if self.max_undos > MOST_UNDOS {
            self.max_undos = MOST_UNDOS;
        }
        if MacKeyTips::from_word(&self.mac_keytips).is_none() {
            let [off, option, shift_option] = MacKeyTips::WORDS;
            let sentence = said!("the key that shows KeyTips on a Mac (interface.mac_keytips) was not {off}, {option} or {shift}; it is {off} now");
            notes.push(filled(sentence, &[("off", off), ("option", option), ("shift", shift_option)]));
            self.mac_keytips = off.to_owned();
        }
        if !self.last_seen_version.is_empty() && crate::help::update::version_of(&self.last_seen_version).is_none() {
            notes.push(said!("the version of DiaCraft last started (interface.last_seen_version) was not a version; it is forgotten").to_owned());
            self.last_seen_version.clear();
        }
        if ScreenTipStyle::from_word(&self.screentip_style).is_none() {
            let [descriptions, names, none] = ScreenTipStyle::ALL.map(ScreenTipStyle::word);
            let sentence =
                said!("the ScreenTip style (interface.screentip_style) was not {descriptions}, {names} or {none}; it is {descriptions} now");
            notes.push(filled(sentence, &[("descriptions", descriptions), ("names", names), ("none", none)]));
            self.screentip_style = descriptions.to_owned();
        }
        let files = crate::features::data::file::tidy_files(&self.data_files);
        if files != self.data_files {
            let sentence = said!(
                "the files the Data Selector offers again (interface.data_files) held entries that are empty, too long, repeated or past the {most} it keeps; they are dropped"
            );
            notes.push(filled(sentence, &[("most", &crate::features::data::file::MOST_RECENT.to_string())]));
            self.data_files = files;
        }
        self.bring_symbols_into_range(&mut notes);
        self.bring_colors_into_range(&mut notes);
        if DataDock::from_word(&self.external_data_dock).is_none() {
            let (bottom, right) = (DataDock::Bottom.word(), DataDock::Right.word());
            let sentence =
                said!("the place of the External Data window (interface.external_data_dock) was not {bottom} or {right}; it is {bottom} now");
            notes.push(filled(sentence, &[("bottom", bottom), ("right", right)]));
            self.external_data_dock = bottom.to_owned();
        }
        self.bring_window_choices_into_range(&mut notes);
        self.bring_author_into_range(&mut notes);
        notes.extend(self.quick_access.bring_into_range());
        notes.extend(self.docks.bring_into_range());
        notes
    }

    /// The check of the symbols used last: what is no one character, is a control, stands twice or is past the sixteenth is dropped.
    fn bring_symbols_into_range(&mut self, notes: &mut Vec<String>) {
        let symbols = crate::insert::symbol::tidy_symbols(&self.recent_symbols);
        if symbols != self.recent_symbols {
            let sentence = said!(
                "the symbols used last (interface.recent_symbols) held entries that are not one character, are controls, repeated or past the {most} it keeps; they are dropped"
            );
            notes.push(filled(sentence, &[("most", &crate::insert::symbol::MOST_RECENT_SYMBOLS.to_string())]));
            self.recent_symbols = symbols;
        }
    }

    /// The check of the colors used last: what is not a color, stands twice or is past the tenth is dropped.
    fn bring_colors_into_range(&mut self, notes: &mut Vec<String>) {
        let colors = crate::ribbon::palette::tidy_colors(&self.recent_colors);
        if colors != self.recent_colors {
            let sentence = said!(
                "the colors used last (interface.recent_colors) held entries that are not a color, repeated or past the {most} it keeps; they are dropped"
            );
            notes.push(filled(sentence, &[("most", &crate::ribbon::palette::MAX_RECENT.to_string())]));
            self.recent_colors = colors;
        }
    }

    /// The checks of the settings the Options dialog shows for the window's colours and the Freeform tool.
    fn bring_window_choices_into_range(&mut self, notes: &mut Vec<String>) {
        if ThemeChoice::from_word(&self.theme).is_none() {
            let [system, light, dark] = ThemeChoice::ALL.map(ThemeChoice::word);
            let sentence = said!("the color theme of the window (interface.theme) was not {system}, {light} or {dark}; it is {system} now");
            notes.push(filled(sentence, &[("system", system), ("light", light), ("dark", dark)]));
            self.theme = system.to_owned();
        }
        if !(0.0..=f64::from(MOST_FREEFORM_PRECISION)).contains(&self.freeform_precision) {
            self.freeform_precision = default_freeform_precision();
            let sentence = said!("the Freeform precision (interface.freeform_precision) was not a number from 0 to {most}; it is {now} now");
            let (most, now) = (MOST_FREEFORM_PRECISION.to_string(), self.freeform_precision.to_string());
            notes.push(filled(sentence, &[("most", &most), ("now", &now)]));
        }
        if !(0.0..=f64::from(MOST_FREEFORM_SMOOTHING)).contains(&self.freeform_smoothing) {
            self.freeform_smoothing = default_freeform_smoothing();
            let sentence = said!("the Freeform smoothing (interface.freeform_smoothing) was not a number from 0 to {most}; it is {now} now");
            let (most, now) = (MOST_FREEFORM_SMOOTHING.to_string(), self.freeform_smoothing.to_string());
            notes.push(filled(sentence, &[("most", &most), ("now", &now)]));
        }
    }

    /// The checks of the name and initials of File, Options, General: what `comment.author` refuses is dropped, so that no comment gets it.
    fn bring_author_into_range(&mut self, notes: &mut Vec<String>) {
        if !self.user_name.is_empty()
            && let Err(why) = author_of(Some(&self.user_name), None)
        {
            notes.push(filled(said!("the person's name (interface.user_name) was dropped: {why}"), &[("why", &why)]));
            self.user_name.clear();
        }
        if !self.user_initials.is_empty()
            && let Err(why) = author_of(None, Some(&self.user_initials))
        {
            notes.push(filled(said!("the person's initials (interface.user_initials) were dropped: {why}"), &[("why", &why)]));
            self.user_initials.clear();
        }
    }
}

impl Default for InterfacePrefs {
    fn default() -> InterfacePrefs {
        InterfacePrefs {
            language: diacraft_i18n::DEFAULT_SETTING.to_owned(),
            region: RegionalFormat::default().word().to_owned(),
            connection_min_gap: DEFAULT_MIN_GAP,
            shapes_window_tips: true,
            recent_count: crate::backstage::recent_menu::DEFAULT_RECENT_COUNT,
            new_screen_on_launch: false,
            mac_keytips: MacKeyTips::default().word().to_owned(),
            recovery_minutes: DEFAULT_RECOVERY_MINUTES,
            browser_recovery_minutes: DEFAULT_BROWSER_RECOVERY_MINUTES,
            keep_last_version: true,
            open_published: false,
            open_exported_picture: true,
            status_bar: crate::window::status_menu::StatusBarPrefs::default(),
            quick_access: crate::window::title_bar::QuickAccessPrefs::default(),
            last_seen_version: String::new(),
            recent_search: Vec::new(),
            data_files: Vec::new(),
            recent_symbols: Vec::new(),
            recent_colors: Vec::new(),
            collapse_search: false,
            screentip_style: ScreenTipStyle::default().word().to_owned(),
            other_tips: true,
            tip_keys: true,
            external_data_dock: DataDock::default().word().to_owned(),
            docks: crate::panes::DocksPrefs::default(),
            developer_mode: false,
            developer_tab: false,
            show_action_tags: true,
            transitions: true,
            theme: ThemeChoice::default().word().to_owned(),
            enable_autoconnect: true,
            drawing_aids: true,
            freeform_precision: default_freeform_precision(),
            zoom_with_wheel: false,
            freeform_smoothing: default_freeform_smoothing(),
            max_undos: MOST_UNDOS,
            enter_ends_text: false,
            mini_toolbar_on_selection: true,
            select_partial: false,
            user_name: String::new(),
            user_initials: String::new(),
        }
    }
}

/// The maximum number of undos of a settings file that has none.
fn default_max_undos() -> u32 {
    MOST_UNDOS
}

/// Reads the maximum number of undos from a settings file: a whole number from 0 to `MOST_UNDOS`, and the default, 1000, for anything else, with no note.
fn max_undos_or_default<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| *n <= MOST_UNDOS).unwrap_or(MOST_UNDOS))
}

/// Reads whether the Developer tab shows from a settings file: true or false, and off for anything else, with no note.
fn developer_tab_or_off<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_bool().unwrap_or(false))
}

/// The Freeform precision of a window that has set none, on the 0 to 10 scale: halfway from Tight to Loose.
fn default_freeform_precision() -> f64 {
    f64::from(MOST_FREEFORM_PRECISION) / 2.0
}

/// The Freeform smoothing of a window that has set none, on the 0 to 10 scale: the engine's default of 0 to 1.
fn default_freeform_smoothing() -> f64 {
    DEFAULT_SMOOTHING * f64::from(MOST_FREEFORM_SMOOTHING)
}

/// `inches` as a minimum distance the setting takes: the nearest end of the range for a number outside it, and the default for one that is no number (a file may say `nan`).
fn bounded_min_gap(inches: f64) -> f64 {
    if inches.is_finite() { inches.clamp(MIN_MIN_GAP, MAX_MIN_GAP) } else { DEFAULT_MIN_GAP }
}
