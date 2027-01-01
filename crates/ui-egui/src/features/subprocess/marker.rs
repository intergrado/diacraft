//! The marker on a shape with a sub-process page: where it stands, its drawing, the link that assistive technology sees, and Presentation Mode's part.
//!
//! The marker is the window's, painted over the page: it is in no cell, no file, no print and no picture. A press on it on the drawing area is
//! `edit/drags/marker_press.rs`.

use egui::accesskit::Action;
use egui::{Color32, CursorIcon, Id, Key, Painter, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};

use diacraft_i18n::tc;

use super::Led;
use crate::app::DiacraftApp;
use crate::canvas::page_drawing::PageFrame;
use crate::canvas::view::View;
use crate::edit::Cx;
use crate::edit::scene::Item;
use crate::help::ScreenTips as _;
use crate::help::tips::TipThing;
use crate::window::theme::Tokens;

/// The side of the marker's square, at every zoom, in points.
const SIDE: f32 = 14.0;
/// The side of the square round its middle that a press answers in.
const HIT: f32 = 24.0;
/// The most markers a frame draws.
const MAX_MARKERS: usize = 500;

/// A marker as a frame draws it: the shape, the page it leads to, its link's row and the middle of its square.
#[derive(Clone, Debug)]
pub(crate) struct Marker {
    pub id: u32,
    pub name: String,
    pub link: String,
    pub middle: Pos2,
}

/// A press on a marker, held until the button is let go.
pub(crate) struct Pressed {
    pub id: u32,
    pub link: String,
    /// What was selected before the press, which a click leaves as it was.
    pub selected: Vec<u32>,
    pub guides: Vec<u32>,
}

impl DiacraftApp {
    /// Reads the shapes of `page` that lead to a page, and the page as the pointer sees it when there are any, before the markers are drawn.
    pub(crate) fn read_subprocess_marks(&mut self, page: u32) {
        if !self.led_shapes(page).is_empty() {
            self.ensure_scene(page);
        }
    }

    /// The markers on view on the page of `cx`, the front shapes' first: at most [`MAX_MARKERS`], none for a shape on a hidden layer.
    pub(crate) fn subprocess_markers(&self, cx: &Cx) -> Vec<Marker> {
        let Some(led) = self.led_kept(cx.page) else { return Vec::new() };
        let revision = self.session.revision();
        let Some(scene) = self.ui.edit.scene().filter(|scene| scene.page == cx.page && scene.revision == revision) else { return Vec::new() };
        let shown = |led: &Led| -> Option<Marker> {
            let item = scene.get(led.id).filter(|_| !scene.standing(led.id).hidden)?;
            let middle = marker_middle(screen_box(cx, item))?;
            cx.area.intersects(square(middle)).then(|| Marker { id: led.id, name: led.name.clone(), link: led.link.clone(), middle })
        };
        // The list is in drawing order, the last in front.
        led.iter().rev().filter_map(shown).take(MAX_MARKERS).collect()
    }

    /// The front-most marker whose 24 point square holds `at`.
    pub(crate) fn subprocess_marker_under(&self, cx: &Cx, at: Pos2) -> Option<Marker> {
        self.subprocess_markers(cx).into_iter().find(|marker| Rect::from_center_size(marker.middle, vec2(HIT, HIT)).contains(at))
    }

    /// Paints the markers over the page's picture, the one with the keyboard's focus with a ring.
    pub(crate) fn paint_subprocess_markers(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        for marker in self.subprocess_markers(cx).iter().rev() {
            paint_marker(painter, t, marker.middle, painter.ctx().memory(|m| m.has_focus(widget_id(marker.id))));
        }
    }

    /// Each marker on view as a link to assistive technology, named for its page and described by its shape; those of the shapes selected take the keyboard, and Enter
    /// or Space on one opens its page.
    pub(crate) fn subprocess_links(&mut self, ui: &Ui, cx: &Cx) {
        for marker in self.subprocess_markers(cx) {
            let selected = self.ui.edit.selection().contains(&marker.id);
            let sense = if selected { Sense::focusable_noninteractive() } else { Sense::hover() };
            let response = ui.interact(square(marker.middle), widget_id(marker.id), sense);
            self.note(format!("subprocess.marker.{}", marker.id), response.rect, true);
            self.tell_of_the_marker(ui, &response, cx.page, &marker);
            if activated(ui, &response) {
                self.follow_subprocess_link(marker.id, &marker.link);
            }
        }
    }

    /// Follows the row `link` of shape `id` as `window.followLink` does, and says what refuses it.
    pub(crate) fn follow_subprocess_link(&mut self, id: u32, link: &str) {
        if let Err(e) = self.execute("window.followLink", &serde_json::json!({"id": id, "link": link})) {
            self.say_failure(&e);
        }
    }

    /// What a plain click in Presentation Mode meets at `at`: the shape of a marker and its row, else a shape that has a link.
    pub(crate) fn presented_target(&mut self, page: u32, view: &View, area: Rect, at: Pos2) -> Result<Option<(u32, Option<String>)>, String> {
        self.read_subprocess_marks(page);
        if let Some(settings) = self.page_settings_now(page)
            && let Some(marker) = self.subprocess_marker_under(&Cx { area, view: *view, page, settings }, at)
        {
            return Ok(Some((marker.id, Some(marker.link))));
        }
        Ok(self.link_shape_at(page, view, area, at)?.map(|id| (id, None)))
    }

    /// The page of Presentation Mode with its markers, their links and the hand and tip of the one the pointer is over.
    pub(crate) fn paint_presentation_and_markers(&mut self, ui: &Ui, t: &Tokens, screen: Rect, place: &PageFrame) {
        self.paint_presentation(ui, t, screen, place);
        self.read_subprocess_marks(place.id);
        let Some(settings) = self.page_settings_now(place.id) else { return };
        let cx = Cx { area: screen, view: View::fit_page(screen, settings.size), page: place.id, settings };
        self.subprocess_links(ui, &cx);
        self.paint_subprocess_markers(&ui.painter_at(screen), t, &cx);
        let over = ui.input(|i| i.pointer.latest_pos()).and_then(|at| self.subprocess_marker_under(&cx, at));
        if let Some(marker) = over {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            if let Some(response) = ui.ctx().read_response(Self::presentation_id()) {
                response.drawing_tip(TipThing::Marker { page: place.id, id: marker.id }, open_words(&marker.name));
            }
        }
    }

    fn tell_of_the_marker(&self, ui: &Ui, response: &Response, page: u32, marker: &Marker) {
        if !ui.ctx().has_accesskit_node(egui::accesskit_root_id()) {
            return;
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Link, true, open_words(&marker.name)));
        let Some(doc) = self.session.document() else { return };
        let called = crate::canvas::selection_words::called_of(doc, page, marker.id);
        ui.ctx().accesskit_node_builder(response.id, |node| node.set_description(called.as_str()));
    }
}

/// The tip and the name of the marker of the page `name`.
pub(crate) fn open_words(name: &str) -> String {
    tc!("ribbon", "Open page \"{name}\"").replace("{name}", name)
}

/// Where the middle of the marker of a shape whose box on screen is `shape` stands: 10 points inside its lower right corner, or right of it for a box narrower than 48
/// points or lower than 28. None for a box under 8 points on both sides, or one that is no box.
pub(super) fn marker_middle(shape: Rect) -> Option<Pos2> {
    let (width, height) = (shape.width(), shape.height());
    if !(width.is_finite() && height.is_finite() && width >= 0.0 && height >= 0.0) || (width < 8.0 && height < 8.0) {
        return None;
    }
    let corner = shape.right_bottom();
    let middle = if width < 48.0 || height < 28.0 { pos2(corner.x + 10.0, corner.y - 7.0) } else { pos2(corner.x - 10.0, corner.y - 10.0) };
    (middle.x.is_finite() && middle.y.is_finite()).then_some(middle)
}

/// The colour of the square.
pub(super) fn marker_fill(t: &Tokens) -> Color32 {
    t.panel_fill
}

/// The colour of its outline and of its arrow.
pub(super) fn marker_ink(t: &Tokens) -> Color32 {
    t.accent
}

fn square(middle: Pos2) -> Rect {
    Rect::from_center_size(middle, vec2(SIDE, SIDE))
}

fn widget_id(id: u32) -> Id {
    Id::unique(("subprocess.marker", id))
}

/// The box of a shape on the screen: the upright box round its corners.
fn screen_box(cx: &Cx, item: &Item) -> Rect {
    let corners = item.corners.map(|corner| cx.screen_at(corner));
    corners.iter().fold(Rect::NOTHING, |mut so_far, &corner| {
        so_far.extend_with(corner);
        so_far
    })
}

/// Whether Enter or Space was pressed on the marker with the keyboard's focus, or assistive technology asked for it.
fn activated(ui: &Ui, response: &Response) -> bool {
    let keys = response.has_focus() && ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space));
    keys || ui.input(|i| i.has_accesskit_action_request(response.id, Action::Click))
}

/// The square, and in it an arrow down and right to a short line.
fn paint_marker(painter: &Painter, t: &Tokens, middle: Pos2, focused: bool) {
    let (fill, ink) = (marker_fill(t), marker_ink(t));
    painter.rect(square(middle), 3, fill, Stroke::new(1.0, ink), StrokeKind::Inside);
    if focused {
        painter.rect_stroke(square(middle), 4, Stroke::new(2.0, ink), StrokeKind::Outside);
    }
    let line = Stroke::new(1.5, ink);
    let tip = middle + vec2(2.0, 2.0);
    painter.line_segment([middle + vec2(-3.5, -3.5), tip], line);
    painter.line_segment([tip, tip + vec2(-4.0, 0.0)], line);
    painter.line_segment([tip, tip + vec2(0.0, -4.0)], line);
    painter.line_segment([middle + vec2(-3.5, 4.5), middle + vec2(3.5, 4.5)], line);
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/subprocess/marker/tests.rs"]
mod tests;
