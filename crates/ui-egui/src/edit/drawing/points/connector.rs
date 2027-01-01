//! The three marks of a connector under the Pencil: one at each end, which moves the end (`connector.reconnect`), and one on the middle leg of its
//! route, which moves the leg with both ends still glued (`connector.edit_path`).

use egui::{CursorIcon, Painter};

use super::marks::{paint_control, paint_vertex};
use crate::app::DiacraftApp;
use crate::edit::connectors::legs::LegHandle;
use crate::edit::drags::gesture::{Mode, end_at};
use crate::edit::geom::{self, P};
use crate::edit::scene::Kind;
use crate::edit::{Cx, HANDLE_REACH};
use crate::window::theme::Tokens;

/// The connector the Pencil marks: its id and its two ends, in paper inches on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Link {
    pub id: u32,
    pub begin: P,
    pub end: P,
}

impl DiacraftApp {
    /// The connector selected, when it takes the Pencil's marks: a connector that shows its handles. A line the drawing tools drew is marked as a shape is.
    pub(super) fn link_for(&self, cx: &Cx) -> Option<Link> {
        let item = self.single().filter(|item| item.kind == Kind::Connector && !item.no_obj_handles)?;
        self.ui.edit.scene.as_ref().filter(|s| s.page == cx.page)?;
        let doc = self.session.document()?;
        if diacraft_engine::draw::pen::is_drawn_line(doc, cx.page, item.id) {
            return None;
        }
        let (begin, end) = item.ends?;
        Some(Link { id: item.id, begin, end })
    }

    /// The handle of the middle leg of the connector marked, if its route has legs a person can move.
    pub(super) fn link_middle(&self, cx: &Cx) -> Option<LegHandle> {
        let link = self.ui.edit.points.link?;
        self.ui.edit.legs.as_ref().filter(|legs| legs.connector() == link.id)?.middle_handle(cx.view.scale())
    }

    /// The drag a press at `p` on a mark of the connector starts: an end takes the press first, as the Pointer Tool's handles do.
    pub(super) fn press_on_link(&mut self, cx: &Cx, p: P) -> Option<Mode> {
        let link = self.ui.edit.points.link?;
        if let Some(end) = self.single().and_then(|item| end_at(item, p, cx.reach(HANDLE_REACH))) {
            return Some(Mode::Reshape { id: link.id, end });
        }
        self.legs_refresh(cx);
        let handle = self.link_middle(cx).filter(|h| geom::distance(h.at, p) <= cx.reach(HANDLE_REACH))?;
        self.ui.edit.legs.as_ref()?.leg_drag(link.id, handle)
    }

    /// The cursor over a mark of the connector.
    pub(super) fn link_cursor(&self, cx: &Cx, p: P) -> Option<CursorIcon> {
        self.ui.edit.points.link?;
        if self.single().and_then(|item| end_at(item, p, cx.reach(HANDLE_REACH))).is_some() {
            return Some(CursorIcon::PointingHand);
        }
        let handle = self.link_middle(cx).filter(|h| geom::distance(h.at, p) <= cx.reach(HANDLE_REACH))?;
        Some(if handle.level { CursorIcon::ResizeVertical } else { CursorIcon::ResizeHorizontal })
    }

    /// Paints the marks of the connector: a square at each end and a round mark on the middle leg.
    pub(super) fn paint_link_marks(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some(link) = self.ui.edit.points.link else { return };
        for end in [link.begin, link.end] {
            paint_vertex(painter, t, cx.screen_at(end), false, true);
        }
        if let Some(handle) = self.link_middle(cx) {
            paint_control(painter, t, cx.screen_at(handle.at), false, true);
        }
    }
}
