//! Pan & Zoom: a small picture of the page with a rectangle for the part of it the drawing area shows, and a slider of ten zooms.
//!
//! The rectangle is the view. Dragging it pans (`view.pan`), a press on the page outside it centres the view there, a corner dragged zooms about
//! its middle (`view.zoom`), and the slider (`stops.rs`) sets the zoom: the window commands the wheel and the status bar send, and no drawing
//! changes. The picture is the page as the renderer draws it, from a maker of the pane's own (`picture.rs`); until it is there, or when none
//! can be made, the shapes' outlines from the editing scene stand for it. It reaches a fifth of the page's size past the paper on every side,
//! and a larger rectangle is cut at its edge. The outlines are bounded (`thumb.rs`, counted by tests through `test_support/work.rs`): made once
//! for each revision, every shape with its box first and the rest of the budget shared as detail; the pane says how many are simplified or left out.

mod map;
mod picture;
mod stops;
mod thumb;

pub(super) use map::Map;
pub(crate) use thumb::Thumb;

use std::collections::HashSet;

use diacraft_i18n::{filled, tc, tl};
use egui::{CornerRadius, EventFilter, Key, Modifiers, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use picture::{PanPicture, Subject, want_of};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::canvas::picture::Pictures;
use crate::canvas::view::{MAX_TOP, MIN_ZOOM, POINTS_PER_INCH, View};
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::tip;
use crate::work;

/// How near a press must be to a corner of the rectangle, or to the thumb of the slider, to take it, in points.
const GRAB: f32 = 8.0;
/// The slider's width, the room between it and the picture, and the shortest it is, however flat the page.
const SLIDER_W: f32 = 24.0;
const SLIDER_GAP: f32 = 6.0;
const SLIDER_MIN_H: f32 = 150.0;
/// The room at each end of the slider's track, and the radius of its thumb.
const SLIDER_END: f32 = 9.0;
const THUMB_R: f32 = 6.0;
/// The keys the slider takes while it has the keyboard, so that the arrows do not move the keyboard or the shapes.
const SLIDER_KEYS: EventFilter = EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: true };
const SLIDER_MOVES: [Key; 6] = [Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End];

/// The selection as a set, kept while the selection is the same.
#[derive(Debug, Default)]
struct SelectedSet {
    ids: Vec<u32>,
    set: HashSet<u32>,
}

/// What a drag in the picture has hold of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grab {
    /// The inside of the rectangle (or the page, which first centres the view there): the view moves.
    Move,
    /// A corner of the rectangle: the view zooms.
    Corner,
}

/// What Pan & Zoom keeps between frames.
#[derive(Default)]
pub(crate) struct PanZoomState {
    grab: Option<Grab>,
    /// Where in the rectangle the drag took hold, from its middle: the rectangle follows the pointer by this, so that it does not jump to the pointer and
    /// does not lose the distance the pointer went before the drag began.
    offset: egui::Vec2,
    /// The outlines of all the shapes, made again when the drawing changes.
    thumb: Option<Thumb>,
    /// The outlines of the shapes selected, over the page's picture, with the selection they are of.
    picked: Option<(Vec<u32>, Thumb)>,
    selected: SelectedSet,
    /// The position the slider moved to, and the zoom it left.
    stop: Option<(usize, f64)>,
    /// The maker of the page's picture: the window's, handed to the drawing in front.
    pub(super) picture: PanPicture,
}

impl PanZoomState {
    /// A drawing replaced the open one: the picture of the old one is not shown for the new, and a drag of the old one is over.
    pub(crate) fn forget_picture(&mut self) {
        self.thumb = None;
        self.picked = None;
        self.selected = SelectedSet::default();
        self.grab = None;
        self.stop = None;
        self.picture.forget();
    }

    /// Draws the page's picture with `pictures`, in place of the maker the pane had.
    pub(crate) fn set_pictures(&mut self, pictures: Pictures) {
        self.picture.set_maker(pictures);
    }
}

impl DiacraftApp {
    pub(super) fn pan_zoom_body(&mut self, ui: &mut Ui, t: &Tokens, _body: Rect) {
        let Some(page) = self.current_page() else {
            ui.add(egui::Label::new(egui::RichText::new(tl!("No drawing open.")).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            return;
        };
        let page_size = self.current_page_size();
        let area = self.ui.canvas_rect;
        let view = self.ui.views.get(&page).copied().or_else(|| area.map(|a| View::fit_page(a, page_size)));
        let room = ui.available_width();
        let Some(map) = Map::new(page_size, room - SLIDER_W - SLIDER_GAP, ui.cursor().min) else {
            ui.label(tl!("The pane is too narrow."));
            return;
        };
        let height = map.thumb.height().max(SLIDER_MIN_H);
        let (row, _) = ui.allocate_exact_size(vec2(room, height), Sense::hover());
        let map = Map { thumb: Rect::from_min_size(row.min, map.thumb.size()), ..map };
        let resp = ui.interact(map.thumb, ui.scope_id().with("pan_zoom.thumb"), Sense::click_and_drag());
        let enabled = view.is_some() && area.is_some();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, tl!("Page picture with the view rectangle")));
        self.note("pane.pan_zoom.thumb", map.thumb, enabled);
        let shown = view.zip(area).map(|(view, area)| map.view_rect(&view, area));
        self.ask_for_page_picture(ui, &map, page, page_size);
        self.paint_thumb(ui, t, &map, page, page_size, shown);
        if let (Some(view), Some(area), Some(shown)) = (view, area, shown) {
            self.paint_view_rect(ui, t, &map, shown);
            self.pan_zoom_drag(ui, &resp, &map, &view, area, shown);
        }
        let slider = Rect::from_min_size(pos2(map.thumb.right() + SLIDER_GAP, row.top()), vec2(SLIDER_W, height));
        self.pan_zoom_slider(ui, t, slider, page_size);
        self.outline_note(ui, t, page);
        ui.add_space(8.0);
        self.zoom_words(ui, t);
    }

    /// Lets the maker of the page's picture take its answer in, and ask for the page as it is now once no drag or typing is on.
    fn ask_for_page_picture(&mut self, ui: &Ui, map: &Map, page: u32, page_size: (f64, f64)) {
        let ppp = ui.ctx().pixels_per_point();
        let max_side = ui.input(|i| i.max_texture_side) as f32;
        let quiet = !self.ui.edit.dragging() && !self.ui.edit.editing_text() && !ui.input(|i| i.pointer.any_down());
        let subject = Subject { generation: self.ui.generation, page, revision: self.session.revision(), thumb: map.thumb.size(), ppp };
        let want = want_of(map, page, page_size, ppp, max_side);
        let now = self.clock.now();
        if let Some(doc) = self.session.document() {
            self.ui.panes.pan_zoom.picture.frame(ui.ctx(), doc, subject, &want, now, quiet);
        }
        self.ui_panics = self.ui_panics.saturating_add(self.ui.panes.pan_zoom.picture.take_panics());
    }

    /// The paper and the part in view tinted, then the page's picture with the selection's outlines over it, or else the outlines of all the shapes.
    fn paint_thumb(&mut self, ui: &Ui, t: &Tokens, map: &Map, page: u32, page_size: (f64, f64), shown: Option<Rect>) {
        self.ensure_scene(page);
        // The outlines grow as the scene of a large page is read.
        if self.read_scene_ahead(page) {
            ui.ctx().request_repaint();
        }
        let painter = ui.painter_at(map.thumb);
        painter.rect_filled(map.thumb, CornerRadius::ZERO, t.canvas_fill);
        let paper = Rect::from_two_pos(map.thumb_point((0.0, page_size.1)), map.thumb_point((page_size.0, 0.0)));
        self.note("pane.pan_zoom.paper", paper, false);
        painter.rect_filled(paper, CornerRadius::ZERO, t.page_fill);
        painter.rect_stroke(paper, CornerRadius::ZERO, Stroke::new(1.0, t.page_border), StrokeKind::Outside);
        if let Some(cut) = shown.map(|r| r.intersect(map.thumb)).filter(|r| r.width() > 0.0 && r.height() > 0.0) {
            painter.rect_filled(cut, CornerRadius::ZERO, t.accent_soft);
        }
        let generation = self.ui.generation;
        let made = self.ui.panes.pan_zoom.picture.image(generation, page).map(|i| (i.texture_id(), i.screen_rect(paper, map.k)));
        if let Some((texture, rect)) = made {
            painter.image(texture, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
        }
        self.make_outlines(made.is_some());
        self.paint_outlines(&painter, t, map, made.is_some());
        painter.rect_stroke(map.thumb, CornerRadius::ZERO, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    }

    /// Makes the outlines again only when the scene is another: another page, another revision of the drawing. Over the page's picture only the
    /// shapes selected have one, made again also when the selection is another.
    fn make_outlines(&mut self, over_picture: bool) {
        let selection = self.ui.edit.selection();
        if self.ui.panes.pan_zoom.selected.ids != selection {
            self.ui.panes.pan_zoom.selected = SelectedSet { ids: selection.to_vec(), set: selection.iter().copied().collect() };
        }
        let generation = self.ui.generation;
        let Some(scene) = self.ui.edit.scene() else { return };
        let current = (generation, scene.page, scene.revision, scene.items.len());
        let state = &mut self.ui.panes.pan_zoom;
        if over_picture {
            if state.picked.as_ref().is_none_or(|(ids, thumb)| thumb.key != current || *ids != state.selected.ids) {
                let thumb = Thumb::build_of(scene, generation, |id| state.selected.set.contains(&id));
                state.picked = Some((state.selected.ids.clone(), thumb));
            }
        } else if state.thumb.as_ref().is_none_or(|thumb| thumb.key != current) {
            let thumb = Thumb::build(scene, generation);
            work::count(|w| {
                w.thumb_builds += 1;
                w.thumb_points = thumb.points;
                w.thumb_simplified = thumb.simplified;
                w.thumb_left_out = thumb.left_out;
            });
            state.thumb = Some(thumb);
        }
    }

    /// The outlines over the paper or the picture, those of the shapes selected in the accent colour.
    fn paint_outlines(&self, painter: &Painter, t: &Tokens, map: &Map, over_picture: bool) {
        let state = &self.ui.panes.pan_zoom;
        let thumb = if over_picture { state.picked.as_ref().map(|(_, thumb)| thumb) } else { state.thumb.as_ref() };
        let (plain, chosen) = (Stroke::new(1.0, t.text_dim), Stroke::new(1.5, t.accent));
        let mut painted = 0;
        for line in thumb.into_iter().flat_map(|thumb| &thumb.lines) {
            let stroke = if state.selected.set.contains(&line.id) { chosen } else { plain };
            let points: Vec<Pos2> = line.points.iter().map(|p| map.thumb_point(*p)).filter(|p| p.x.is_finite() && p.y.is_finite()).collect();
            painted += points.len();
            if points.len() >= 2 {
                painter.add(Shape::line(points, stroke));
            }
        }
        work::count(|w| w.thumb_painted = painted);
    }

    /// When the outlines stand for the picture and are not the whole of the drawing, the pane says so under them.
    fn outline_note(&mut self, ui: &mut Ui, t: &Tokens, page: u32) {
        let state = &self.ui.panes.pan_zoom;
        if state.picture.image(self.ui.generation, page).is_some() {
            return;
        }
        let Some(words) = state.thumb.as_ref().and_then(Thumb::words) else { return };
        ui.add_space(2.0);
        let r = ui.add(egui::Label::new(egui::RichText::new(&words).font(theme::font(size::LABEL - 1.0)).color(t.text_dim)).wrap());
        self.note("pane.pan_zoom.note", r.rect, false);
    }

    /// The rectangle of the view, with a handle at each corner that is in the picture.
    fn paint_view_rect(&mut self, ui: &Ui, t: &Tokens, map: &Map, shown: Rect) {
        let painter = ui.painter_at(map.thumb);
        painter.rect_stroke(shown, CornerRadius::ZERO, Stroke::new(1.5, t.accent), StrokeKind::Inside);
        self.note("pane.pan_zoom.view", shown, true);
        for corner in corners(shown) {
            if map.thumb.contains(corner) {
                let handle = Rect::from_center_size(corner, vec2(6.0, 6.0));
                painter.rect_filled(handle, CornerRadius::ZERO, t.handle_fill);
                painter.rect_stroke(handle, CornerRadius::ZERO, Stroke::new(1.0, t.accent), StrokeKind::Inside);
            }
        }
    }

    /// Reads the drag in the picture and sends `view.pan` or `view.zoom`.
    fn pan_zoom_drag(&mut self, ui: &Ui, resp: &egui::Response, map: &Map, view: &View, area: Rect, shown: Rect) {
        let near_corner = |p: Pos2| corners(shown).iter().any(|c| c.distance(p) <= GRAB);
        if resp.drag_started()
            && let Some(p) = ui.input(|i| i.pointer.press_origin())
        {
            let corner = near_corner(p);
            self.ui.panes.pan_zoom.grab = Some(if corner { Grab::Corner } else { Grab::Move });
            // A press inside the rectangle holds it where it was pressed; a press outside brings the middle of the view to the pointer.
            self.ui.panes.pan_zoom.offset = if !corner && shown.contains(p) { p - shown.center() } else { egui::Vec2::ZERO };
        }
        if resp.hovered()
            && let Some(p) = ui.input(|i| i.pointer.hover_pos())
        {
            let icon = if near_corner(p) {
                egui::CursorIcon::ResizeNwSe
            } else if shown.contains(p) {
                egui::CursorIcon::Grab
            } else {
                egui::CursorIcon::PointingHand
            };
            ui.ctx().set_cursor_icon(icon);
        }
        if resp.dragged() {
            match self.ui.panes.pan_zoom.grab {
                Some(Grab::Move) => {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let by = p - self.ui.panes.pan_zoom.offset - shown.center();
                        if by.length() > 0.01 {
                            self.pan_view(pan_for(view, map, by));
                        }
                    }
                }
                Some(Grab::Corner) => {
                    if let Some(p) = resp.interact_pointer_pos()
                        && let Some(zoom) = zoom_for(map, area, p - shown.center())
                        && (zoom - view.zoom).abs() > 1e-6
                    {
                        // `view.zoom` fails only with no drawing, and the pane draws nothing to drag without one.
                        let _ = self.execute("view.zoom", &json!({ "percent": zoom * 100.0 }));
                    }
                }
                None => {}
            }
        }
        if resp.drag_stopped() {
            self.ui.panes.pan_zoom.grab = None;
        }
        if resp.clicked()
            && let Some(p) = resp.interact_pointer_pos()
            && !near_corner(p)
        {
            self.pan_view(pan_for(view, map, p - shown.center()));
        }
    }

    fn pan_view(&mut self, by: (f64, f64)) {
        if by.0.is_finite() && by.1.is_finite() {
            let _ = self.execute("view.pan", &json!({ "dx": by.0, "dy": by.1 }));
        }
    }

    /// The zoom in words, under the picture.
    fn zoom_words(&mut self, ui: &mut Ui, t: &Tokens) {
        let enabled = self.command_enabled("view.zoom").is_ok();
        let zoom = self.zoom();
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(vec2(super::fields::LABEL_W, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_size(vec2(super::fields::LABEL_W, 22.0));
                let colour = if enabled { t.text } else { t.text_disabled };
                ui.label(egui::RichText::new(tc!("ribbon", "Zoom")).font(theme::font(size::LABEL)).color(colour));
            });
            ui.label(egui::RichText::new(format!("{:.0}%", zoom * 100.0)).font(theme::font(size::LABEL)).color(t.text));
        });
    }

    /// The slider of ten zooms beside the picture, 0 at the top and 9 at the bottom (`stops.rs`).
    fn pan_zoom_slider(&mut self, ui: &mut Ui, t: &Tokens, rect: Rect, page_size: (f64, f64)) {
        let area = self.ui.canvas_rect;
        let enabled = area.is_some() && self.command_enabled("view.zoom").is_ok();
        let sense = if enabled { Sense::click_and_drag() } else { Sense::hover() };
        let resp = ui.interact(rect, ui.scope_id().with("pan_zoom.slider"), sense);
        let x = rect.center().x;
        let track = Rect::from_min_max(pos2(x - 1.5, rect.top() + SLIDER_END), pos2(x + 1.5, rect.bottom() - SLIDER_END));
        let whole = area.map_or(1.0, |area| View::fit_page(area, page_size).zoom);
        let mut at = stops::position(self.zoom(), whole, self.ui.panes.pan_zoom.stop);
        if enabled {
            at = self.slider_input(ui, &resp, track, at, whole);
        }
        paint_slider(ui.painter(), t, track, at, resp.has_focus(), enabled);
        name_slider(ui, &resp, enabled, at, self.zoom());
        self.note("pane.pan_zoom.slider", rect, enabled);
        resp.screen_tip(tip(tc!("ribbon", "Zoom"), enabled));
    }

    /// Reads the press, the drag and the keys of the slider, moves it, and answers where it stands.
    fn slider_input(&mut self, ui: &Ui, resp: &Response, track: Rect, at: usize, whole: f64) -> usize {
        // A press takes the keyboard. One on the thumb moves nothing; one beside it goes to the nearest position.
        if resp.is_pointer_button_down_on() || resp.clicked() {
            ui.memory_mut(|m| m.request_focus_with_filter(resp.id, SLIDER_KEYS));
        }
        let on_thumb = |p: Pos2| (p.y - stops::height_of(at, track)).abs() <= GRAB;
        if let Some(p) = resp.interact_pointer_pos().filter(|p| resp.dragged() || (resp.clicked() && !on_thumb(*p))) {
            return self.move_slider(at, stops::pressed(p.y, track), whole);
        }
        if !resp.has_focus() {
            return at;
        }
        ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, SLIDER_KEYS));
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            resp.surrender_focus();
            return at;
        }
        match SLIDER_MOVES.into_iter().find(|key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, *key))) {
            Some(key) => self.move_slider(at, stops::moved(at, key), whole),
            None => at,
        }
    }

    /// Moves the slider from `from` to `to` by the window commands the wheel and the status bar send: the bottom shows the whole page, any other
    /// position its zoom. A move to where it stands changes nothing.
    fn move_slider(&mut self, from: usize, to: usize, whole: f64) -> usize {
        if to == from {
            return from;
        }
        // Both commands fail only with no drawing, and then the slider takes no input (`enabled`).
        let _ = if to == stops::WHOLE {
            self.execute("view.fitPage", &json!({}))
        } else {
            self.execute("view.zoom", &json!({ "percent": stops::zoom_at(to, from, whole) * 100.0 }))
        };
        self.ui.panes.pan_zoom.stop = Some((to, self.zoom()));
        to
    }
}

/// The track with a mark at each of the ten positions, and the thumb at `at`, ringed while it has the keyboard.
fn paint_slider(painter: &Painter, t: &Tokens, track: Rect, at: usize, focused: bool, enabled: bool) {
    painter.rect_filled(track, CornerRadius::same(2), t.input_border);
    for stop in 0..=stops::WHOLE {
        painter.hline(track.center().x - 4.0..=track.center().x + 4.0, stops::height_of(stop, track), Stroke::new(1.0, t.input_border));
    }
    let centre = pos2(track.center().x, stops::height_of(at, track));
    let (fill, edge) = if enabled { (t.page_fill, t.accent) } else { (t.icon_fill_disabled, t.text_disabled) };
    painter.circle(centre, THUMB_R, fill, Stroke::new(1.5, edge));
    if focused {
        painter.circle_stroke(centre, THUMB_R + 2.5, Stroke::new(1.5, t.accent));
    }
}

/// Names the slider for assistive technology: its position, and the zoom as its value.
fn name_slider(ui: &Ui, resp: &Response, enabled: bool, at: usize, zoom: f64) {
    resp.widget_info(|| egui::WidgetInfo::slider(enabled, at as f64, tl!("Pan & Zoom slider")));
    let percent = format!("{:.0}", zoom * 100.0);
    // i18n: What the zoom slider says of itself. {percent}: the zoom. {at}: which of its ten places the thumb is at.
    let value = filled(tl!("{percent}% (position {at})"), &[("percent", &percent), ("at", &at.to_string())]);
    ui.ctx().accesskit_node_builder(resp.id, |node| {
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(stops::WHOLE as f64);
        node.set_value(value);
    });
}

/// What `view.pan` is to be told (screen points, to the right and down) to bring the middle of the view `by` picture points towards the right and down. The page
/// moves the other way, so both are negative (`View::pan_by`).
pub(super) fn pan_for(view: &View, map: &Map, by: egui::Vec2) -> (f64, f64) {
    let s = view.scale() / map.k;
    (-f64::from(by.x) * s, -f64::from(by.y) * s)
}

/// The zoom (a fraction) at which the drawing area `area` shows what a rectangle with half-sizes `half` (picture points) holds, whose shape is the area's:
/// the larger of the two sizes is taken, so the pointer keeps the corner on or outside the rectangle. `None` for a rectangle of no size or no number.
pub(super) fn zoom_for(map: &Map, area: Rect, half: egui::Vec2) -> Option<f64> {
    if !(half.x.is_finite() && half.y.is_finite()) {
        return None;
    }
    let aspect = f64::from(area.width()) / f64::from(area.height().max(1.0));
    let half_w = f64::from(half.x.abs()).max(f64::from(half.y.abs()) * aspect) / map.k;
    let width_in = half_w * 2.0;
    if !(width_in.is_finite() && width_in > 1e-6) {
        return None;
    }
    let zoom = f64::from(area.width()) / (width_in * POINTS_PER_INCH);
    // The view holds it to the page's top (`View::zoom_about`).
    zoom.is_finite().then_some(zoom.clamp(MIN_ZOOM, MAX_TOP))
}

fn corners(r: Rect) -> [Pos2; 4] {
    [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()]
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/pan_zoom/tests.rs"]
mod tests;
