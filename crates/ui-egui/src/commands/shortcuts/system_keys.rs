//! The keys that belong to the system and to no command: on a Mac's desktop Command+M puts the program's window away, and Control+Command+F toggles full screen.

use egui::os::OperatingSystem;
use egui::{Context, Event, Key, KeyboardShortcut, Modifiers, ViewportCommand, ViewportId};

use super::press_matches;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// On a Mac desktop, Command+M minimizes the main window and Control+Command+F toggles its full screen, whichever window has the keys: the main window,
    /// a pane outside, the window of a group or a master, with a text edit or a dialog open. Neither runs a command, ends an edit or repeats while a key is held.
    /// In Presentation Mode, which has a full screen of its own, both do nothing.
    pub(super) fn run_system_keys(&self, ctx: &Context) {
        if !self.on_a_mac_desktop() || self.presenting() {
            return;
        }
        let os = OperatingSystem::Mac;
        let minimize = KeyboardShortcut::new(Modifiers::COMMAND, Key::M);
        let control_command = Modifiers { alt: false, ctrl: true, shift: false, mac_cmd: true, command: true };
        let full_screen = KeyboardShortcut::new(control_command, Key::F);
        let full_screen_now = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        let (mut minimize_pressed, mut full_screen_pressed) = (false, false);
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                let Event::Key { key, pressed: down, repeat, modifiers, .. } = event else { return true };
                if !*down {
                    return true;
                }
                if press_matches(os, &minimize, *key, *modifiers) {
                    minimize_pressed |= !*repeat;
                    return false;
                }
                if press_matches(os, &full_screen, *key, *modifiers) {
                    full_screen_pressed |= !*repeat;
                    return false;
                }
                true
            });
        });
        if minimize_pressed {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Minimized(true));
        }
        if full_screen_pressed {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Fullscreen(!full_screen_now));
        }
    }
}
