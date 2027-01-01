//! The window's settings: its type of `config.toml`, and how the window holds, saves and tells of the profile.
//!
//! `docs/architecture.md`, "The person's settings", gives the store. The window holds a `Profile<WindowPrefs>` behind the engine's
//! [`Profile`]: on the desktop craft-settings keeps `config.toml` in the platform's config folder, in the browser the same text is a
//! `localStorage` key behind a [`PrefsHost`] (`apps/diacraft-web/src/prefs/web.rs`), and in a test it is in memory (`Profile::in_memory`);
//! the rest of the window is the same code on all three. A program that drives the window changes the same settings through the engine's
//! commands and the profile's `update`, each change named. [`WindowPrefs`] holds the engine's sections (`[proofing]`, `[autocorrect]`,
//! `[language]`) and the window's own, the fields of [`InterfacePrefs`] (`[interface]`) and of the sections beside it.

mod comment_author;
mod interface_prefs;
mod window_prefs;

pub use diacraft_engine::prefs::{
    Change, Edit, FileHost, FileKind, FileName, LocaleSource, MemoryHost, PrefsError, PrefsHost, Profile, ProfileChange, Report, Tick, changes_json,
};
pub use interface_prefs::InterfacePrefs;
pub use window_prefs::WindowPrefs;

pub(crate) use comment_author::{author_of, author_params};
use diacraft_engine::doc::lang;
use diacraft_engine::proof::{ProofingSetup, installed_packs_dir};
use diacraft_i18n::{filled, reason, tl};
pub(crate) use interface_prefs::{
    DEFAULT_BROWSER_RECOVERY_MINUTES, DEFAULT_RECOVERY_MINUTES, MOST_FREEFORM_PRECISION, MOST_FREEFORM_SMOOTHING, MOST_RECOVERY_MINUTES, MOST_UNDOS,
};
use serde_json::json;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Gives the window its settings: it saves what changed after a quiet period (the engine's `tick`, once a frame, which also asks for the frame
    /// that saves an idle window), and when it closes. The program that opens the profile tells the person what its [`Report`] says
    /// (`with_notice`), once. The session works by the settings it holds a copy of (Apply Theme to New Shapes, the snap strengths).
    #[must_use]
    pub fn with_prefs(mut self, profile: Profile<WindowPrefs>) -> DiacraftApp {
        self.session.set_apply_theme_to_new_shapes(profile.get().engine.themes.apply_to_new_shapes);
        self.session
            .set_max_undos(usize::try_from(profile.get().interface.max_undos.min(MOST_UNDOS)).unwrap_or(diacraft_engine::History::DEFAULT_LIMIT));
        // A start drawing nobody has touched stays untouched by the settings, whatever they move: the snap strengths move the revision, and so does a drawing made again in the
        // person's language.
        let untouched = self.ui.initial_blank == Some(self.session.revision());
        self.session.set_snap_strength(profile.get().engine.snap.into());
        self.session.set_editing_languages(&profile.session_languages());
        self.session.set_proofing(proofing_setup(&profile));
        self.start_drawing_in_preferred_language();
        self.ui.data.recent = crate::features::data::file::Recent::from_stored(&profile.get().interface.data_files);
        self.prefs = Some(profile);
        self.give_the_persons_author();
        self.resolve_language();
        self.restore_docks();
        if untouched {
            self.ui.initial_blank = Some(self.session.revision());
        }
        self
    }

    /// Makes the start drawing over in the person's preferred language: the window opens on a new drawing made before its settings were read, so one that is still as it was made, and
    /// in another language than the person's, is made again as New makes it.
    fn start_drawing_in_preferred_language(&mut self) {
        let Some(preferred) = self.session.preferred_language() else { return };
        let only_the_start = matches!(self.session.journal(), [(command, params)] if command == "file.new" && params.as_object().is_some_and(serde_json::Map::is_empty));
        let untouched = only_the_start && !self.session.drawing_is_dirty();
        let differs = self.session.document().is_some_and(|doc| lang::document_language(doc, None) != *preferred);
        if untouched
            && differs
            && let Err(e) = self.session.execute("file.new", &json!({}))
        {
            log::warn!("could not start the new drawing in the preferred language: {e}");
        }
    }

    /// The window's settings, when it has them.
    pub fn prefs(&self) -> Option<&Profile<WindowPrefs>> {
        self.prefs.as_ref()
    }

    /// The window's settings, to change. A change is named by what [`Profile::update`] returns.
    pub fn prefs_mut(&mut self) -> Option<&mut Profile<WindowPrefs>> {
        self.prefs.as_mut()
    }

    /// Whether the title bar's search box is collapsed to a magnifier (`InterfacePrefs::collapse_search`).
    pub(crate) fn search_collapsed(&self) -> bool {
        self.prefs().map_or(self.ui.collapse_search, |profile| profile.get().interface.collapse_search)
    }

    /// Collapses the search box to a magnifier or shows it whole, and keeps the choice with the person's settings.
    pub fn set_search_collapsed(&mut self, collapsed: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.collapse_search = collapsed);
            }
            None => self.ui.collapse_search = collapsed,
        }
    }

    /// Whether the program-wide Enable AutoConnect is on (`InterfacePrefs::enable_autoconnect`): the person's setting, or this window's own for a window with no settings.
    pub(crate) fn enable_autoconnect(&self) -> bool {
        self.prefs().map_or(self.ui.enable_autoconnect, |profile| profile.get().interface.enable_autoconnect)
    }

    /// Turns Enable AutoConnect on or off, keeps the choice with the person's settings and takes down the arrows that are up.
    pub(crate) fn set_enable_autoconnect(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.enable_autoconnect = on);
            }
            None => self.ui.enable_autoconnect = on,
        }
        self.autoconnect_settings_changed();
    }

    /// Whether Drawing aids is on (`InterfacePrefs::drawing_aids`): the person's setting, or this window's own for a window with no settings. It pulls only while Snap is on.
    pub(crate) fn drawing_aids(&self) -> bool {
        self.prefs().map_or(self.ui.no_profile.drawing_aids, |profile| profile.get().interface.drawing_aids)
    }

    /// Turns Drawing aids on or off, and keeps the choice with the person's settings.
    pub(crate) fn set_drawing_aids(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.drawing_aids = on);
            }
            None => self.ui.no_profile.drawing_aids = on,
        }
    }

    /// Sets the Freeform precision to `precision` on its 0 (Tight) to 10 (Loose) scale, and keeps it with the person's settings.
    pub(crate) fn set_freeform_precision(&mut self, precision: f64) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.freeform_precision = precision);
            }
            None => self.ui.no_profile.freeform_precision = precision / f64::from(MOST_FREEFORM_PRECISION),
        }
    }

    /// Whether Zoom with the mouse wheel is on (`InterfacePrefs::zoom_with_wheel`): the person's setting, or this window's own for a window with no settings.
    pub(crate) fn zoom_with_wheel(&self) -> bool {
        self.prefs().map_or(self.ui.no_profile.zoom_with_wheel, |profile| profile.get().interface.zoom_with_wheel)
    }

    /// Turns Zoom with the mouse wheel on or off, and keeps the choice with the person's settings.
    pub(crate) fn set_zoom_with_wheel(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.zoom_with_wheel = on);
            }
            None => self.ui.no_profile.zoom_with_wheel = on,
        }
    }

    /// Sets the Freeform smoothing to `smoothing` on its 0 (Tight) to 10 (Loose) scale, and keeps it with the person's settings.
    pub(crate) fn set_freeform_smoothing(&mut self, smoothing: f64) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.freeform_smoothing = smoothing);
            }
            None => self.ui.no_profile.freeform_smoothing = smoothing / f64::from(MOST_FREEFORM_SMOOTHING),
        }
    }

    /// The most undo steps each drawing keeps (`InterfacePrefs::max_undos`): the person's setting, from 0 to `MOST_UNDOS`, 1000 at first.
    pub(crate) fn max_undos(&self) -> u32 {
        let max = match self.prefs() {
            Some(profile) => profile.get().interface.max_undos,
            None => self.ui.no_profile.max_undos,
        };
        max.min(MOST_UNDOS)
    }

    /// Sets the most undo steps each drawing keeps, keeps the choice with the person's settings, and applies it at once to every open drawing. A new drawing
    /// or a drawing opened later takes it from the session. It is no undo step of any drawing.
    pub(crate) fn set_max_undos(&mut self, max: u32) {
        let max = max.min(MOST_UNDOS);
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.max_undos = max);
            }
            None => self.ui.no_profile.max_undos = max,
        }
        let steps = usize::try_from(max).unwrap_or(0);
        self.session.set_max_undos(steps);
        for session in self.drawings.other_sessions_mut() {
            session.set_max_undos(steps);
        }
    }

    /// Whether Run in developer mode is on (`InterfacePrefs::developer_mode`): the person's setting, or this window's own for a window with no settings. A dialog that has a
    /// developer's part asks this.
    pub fn developer_mode(&self) -> bool {
        self.prefs().map_or(self.ui.no_profile.developer_mode, |profile| profile.get().interface.developer_mode)
    }

    /// Turns Run in developer mode on or off, and keeps the choice with the person's settings.
    pub(crate) fn set_developer_mode(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.developer_mode = on);
            }
            None => self.ui.no_profile.developer_mode = on,
        }
    }

    /// Whether the Developer tab shows (`InterfacePrefs::developer_tab`): the person's setting, or this window's own for a window with no settings.
    pub fn developer_tab(&self) -> bool {
        self.prefs().map_or(self.ui.no_profile.developer_tab, |profile| profile.get().interface.developer_tab)
    }

    /// Shows or hides the Developer tab, and keeps the choice with the person's settings.
    pub(crate) fn set_developer_tab(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.developer_tab = on);
            }
            None => self.ui.no_profile.developer_tab = on,
        }
    }

    /// Whether the buttons of action tags show beside the shapes (`InterfacePrefs::show_action_tags`): the person's setting, or this window's own for a window with no settings.
    pub(crate) fn show_action_tags(&self) -> bool {
        self.prefs().map_or(!self.ui.no_profile.action_tags_off, |profile| profile.get().interface.show_action_tags)
    }

    /// Shows or hides the buttons of action tags, and keeps the choice with the person's settings.
    pub(crate) fn set_show_action_tags(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.show_action_tags = on);
            }
            None => self.ui.no_profile.action_tags_off = !on,
        }
    }

    /// Whether Enable transitions is on (`InterfacePrefs::transitions`): the person's setting, or this window's own for a window with no settings. Whether a shape glides is also the
    /// system's to say (`canvas/glide.rs`).
    pub(crate) fn transitions(&self) -> bool {
        self.prefs().map_or(!self.ui.no_profile.transitions_off, |profile| profile.get().interface.transitions)
    }

    /// Turns Enable transitions on or off, and keeps the choice with the person's settings.
    pub(crate) fn set_transitions(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.transitions = on);
            }
            None => self.ui.no_profile.transitions_off = !on,
        }
    }

    /// Whether Pressing ENTER commits shape text is on (`InterfacePrefs::enter_ends_text`): the person's setting, or this window's own for a window with no settings.
    pub(crate) fn enter_ends_text(&self) -> bool {
        self.prefs().map_or(self.ui.no_profile.enter_ends_text, |profile| profile.get().interface.enter_ends_text)
    }

    /// Turns Pressing ENTER commits shape text on or off, and keeps the choice with the person's settings.
    pub(crate) fn set_enter_ends_text(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.enter_ends_text = on);
            }
            None => self.ui.no_profile.enter_ends_text = on,
        }
    }

    /// Whether Select shapes partially within area is on (`InterfacePrefs::select_partial`): the person's setting, or this window's own for a window with no settings.
    pub(crate) fn select_partial(&self) -> bool {
        self.prefs().map_or(self.ui.select_partial, |profile| profile.get().interface.select_partial)
    }

    /// Turns Select shapes partially within area on or off, and keeps the choice with the person's settings.
    pub(crate) fn set_select_partial(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.select_partial = on);
            }
            None => self.ui.select_partial = on,
        }
    }

    /// The name and initials of File, Options, General as they are kept, each empty where the person gave none.
    pub(crate) fn person_author(&self) -> (String, String) {
        self.prefs().map_or_else(
            || (self.ui.user_name.clone(), self.ui.user_initials.clone()),
            |profile| (profile.get().interface.user_name.clone(), profile.get().interface.user_initials.clone()),
        )
    }

    /// Keeps the name and initials with the person's settings.
    pub(crate) fn set_person_author(&mut self, name: String, initials: String) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| (prefs.interface.user_name, prefs.interface.user_initials) = (name, initials));
            }
            None => (self.ui.user_name, self.ui.user_initials) = (name, initials),
        }
    }

    /// Gives the session the person's name and initials for the comments they add, when they gave a name. A later session of the window takes them over from this one.
    fn give_the_persons_author(&mut self) {
        let (name, initials) = self.person_author();
        if name.is_empty() {
            return;
        }
        let initials = (!initials.is_empty()).then_some(initials.as_str());
        if let Err(error) = self.session.execute("comment.author", &author_params(Some(&name), initials)) {
            log::warn!("the name for comments was not set: {error}");
        }
    }

    /// Gives a session that took the place of the window's own (a file was opened) the person's proofing settings, which it holds a copy of: their options, their words
    /// and their dictionary folders.
    pub(crate) fn give_proofing_settings(&mut self) {
        if let Some(profile) = self.prefs.as_ref() {
            self.session.set_proofing(proofing_setup(profile));
        }
    }

    /// Puts into the profile what a command changed of the settings the session holds a copy of (`theme.apply_to_new_shapes`, `language.editing` and the proofing settings), so that it
    /// is saved, and returns what could not be saved, in words.
    fn save_session_settings(&mut self) -> Vec<String> {
        let mut failed = Vec::new();
        for change in self.session.take_profile_changes() {
            if let Some(profile) = self.prefs.as_mut()
                && let Err(e) = profile.save_change(&change)
            {
                log::warn!("a change of the proofing settings was not saved: {e}");
                failed.push(cannot_save(&e.to_string()));
            }
        }
        let on = self.session.apply_theme_to_new_shapes();
        if let Some(profile) = self.prefs.as_mut()
            && profile.get().engine.themes.apply_to_new_shapes != on
        {
            profile.update(|p| p.engine.themes.apply_to_new_shapes = on);
        }
        if let Some(languages) = self.session.take_editing_change() {
            // The bar names a drawing with no language by the preferred one.
            self.ui.status_language = None;
            if let Some(profile) = self.prefs.as_mut() {
                profile.update(|p| p.engine.language.editing = languages);
            }
        }
        failed
    }

    /// Puts into the profile what a command changed of the settings the session holds a copy of (`theme.apply_to_new_shapes`, `language.editing` and the proofing settings), so that it
    /// is saved, and tells the person what could not be saved.
    pub(crate) fn keep_session_settings(&mut self) {
        let failed = self.save_session_settings();
        if !failed.is_empty() {
            self.set_notice(&failed.iter().map(|note| reason(note)).collect::<Vec<_>>().join("; "));
        }
    }

    /// Keeps the files the Data Selector and Quick Import offer again with the person's settings (`InterfacePrefs::data_files`), so that the next run offers them. The browser keeps them for
    /// its run only and writes none.
    pub(crate) fn keep_data_files(&mut self) {
        if self.has_file_host() {
            return;
        }
        let files = self.ui.data.recent.paths().to_vec();
        if let Some(profile) = self.prefs.as_mut()
            && profile.get().interface.data_files != files
        {
            profile.update(|prefs| prefs.interface.data_files = files);
        }
    }

    /// Saves what has waited out its quiet period, asks for the frame that saves what is still waiting, and tells the person what the profile has to say: a file that was
    /// broken while the window ran and moved aside, a save that failed (once).
    pub(crate) fn advance_prefs(&mut self, ctx: &egui::Context) {
        let mut notes = self.save_session_settings();
        self.keep_docks(ctx);
        // The list of recent drawings: written at most once a second, and at once after Remove from list. Its words name no path of the list.
        let recent = self.recent.tick();
        if let Some(wait) = recent.next_in {
            ctx.request_repaint_after(wait);
        }
        notes.extend(self.recent.take_notes());
        if let Some(failed) = recent.failed {
            let said = failed.to_string();
            let why = reason(&said);
            notes.push(filled(tl!("DiaCraft could not save its list of recent drawings: {why}"), &[("why", &why)]));
        }
        if let Some(profile) = self.prefs.as_mut() {
            let tick = profile.tick();
            if let Some(wait) = tick.next_in {
                ctx.request_repaint_after(wait);
            }
            notes.extend(profile.take_notes());
            if let Some(failed) = tick.failed {
                notes.push(cannot_save(&failed.to_string()));
            }
        }
        if !notes.is_empty() {
            self.set_notice(&notes.iter().map(|note| reason(note)).collect::<Vec<_>>().join("; "));
        }
    }

    /// Saves the settings now, as the window closes. A profile that is read-only was told of when it opened and is not told of again.
    pub(crate) fn flush_prefs(&mut self) {
        self.keep_session_settings();
        self.keep_docks_now();
        if let Err(e) = self.recent.flush() {
            log::warn!("the list of recent drawings was not saved when the window closed: {e}");
        }
        if let Some(profile) = self.prefs.as_mut()
            && let Err(e) = profile.flush()
        {
            log::warn!("the settings were not saved when the window closed: {e}");
        }
    }
}

/// What a person is told when the settings could not be saved.
fn cannot_save(why: &str) -> String {
    filled(tl!("DiaCraft could not save its settings: {why}"), &[("why", &reason(why))])
}

/// The proofing settings of `profile`, with the folder of the dictionaries the person adds where there is one, and the packs that ship with the program.
fn proofing_setup(profile: &Profile<WindowPrefs>) -> ProofingSetup {
    let mut setup = ProofingSetup::from_profile(profile);
    #[cfg(not(target_arch = "wasm32"))]
    {
        setup.person_dictionaries = profile.is_persistent().then(diacraft_engine::prefs::dictionaries_dir_from_env).flatten();
    }
    setup.shipped_dictionaries = installed_packs_dir();
    setup
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/host/prefs_host/tests.rs"]
mod tests;
