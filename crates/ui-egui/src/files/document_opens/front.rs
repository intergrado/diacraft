//! The window comes to the front when another start of the program hands files over.
//!
//! The window asks for the focus. Where the system may not give it (Wayland, whose compositor wants the activation token of the start that hands over;
//! Windows' rules for the focus), the window's entry in the taskbar asks for attention [`GRACE`] later, until the person comes to the window.

use std::time::Duration;

use egui::{Context, UserAttentionType, ViewportCommand};

use crate::DiacraftApp;

/// How long the system has to give the window the focus before its taskbar entry asks for attention.
const GRACE: Duration = Duration::from_millis(700);

/// A window on its way to the front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ToTheFront {
    /// When the taskbar entry asks for attention, on the window's clock; `None` once it does.
    until: Option<Duration>,
}

/// What gives a window the focus with an activation token of another start: the window's own (`eframe::Frame`), or a test's.
pub(crate) trait Activation {
    /// Asks the window system to activate the window with `token`. The system may refuse without a word.
    fn activate(&self, token: String);
}

impl ToTheFront {
    /// Asks for the front at `now`: with `token` where the window system takes one, and as every system understands it.
    pub(super) fn begin(ctx: &Context, window: &dyn Activation, token: Option<String>, now: Duration) -> ToTheFront {
        // A minimised window takes no focus: it is shown first.
        if ctx.input(|i| i.viewport().minimized) == Some(true) {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        }
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        if let Some(token) = token {
            window.activate(token);
        }
        ctx.request_repaint_after(GRACE);
        ToTheFront { until: Some(now.saturating_add(GRACE)) }
    }
}

impl DiacraftApp {
    /// Takes the way to the front a step on: it ends when the window has the focus, and after [`GRACE`] the taskbar entry asks for attention.
    pub(super) fn advance_to_the_front(&mut self, ctx: &Context) {
        let Some(way) = self.opening.front else { return };
        let focused = ctx.input(|i| i.viewport().focused) == Some(true);
        match way.until {
            Some(_) if focused => self.opening.front = None,
            // X11 keeps the mark until the window takes it away.
            None if focused => {
                ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(UserAttentionType::Reset));
                self.opening.front = None;
            }
            Some(until) if self.clock.now() >= until => {
                ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(UserAttentionType::Informational));
                self.opening.front = Some(ToTheFront { until: None });
            }
            Some(until) => ctx.request_repaint_after(until.saturating_sub(self.clock.now())),
            None => {}
        }
    }
}

/// The window's own. Only Wayland takes a token: elsewhere the focus the window asked for is all there is.
impl Activation for eframe::Frame {
    fn activate(&self, token: String) {
        #[cfg(target_os = "linux")]
        if let Some(window) = self.winit_window() {
            use winit::platform::wayland::WindowExtWayland;
            // X11, or a compositor without the protocol: the taskbar entry asks for attention if the focus does not come.
            if window.activate_with_token(winit::window::ActivationToken::from_raw(token)).is_err() {
                log::debug!("the window system takes no activation token");
            }
        }
        #[cfg(not(target_os = "linux"))]
        drop(token);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/document_opens/front/tests.rs"]
mod tests;
