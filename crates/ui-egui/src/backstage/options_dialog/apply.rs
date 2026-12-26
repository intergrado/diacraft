//! The phases of applying the Options dialog: parsing the typed boxes and sending the chosen settings.

use serde_json::{Value, json};

use super::OptionsDialog;
use super::advanced::{parse_min_gap, parse_recent_count};
use crate::app::DiacraftApp;
use crate::ribbon::keytips::MacKeyTips;
use crate::window::theme::ThemeChoice;

/// The values parsed from the boxes typed in: the minimum distance in inches and the number of recent drawings.
pub(super) struct TypedOptions {
    pub(super) gap: Option<f64>,
    pub(super) recent: Option<u32>,
}

/// What OK refuses, and the box whose words say why.
pub(super) enum TypedRefusal {
    Gap(String),
    Recent(String),
}

/// The settings OK sends after the dialog closes: each change and what its box showed before and now.
pub(super) struct StoredOptions {
    pub(super) mac_keytips: Option<MacKeyTips>,
    pub(super) recent: Option<u32>,
    pub(super) tips: Option<bool>,
    pub(super) new_screen: Option<bool>,
    pub(super) developer_mode: Option<bool>,
    pub(super) start: bool,
    pub(super) now: bool,
    pub(super) partial_start: bool,
    pub(super) partial: bool,
    pub(super) enter: Option<bool>,
    pub(super) gap: Option<f64>,
    pub(super) theme: Option<ThemeChoice>,
    pub(super) autoconnect: Option<bool>,
    pub(super) smoothing: Option<u8>,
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
    Ok(TypedOptions { gap, recent })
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
        tips,
        new_screen,
        developer_mode,
        start,
        now,
        partial_start,
        partial,
        enter,
        gap,
        theme,
        autoconnect,
        smoothing,
    } = options;
    if let Some(choice) = theme
        && let Err(e) = app.execute("window.theme", &json!({"theme": choice.word()}))
    {
        app.say_failure(&e);
    }
    if let Some(on) = autoconnect
        && let Err(e) = app.execute("window.enableAutoConnect", &json!({"on": on}))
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
    if let Some(shown) = tips
        && let Err(e) = app.execute("window.shapesTips", &json!({"shown": shown}))
    {
        app.say_failure(&e);
    }
    if let Some(on) = new_screen
        && let Err(e) = app.execute("window.newScreenOnLaunch", &json!({"on": on}))
    {
        app.say_failure(&e);
    }
    if let Some(on) = developer_mode
        && let Err(e) = app.execute("window.developerMode", &json!({"on": on}))
    {
        app.say_failure(&e);
    }
    if start != now
        && let Err(e) = app.execute("window.developer", &json!({"on": now}))
    {
        app.say_failure(&e);
    }
    if partial_start != partial
        && let Err(e) = app.execute("window.selectPartially", &json!({"on": partial}))
    {
        app.say_failure(&e);
    }
    if let Some(on) = enter
        && let Err(e) = app.execute("window.enterEndsText", &json!({"on": on}))
    {
        app.say_failure(&e);
    }
    if let Some(inches) = gap
        && let Err(e) = app.execute("window.connectionMinGap", &json!({"inches": inches}))
    {
        app.say_failure(&e);
    }
}
