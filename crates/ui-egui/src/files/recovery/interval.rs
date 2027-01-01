//! The minutes between recovery copies: a person's setting, of its own for the desktop program and for the browser.

use crate::app::DiacraftApp;
use crate::host::prefs_host::{DEFAULT_BROWSER_RECOVERY_MINUTES, DEFAULT_RECOVERY_MINUTES, MOST_RECOVERY_MINUTES};

impl DiacraftApp {
    /// The minutes between recovery copies (File, Options, Save): 0 writes none. A window with no settings keeps the number for its run.
    pub(crate) fn recovery_interval(&self) -> u16 {
        let in_page = self.keeps_copies_in_a_page();
        let minutes = match self.prefs() {
            Some(profile) if in_page => profile.get().interface.browser_recovery_minutes,
            Some(profile) => profile.get().interface.recovery_minutes,
            None => self.recovery.minutes.unwrap_or(first_minutes(in_page)),
        };
        minutes.min(MOST_RECOVERY_MINUTES)
    }

    /// Sets the minutes between recovery copies, 0 for none: kept with the person's settings, shortly after and when the window closes.
    pub(crate) fn set_recovery_interval(&mut self, minutes: u16) {
        let minutes = minutes.min(MOST_RECOVERY_MINUTES);
        let in_page = self.keeps_copies_in_a_page();
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| {
                    let interface = &mut prefs.interface;
                    *(if in_page { &mut interface.browser_recovery_minutes } else { &mut interface.recovery_minutes }) = minutes;
                });
            }
            None => self.recovery.minutes = Some(minutes),
        }
    }
}

/// The minutes of a person who has set none: a page ends more easily than a program, and the browser may drop one in the background without a word, so its copies come sooner.
pub(crate) const fn first_minutes(in_page: bool) -> u16 {
    if in_page { DEFAULT_BROWSER_RECOVERY_MINUTES } else { DEFAULT_RECOVERY_MINUTES }
}
