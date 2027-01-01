//! What the system gives the program's window: whether it may open windows beside it, and where it lies.

use egui::{Context, Rect, Vec2};

use super::desk::Desk;

/// What the system gives the program's window: whether it may open windows beside it, and where it lies.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Ground {
    /// Whether the system opens more than the one window. A browser does not.
    pub windows: bool,
    /// Where the program's window lies, where the system says so.
    pub desk: Option<Desk>,
    /// How many units of the desktop a point of the program's window is.
    pub unit: f32,
    /// The size of the program's window, in points.
    pub size: Vec2,
    /// The program's window is minimized.
    pub folded: bool,
    /// Whether this window runs on Wayland, read once at startup.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) wayland: Option<bool>,
}

impl Ground {
    /// Read from the program's window, which is the one drawn now.
    pub fn read_window(&mut self, ctx: &Context) {
        self.windows = !ctx.embed_viewports();
        self.desk = Desk::of(ctx);
        self.unit = Desk::unit_of(ctx);
        self.size = ctx.content_rect().size();
        self.folded = ctx.input(|i| i.viewport().minimized) == Some(true);
    }

    /// Whether separate panes would stop responding when the program's window is covered.
    pub(super) fn keeps_panes_inside(self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.wayland == Some(true)
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    /// The rectangle of the program's window on the desktop.
    pub fn rect(self) -> Option<Rect> {
        self.desk.map(|desk| desk.rect(self.size))
    }
}

/// Uses the display of this window even when the session also offers another window system.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn runs_on_wayland(frame: &eframe::Frame) -> bool {
    use winit::raw_window_handle::{HasDisplayHandle as _, RawDisplayHandle};

    matches!(frame.display_handle().map(|handle| handle.as_raw()), Ok(RawDisplayHandle::Wayland(_)))
}
