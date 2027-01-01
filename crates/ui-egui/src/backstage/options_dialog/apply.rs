//! The phases of applying the Options dialog: parsing the typed boxes and sending the chosen settings.

use serde_json::{Value, json};

use super::advanced::{parse_max_undos, parse_min_gap, parse_recent_count};
use super::{OptionsDialog, OptionsTab};
use crate::app::DiacraftApp;
use crate::ribbon::keytips::MacKeyTips;
use crate::window::theme::ThemeChoice;

/// The values parsed from the boxes typed in: the minimum distance in inches, the number of recent drawings and the maximum number of undos.
pub(super) struct TypedOptions {
    pub(super) gap: Option<f64>,
    pub(super) recent: Option<u32>,
    pub(super) max_undos: Option<u32>,
}

/// What OK refuses, and the box whose words say why.
pub(super) enum TypedRefusal {
    Gap(String),
    Recent(String),
    MaxUndos(String),
}

/// The settings OK sends after the dialog closes: each change and what its box showed before and now.
pub(super) struct StoredOptions {
    pub(super) mac_keytips: Option<MacKeyTips>,
    pub(super) recent: Option<u32>,
    pub(super) max_undos: Option<u32>,
    pub(super) tips: Option<bool>,
    pub(super) new_screen: Option<bool>,
    pub(super) developer_mode: Option<bool>,
    pub(super) action_tags: Option<bool>,
    pub(super) start: bool,
    pub(super) now: bool,
    pub(super) partial_start: bool,
    pub(super) partial: bool,
    pub(super) enter: Option<bool>,
    pub(super) gap: Option<f64>,
    pub(super) theme: Option<ThemeChoice>,
    pub(super) autoconnect: Option<bool>,
    pub(super) precision: Option<u8>,
    pub(super) zoom_with_wheel: Option<bool>,
    pub(super) smoothing: Option<u8>,
}

impl OptionsDialog {
    /// Keeps the dialog on the page of the box that OK refused, with the words under the box.
    pub(super) fn refuse(&mut self, refusal: TypedRefusal) {
        self.tab = OptionsTab::Advanced;
        match refusal {
            TypedRefusal::Gap(words) => self.error = Some(words),
            TypedRefusal::Recent(words) => self.recent_error = Some(words),
            TypedRefusal::MaxUndos(words) => self.max_undos_error = Some(words),
        }
    }

    /// The window commands OK sends for the tip settings, the search box, the mini toolbar and Enable transitions: one for each that was changed.
    pub(super) fn tip_changes(&self) -> Vec<(&'static str, Value)> {
        let mut out = Vec::new();
        if self.style != self.style_start {
            out.push(("window.screentipStyle", json!({"style": self.style.word()})));
        }
        if let Some(on) = self.mini.change() {
            out.push(("window.miniToolbarOnSelection", json!({"on": on})));
        }
        if self.collapse != self.collapse_start {
            out.push(("window.collapseSearch", json!({"on": self.collapse})));
        }
        if self.other_tips != self.other_tips_start {
            out.push(("window.otherTips", json!({"shown": self.other_tips})));
        }
        if self.tip_keys != self.tip_keys_start {
            out.push(("window.tipKeys", json!({"shown": self.tip_keys})));
        }
        out.extend(self.transitions.change());
        out
    }
}

/// Parses the typed boxes that changed, the minimum distance first and the number of recent drawings after it. → their values, or the first refusal.
pub(super) fn typed_options(dialog: &OptionsDialog) -> Result<TypedOptions, TypedRefusal> {
    let gap =
        if dialog.min_gap.trim() != dialog.min_gap_start.trim() { Some(parse_min_gap(&dialog.min_gap).map_err(TypedRefusal::Gap)?) } else { None };
    let recent = if dialog.recent.trim() != dialog.recent_start.trim() {
        Some(parse_recent_count(&dialog.recent).map_err(TypedRefusal::Recent)?)
    } else {
        None
    };
    let max_undos = if dialog.max_undos.trim() != dialog.max_undos_start.trim() {
        Some(parse_max_undos(&dialog.max_undos).map_err(TypedRefusal::MaxUndos)?)
    } else {
        None
    };
    Ok(TypedOptions { gap, recent, max_undos })
}

/// Sends the proofing, language, ScreenTip and Quick Access Toolbar changes OK chose, saying why if a command refuses.
pub(super) fn send_option_commands(
    app: &mut DiacraftApp,
    proofing_change: Option<(&'static str, Value)>,
    language_changes: Vec<(&'static str, Value)>,
    tip_changes: Vec<(&'static str, Value)>,
    toolbar_changes: Vec<(&'static str, Value)>,
) {
    for (command, params) in proofing_change.into_iter().chain(language_changes).chain(tip_changes).chain(toolbar_changes) {
        if let Err(e) = app.execute(command, &params) {
            app.say_failure(&e);
        }
    }
}

/// Sends the settings stored after the dialog closes, one command for each that changed.
pub(super) fn store_options(app: &mut DiacraftApp, options: StoredOptions) {
    let StoredOptions {
        mac_keytips,
        recent,
        max_undos,
        tips,
        new_screen,
        developer_mode,
        action_tags,
        start,
        now,
        partial_start,
        partial,
        enter,
        gap,
        theme,
        autoconnect,
        precision,
        zoom_with_wheel,
        smoothing,
    } = options;
    if let Some(choice) = theme
        && let Err(e) = app.execute("window.theme", &json!({"theme": choice.word()}))
    {
        app.say_failure(&e);
    }
    if let Some(step) = precision
        && let Err(e) = app.execute("window.freeformPrecision", &json!({"precision": step}))
    {
        app.say_failure(&e);
    }
    if let Some(step) = smoothing
        && let Err(e) = app.execute("window.freeformSmoothing", &json!({"smoothing": step}))
    {
        app.say_failure(&e);
    }
    if let Some(choice) = mac_keytips
        && let Err(e) = app.execute("window.macKeyTips", &json!({"key": choice.word()}))
    {
        app.say_failure(&e);
    }
    if let Some(count) = recent
        && let Err(e) = app.execute("window.recentNumber", &json!({"count": count}))
    {
        app.say_failure(&e);
    }
    if let Some(count) = max_undos
        && let Err(e) = app.execute("window.maxUndos", &json!({"count": count}))
    {
        app.say_failure(&e);
    }
    if let Some(shown) = tips
        && let Err(e) = app.execute("window.shapesTips", &json!({"shown": shown}))
    {
        app.say_failure(&e);
    }
    let switches = [
        ("window.enableAutoConnect", autoconnect),
        ("window.zoomWithWheel", zoom_with_wheel),
        ("window.newScreenOnLaunch", new_screen),
        ("window.developerMode", developer_mode),
        ("window.showActionTags", action_tags),
        ("window.developer", (start != now).then_some(now)),
        ("window.selectPartially", (partial_start != partial).then_some(partial)),
        ("window.enterEndsText", enter),
    ];
    for (command, choice) in switches {
        if let Some(on) = choice
            && let Err(e) = app.execute(command, &json!({"on": on}))
        {
            app.say_failure(&e);
        }
    }
    if let Some(inches) = gap
        && let Err(e) = app.execute("window.connectionMinGap", &json!({"inches": inches}))
    {
        app.say_failure(&e);
    }
}
