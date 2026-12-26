//! The colours of the window as the person chose them: the desktop's, light or dark, and how egui is given them.

use diacraft_i18n::n_;
use egui::{Context, Theme, ThemePreference};

use super::apply;
use crate::app::DiacraftApp;

/// What File, Options, General, Color theme offers and `window.theme` sets (General page).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeChoice {
    /// The desktop's colours, light where the platform says none.
    #[default]
    System,
    /// The light colours.
    Light,
    /// The dark colours.
    Dark,
}

impl ThemeChoice {
    /// The three, in the order of the list.
    pub(crate) const ALL: [ThemeChoice; 3] = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark];

    /// The word of the settings file and of `window.theme`.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            ThemeChoice::System => "system",
            ThemeChoice::Light => "light",
            ThemeChoice::Dark => "dark",
        }
    }

    /// The choice the word names, if it names one.
    pub(crate) fn from_word(word: &str) -> Option<ThemeChoice> {
        ThemeChoice::ALL.into_iter().find(|choice| choice.word() == word)
    }

    /// The words of the list, which are looked up where they are drawn.
    pub(crate) fn label(self) -> &'static str {
        match self {
            ThemeChoice::System => n_!("Use system setting"),
            // i18n: A colour theme of the window: the light one.
            ThemeChoice::Light => n_!("Light"),
            // i18n: A colour theme of the window: the dark one.
            ThemeChoice::Dark => n_!("Dark"),
        }
    }

    /// What is drawn where the desktop says `system`, which is `None` where the platform reports none.
    pub(crate) fn shown_with(self, system: Option<Theme>) -> Theme {
        match self {
            ThemeChoice::System => system.unwrap_or(Theme::Light),
            ThemeChoice::Light => Theme::Light,
            ThemeChoice::Dark => Theme::Dark,
        }
    }

    /// What is drawn in `ctx`.
    pub fn shown(self, ctx: &Context) -> Theme {
        self.shown_with(ctx.system_theme())
    }
}

impl DiacraftApp {
    /// The colours the person chose: their setting, or this window's own for a window with no settings.
    pub(crate) fn theme_choice(&self) -> ThemeChoice {
        self.prefs().map_or(self.ui.theme, |profile| ThemeChoice::from_word(&profile.get().interface.theme).unwrap_or_default())
    }

    /// Chooses the window's colours and keeps the choice with the person's settings.
    pub(crate) fn set_theme_choice(&mut self, choice: ThemeChoice) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.theme = choice.word().to_owned());
            }
            None => self.ui.theme = choice,
        }
    }

    /// What the window shows now: light or dark. It follows the choice at once, and the desktop as it was at the last frame.
    pub(crate) fn theme_shown(&self) -> Theme {
        self.theme_choice().shown_with(self.applied_theme.and_then(|(_, system)| system))
    }
}

/// Gives egui the colours `choice` shows, when the choice or what the desktop says differs from what egui was last given (`applied`).
///
/// With the desktop's choice egui is left to follow the desktop itself: a fixed theme is sent to the native window, and macOS then reports no change of the desktop's.
pub(crate) fn follow(ctx: &Context, choice: ThemeChoice, applied: &mut Option<(ThemeChoice, Option<Theme>)>) {
    let now = (choice, ctx.system_theme());
    if *applied == Some(now) {
        return;
    }
    *applied = Some(now);
    apply(ctx, choice.shown(ctx));
    if choice == ThemeChoice::System {
        ctx.options_mut(|options| options.fallback_theme = Theme::Light);
        ctx.set_theme(ThemePreference::System);
    }
}
