//! The frame of the program for a window that stands outside: whether it is shown, the window of the system it asks for, and what becomes of one that cannot be shown.

use diacraft_i18n::{context_text, tl};
use egui::{Context, Pos2, Rect, Ui, ViewportBuilder, ViewportId};

use super::Stand;
#[cfg(not(target_arch = "wasm32"))]
use super::ground::runs_on_wayland;
use super::screens::Screens;
#[cfg(not(target_arch = "wasm32"))]
use super::screens::listed;
use crate::app::DiacraftApp;
use crate::window::inner_window::Window;
use crate::window::theme::Tokens;
use crate::window::title_bar::APP_NAME;

/// The name the desktop knows the program's windows by: its desktop file and its icon.
const APP_ID: &str = "app.diacraft";

impl DiacraftApp {
    /// Reads what the system gives the program's window, and the screens: once at the start, and in every frame while a window floats. Run before anything of a frame, and of the
    /// requests of the control channel.
    pub(crate) fn read_ground(&mut self, ctx: &Context, frame: &eframe::Frame) {
        let outside = &mut self.ui.panes.outside;
        outside.ground.read_window(ctx);
        #[cfg(not(target_arch = "wasm32"))]
        if outside.ground.wayland.is_none() {
            self.take_wayland(runs_on_wayland(frame));
        }
        if self.ui.panes.floats.count() == 0 && !self.ui.panes.outside.screens.is_empty() {
            return;
        }
        if let Some(screens) = listed_screens(ctx, frame) {
            self.take_screens(Screens::new(screens));
        }
    }

    /// Keeps saved outside places while bringing restored panes inside on Wayland.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn take_wayland(&mut self, wayland: bool) {
        let panes = &mut self.ui.panes;
        panes.outside.ground.wayland = Some(wayland);
        if wayland {
            panes.floats.bring_all_inside();
        }
    }

    /// Takes the list of screens, and notes whether it is another one than before.
    pub(super) fn take_screens(&mut self, screens: Screens) {
        let outside = &mut self.ui.panes.outside;
        outside.screens_changed = outside.screens != screens;
        outside.screens = screens;
    }

    /// Ends a frame's look at the screens: what changed has been acted on.
    pub(in crate::window::inner_window) fn screens_were_looked_at(&mut self) {
        self.ui.panes.outside.screens_changed = false;
    }

    /// The corner of a window at `stand`, in points of the program's window from its own corner.
    pub(in crate::window::inner_window) fn corner_from_the_program(&self, stand: &Stand) -> Option<Pos2> {
        self.ui.panes.outside.ground.desk.zip(stand.corner).map(|(desk, corner)| desk.to_window(corner))
    }

    /// Shows `window` in a window of the system, and draws `content` in it. It comes back into the program's window when no screen shows its title any more, and when the system
    /// opens no window for it.
    pub(in crate::window::inner_window) fn outside_frame(
        &mut self,
        ctx: &Context,
        t: &Tokens,
        window: Window,
        content: &mut dyn FnMut(&mut DiacraftApp, &mut Ui, Rect),
    ) {
        let Some(stand) = self.ui.panes.floats.stand(window) else { return };
        let stand = stand.shown_in(ctx.cumulative_pass_nr());
        if self.a_dialog_is_up() {
            self.ui.panes.outside.under_dialog = true;
        }
        let outside = &self.ui.panes.outside;
        let lost = (outside.screens_changed || !stand.told) && !outside.screens.reach(&stand);
        if !outside.ground.windows || lost {
            self.bring_inside(window);
            ctx.request_repaint();
            return;
        }
        if self.is_put_away(&stand) {
            // The window goes and opens again where it stood. What is typed in it is sent as it is when a box is left.
            self.finish_edits_of(ctx, window);
            self.ui.panes.floats.put_stand(window, stand.again());
            return;
        }
        if !stand.told {
            self.forget_the_move(window);
        }
        self.ui.panes.floats.put_stand(window, stand);
        let (drawn, buttons) = (self.drawn_so_far(), self.ui.panes.buttons.len());
        let shown = ctx.try_show_viewport_immediate(viewport_of(window), builder(window, &stand), |ui, _| {
            // egui may draw a window twice for one frame: the controls of the first time are forgotten.
            self.forget_drawn_after(drawn);
            self.ui.panes.buttons.truncate(buttons);
            self.ui.panes.outside.here = Some(window);
            let inner = ui.ctx().clone();
            // Guarded here: a panic must not leave egui in the middle of this window's pass.
            self.guarded(&inner, "window", |app| app.outside_pass(ui, t, window, content));
            self.ui.panes.outside.here = None;
        });
        if !self.ui.panes.floats.is_outside(window) {
            // It was docked, closed or brought back from its own controls: the program's window shows where it is.
            ctx.request_repaint();
        } else if shown.is_none() {
            self.bring_inside(window);
            // i18n: said when the system opens no window for a pane that was to stand outside the program's window. {pane}: its title.
            let words = tl!("The system opened no window for {pane}, so it stays in this one.");
            self.set_notice(&words.replace("{pane}", context_text("ribbon", window.title())));
            ctx.request_repaint();
        }
    }

    /// Asks for a frame when the dialog that was open as the windows outside were drawn has gone since, by its own time too, as the start picture goes: they come back in that frame,
    /// or lose their cover.
    pub(crate) fn uncover_outside(&mut self, ctx: &Context) {
        if std::mem::take(&mut self.ui.panes.outside.under_dialog) && !self.a_dialog_is_up() {
            ctx.request_repaint();
        }
    }

    /// Whether a window that stands at `stand` is taken away for now: the program's window is minimized, or a dialog is open and the window stands over the program's window, where it
    /// could hide the dialog.
    fn is_put_away(&self, stand: &Stand) -> bool {
        let ground = self.ui.panes.outside.ground;
        if ground.folded {
            return true;
        }
        let over = stand.rect().zip(ground.rect()).is_some_and(|(pane, program)| pane.shrink(1.0).intersects(program));
        over && self.a_dialog_is_up()
    }

    /// Whether a dialog or a file chooser is open, which a save that runs is not.
    pub(super) fn a_dialog_is_up(&self) -> bool {
        self.splash_kind().is_some() || self.modal_besides_a_save() || self.file_dialog().is_some()
    }
}

/// The screens the system lists for the program's window. A browser lists none, nor does a test's window.
#[cfg(not(target_arch = "wasm32"))]
fn listed_screens(ctx: &Context, frame: &eframe::Frame) -> Option<Vec<Rect>> {
    let mac = ctx.os() == egui::os::OperatingSystem::Mac;
    let screens = frame.winit_window()?.available_monitors().map(|screen| {
        let (at, size) = (screen.position(), screen.size());
        listed((at.x, at.y), (size.width, size.height), if mac { screen.scale_factor() } else { 1.0 })
    });
    Some(screens.collect())
}

#[cfg(target_arch = "wasm32")]
fn listed_screens(_: &Context, _: &eframe::Frame) -> Option<Vec<Rect>> {
    None
}

/// The id of the system's window that shows `window`.
pub(super) fn viewport_of(window: Window) -> ViewportId {
    ViewportId::from_hash_of(("pane_window", window.word()))
}

/// The title of the system's window that shows `window`: what the taskbar and a screen reader call it.
pub(super) fn title_of(window: Window) -> String {
    format!("{} - {APP_NAME}", context_text("ribbon", window.title()))
}

/// The window the system is asked for: it belongs to the program's window, stays above it and goes down with it, where the system has such windows. It has no title bar of its
/// own, since the pane has one, and does not take the keyboard as it opens. It cannot be minimized alone: with no entry in the taskbar, nothing would bring it back.
fn builder(window: Window, stand: &Stand) -> ViewportBuilder {
    ViewportBuilder::default()
        .with_title(title_of(window))
        .with_app_id(APP_ID)
        .with_owner(ViewportId::ROOT)
        .with_minimize_button(false)
        .with_inner_size(stand.asked)
        .with_min_inner_size(window.least_outside())
        .with_clamp_size_to_monitor_size(false)
        .with_decorations(false)
        .with_active(false)
}
