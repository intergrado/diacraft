//! The cursor over a handle of the selection, or over what a press takes at one.

use egui::CursorIcon;

use super::{end_at, handle_at_where, resize_cursor, rotation_handle};
use crate::app::DiacraftApp;
use crate::edit::geom::{self, P};
use crate::edit::scene::Kind;
use crate::edit::{Cx, HANDLE_REACH};

impl DiacraftApp {
    /// The cursor for the handle of the selected shape under `p`, if there is one.
    pub(in crate::edit) fn handle_cursor(&self, cx: &Cx, p: P) -> Option<CursorIcon> {
        // The pin that shows is taken by the pointer before the handles under it.
        if self.pin_under(cx, p) {
            return Some(CursorIcon::Grab);
        }
        let Some(item) = self.single() else { return self.combined_cursor(cx, p) };
        // A control handle drawn over the sizing handles (`controls.rs`).
        if let Some(cursor) = self.control_cursor(cx, item, p) {
            return Some(cursor);
        }
        let reach = cx.reach(HANDLE_REACH);
        if let Some((_, handle)) = rotation_handle(item, cx)
            && geom::distance(handle, p) <= reach
        {
            return Some(CursorIcon::Grab);
        }
        match item.kind {
            Kind::Shape | Kind::Group if item.resizable() => {
                let basis = item.basis()?;
                handle_at_where(&basis, p, cx, crate::window::theme::select::HANDLE, |h| item.takes_handle(h))
                    .map(|handle| resize_cursor(&basis, handle))
            }
            Kind::Connector => end_at(item, p, reach)
                .filter(|_| !item.no_obj_handles)
                .map(|_| CursorIcon::Crosshair)
                .or_else(|| self.side_cursor(cx, item, p))
                .or_else(|| self.bow_cursor(cx, item, p))
                .or_else(|| self.leg_cursor(cx, item.id, p)),
            _ => None,
        }
    }
}
