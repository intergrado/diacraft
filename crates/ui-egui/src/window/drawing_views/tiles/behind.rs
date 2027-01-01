//! A window that is not in front, painted in its tile: its page, zoom, scroll and selection as it was left, with its own pictures.

use egui::{Order, PointerButton, Rect, Ui};

use super::Parts;
use super::area::foot_ui;
use crate::app::DiacraftApp;
use crate::canvas::grid::{GridLines, paint_grid, paint_rulers};
use crate::canvas::page_drawing::{PageFrame, paint_page_lost, paint_page_paper, paint_page_picture, paper_past};
use crate::canvas::picture::{MARGIN, Want};
use crate::edit::Cx;
use crate::features::relayout::paint_page_breaks;
use crate::state::drawings::Tab;
use crate::state::{CanvasReport, PictureReport};
use crate::window::theme::Tokens;

/// What a tile's picture may cost.
#[derive(Clone, Copy)]
pub(super) struct Allowance {
    /// The most pixels it has: past them it is drawn at a lower density.
    pub(super) pixels: f32,
    /// Whether one may be asked for in this frame.
    pub(super) asks: bool,
}

/// What was painted of a window behind.
#[derive(Default)]
pub(super) struct Painted {
    /// A picture was asked for.
    pub(super) asked: bool,
    /// Its drawing area.
    pub(super) area: Option<Rect>,
    /// Its page tabs in view, each with the page and its place.
    pub(super) tabs: Vec<(u32, Rect)>,
}

impl DiacraftApp {
    /// Paints the window `tab`, which is not in front, in the parts of its tile and reads the looking input over it. It leaves no trace in the drawing or the window in front, and a bug that
    /// panics costs this tile and not the frame.
    pub(super) fn paint_window_behind(&mut self, ui: &mut Ui, t: &Tokens, tab: Tab, parts: &Parts, allowance: Allowance) -> Painted {
        let ctx = ui.ctx().clone();
        let painted = self.guarded(&ctx, "tile", |app| {
            app.unnoted(|app| {
                app.in_window(tab, |app| {
                    let before = app.ui.pictures.requested;
                    let bounds = parts.body;
                    let area = app.drawing_part(bounds);
                    let canvas = app.take_presses_behind(ui, tab.view, bounds, area);
                    app.paint_behind(ui, t, bounds, allowance, tab, canvas.as_ref());
                    let tabs = parts.foot.map(|foot| app.page_tabs_behind(&mut foot_ui(ui, t, tab.view, foot), t)).unwrap_or_default();
                    Painted { asked: app.ui.pictures.requested != before, area: app.ui.canvas_rect, tabs }
                })
            })
        });
        painted.flatten().unwrap_or_default()
    }

    /// Paints the window in the window's fields as [`DiacraftApp::canvas`] paints the one in front, without what only the window in front has: a drag of shapes, a text box and previews.
    fn paint_behind(&mut self, ui: &Ui, t: &Tokens, bounds: Rect, allowance: Allowance, tab: Tab, canvas: Option<&egui::Response>) {
        let Some(page) = self.page_on_view() else { return };
        let settings = self.page_settings_now(page).unwrap_or_default();
        let area = self.drawing_part(bounds);
        let mut view = self.view_of(page, area, settings.size);
        let middle = canvas.filter(|response| response.dragged_by(PointerButton::Middle)).map(egui::Response::drag_delta);
        let hovered = self.behind_wheel_hovered(ui, area, tab, canvas);
        let rest = canvas.map_or(ui.scope_id(), |response| response.id).with("wheel_rest");
        let was = view;
        self.wheel_and_middle_input(ui.ctx(), area, &mut view, middle, hovered, rest);
        let mut moved = view;
        moved.top = was.top;
        if moved != was {
            ui.ctx().request_repaint();
        }
        self.ui.canvas_rect = Some(area);
        self.ui.views.insert(page, view);
        let cx = Cx { area, view, page, settings };
        let painter = ui.painter_at(bounds);
        let in_area = painter.with_clip_rect(area);
        let frame = PageFrame { id: page, rect: view.page_rect(area, settings.size), scale: view.scale() };
        let group = self.group_on_view(page);
        let paper = if group.is_some() { paper_past(frame, area) } else { frame };
        paint_page_paper(&in_area, t, &paper);
        let mut report = CanvasReport { page: Some(frame.rect), rulers: self.ui.show_rulers, ..CanvasReport::default() };
        if self.ui.show_grid {
            let [x, y] = self.grid_looks(page, view.scale());
            report.grid_lines = paint_grid(&painter, t, &view, area, &paper, &settings, &GridLines { x, y, ppp: ui.ctx().pixels_per_point() });
            report.grid = [x, y];
        }
        self.ui.pictures.show_group(group);
        self.picture_behind(ui, &cx, &frame, allowance);
        let image = self.ui.pictures.image(page);
        paint_page_picture(&in_area, t, image, &frame);
        report.picture = image.map(|image| PictureReport { size: image.size, lit: image.lit, rough: image.rough });
        if let Some(lines) = self.page_break_lines(page).filter(|_| group.is_none()) {
            report.page_breaks = paint_page_breaks(&in_area, t, &view, area, &frame, settings.size, &lines);
        }
        self.paint_guides(&in_area, t, &cx);
        // What is selected, the connection points and the comments are read of the active document: a window that shows another one shows none.
        if self.ui.drawing_views.shows_the_active_document() {
            self.paint_marks_behind(&in_area, t, &cx);
        }
        if let Some(words) = self.ui.pictures.lost(page) {
            paint_page_lost(&in_area, t, &frame, words);
        }
        if self.ui.show_rulers {
            paint_rulers(&painter, t, &view, bounds, area, &paper, &settings);
        }
        self.paint_right_bar(ui, t, (bounds, area), self.scroll_content(page, settings.size), &view, false);
        self.ui.report = report;
    }

    /// Whether the wheel and a pinch look at the window `tab` behind: the pointer is over its drawing area, no button is down, nothing floats or lies over it, and this window is the one under the pointer.
    fn behind_wheel_hovered(&self, ui: &Ui, area: Rect, tab: Tab, canvas: Option<&egui::Response>) -> bool {
        let Some(response) = canvas else { return false };
        if !response.hovered() || self.presenting() || self.is_modal_open() || self.ui.backstage.is_some() {
            return false;
        }
        let ctx = ui.ctx();
        let (at, free) = ctx.input(|i| (i.pointer.hover_pos(), !i.pointer.any_down() && !i.pointer.any_pressed()));
        let Some(at) = at.filter(|_| free) else { return false };
        if !area.contains(at) || !self.clear_of_the_panels(ui, area).contains(at) || self.ui.panes.covers(at) {
            return false;
        }
        let top = self.drawings.tiles.layout.seats.iter().rev().find(|seat| seat.rect.contains(at));
        if top.is_none_or(|seat| seat.tab != tab) {
            return false;
        }
        ctx.layer_id_at(at).is_none_or(|layer| layer.order == Order::Background)
    }

    /// Takes the pictures that have come for the tile, and asks for one if it needs one and may ask now. The page itself says when it could not be drawn.
    fn picture_behind(&mut self, ui: &Ui, cx: &Cx, frame: &PageFrame, allowance: Allowance) {
        let ctx = ui.ctx();
        if !allowance.asks {
            self.ui.pictures.collect(ctx, self.clock.now());
            ctx.request_repaint();
            return;
        }
        let ppp = ctx.pixels_per_point();
        let whole = cx.area.size() * (1.0 + 2.0 * MARGIN) * ppp;
        let density = (allowance.pixels / (whole.x * whole.y).max(1.0)).sqrt().min(1.0);
        let max_side = ctx.input(|i| i.max_texture_side) as f32;
        let want = Want { page: cx.page, page_rect: frame.rect, scale: frame.scale, area: cx.area, ppp: ppp * density, max_side };
        self.update_picture(ctx, &want);
    }
}
