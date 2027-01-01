//! The drawing area: the workspace, the page on it, and the rulers and grid over it.
//!
//! Panning and zooming work on the page as it is: the wheel scrolls (or zooms, with the mouse wheel setting on), Ctrl with the wheel steps
//! the zoom through the presets about the pointer and a pinch glides about it (`view.rs`), a drag with the middle button
//! moves the page, and with Ctrl and Shift held the pointer is a magnifier (`magnifier.rs`). The primary button draws (`edit`).
//! Fingers move and zoom the page too (`touch.rs`). What the page itself draws is asked of one function, `page_drawing::paint_page_drawing`;
//! the grid, the rulers and the guides are overlays drawn here, from the View tab's check boxes (the
//! guides are `edit/drags/guides.rs`). The grid's lines are those the engine's snap pulls a drag to (`edit/drags/snapping.rs`), in the
//! drawing's units and at its scale. A drag out of a ruler makes a guide.

pub mod grid;
pub mod page_drawing;
pub mod picture;
pub mod render_worker;
pub mod snap_reader;
pub mod view;

pub(crate) mod drawing_node;
pub(crate) mod glide;
mod magnifier;
mod page_resize;
pub(crate) mod presentation;
pub(crate) mod preview_worker;
pub(crate) mod ruler_marks;
pub(crate) mod scroll;
pub(crate) mod selection_words;
pub(crate) mod touch;

use diacraft_i18n::tl;
use egui::{Align2, CursorIcon, Frame, Id, PointerButton, Rect, Sense, Ui, Vec2, pos2, vec2};

use crate::app::DiacraftApp;
use crate::panes::Side;
use crate::ribbon::mini_toolbar::MenuNow;
use crate::state::CanvasReport;
use crate::window::theme::{self, Tokens, size};
use page_drawing::{PageFrame, PageSettings, paint_page_lost, paint_page_paper, paint_page_picture, paper_past};
use view::View;

/// The least the drawing area is made, in points, so that a hostile window size cannot give a zero or negative area.
const MIN_AREA: f32 = 16.0;

/// Where the drawing is: the whole area with its rulers, the part inside them, and the page shown.
#[derive(Clone, Copy)]
struct Where {
    bounds: Rect,
    area: Rect,
    page: u32,
}

impl DiacraftApp {
    pub(crate) fn canvas(&mut self, ui: &mut Ui, t: Tokens) {
        let frame = Frame::new().fill(t.canvas_fill);
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            self.run_probe(crate::Stage::Panel("canvas"));
            let bounds = ui.max_rect();
            // Just inside its edges a pane docks whose title is held (`panes/dock/landing.rs`).
            self.ui.panes.docks.frame.area = Some(bounds);
            // A finger on the drawing never reaches egui, so the window's own record of fingers is asked as well.
            self.ui.scroll.note_touch(self.ui.touch.in_use() || ui.input(|i| i.has_touch_screen()));
            // A drag held near an edge of the drawing area moves the view before the drawing is landed and painted. A master's drag does so where the Shapes window works out its place, and
            // shapes over a stencil are the stencil's.
            let on_a_stencil = self.drag_shapes_onto_a_stencil(ui.ctx());
            if !on_a_stencil && self.tile_drag_key().is_none() {
                self.follow_drag_at_the_edge(ui.ctx());
            }
            // The window in front has the whole area, unless the windows stand together (View, Window, Arrange All; `window/drawing_views/tiles.rs`).
            if self.drawings.tiles.is_on() { self.tiled_canvas(ui, t, bounds) } else { self.front_canvas(ui, t, bounds) }
        });
    }

    /// The window in front in `bounds`, with its rulers and all its input.
    pub(crate) fn front_canvas(&mut self, ui: &mut Ui, t: Tokens, bounds: Rect) {
        let Some(page) = self.current_page() else {
            let (rect, resp) = ui.allocate_exact_size(vec2(bounds.width(), bounds.height()), Sense::hover());
            self.ui.page_resize_label = None;
            // i18n: What the drawing area says with no drawing. "File" and "New" are the tab and the command of those names.
            let message = tl!("No drawing open. Choose File, then New.");
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, message));
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, message, theme::font(size::TAB), t.text_dim);
            return;
        };
        let mut settings = self.page_settings_now(page).unwrap_or_default();
        let area = self.drawing_part(bounds);
        self.ui.canvas_rect = Some(area);
        let resizing = page_resize::active(ui.ctx());
        // A view in a fit mode follows the window as it is resized, except during an active paper drag.
        let mut view = match self.ui.views.get(&page).copied() {
            Some(view) if resizing => view,
            _ => self.view_of(page, area, settings.size),
        };
        let response = ui.interact(self.pressed_part(ui, area), ui.scope_id().with("canvas"), Sense::click_and_drag());
        self.note("canvas", area, true);
        if !resizing {
            self.canvas_input(ui, &response, area, &mut view);
            self.ui.touch.canvas_drawn(area, ui.ctx().cumulative_pass_nr());
            self.touch_view(page, area, &mut view);
            self.keyboard_while_resting(ui.ctx());
        }
        // Ctrl+Shift belongs to the magnifier; Ctrl on a paper edge belongs to the page only with the Pointer Tool.
        let magnifying = !resizing && self.magnifier_input(ui, &t, &response, page, area, &mut view);
        let resize = if magnifying { page_resize::Input::default() } else { self.resize_page_input(&response, page, area, settings, &mut view) };
        if resize.committed {
            settings = self.page_settings_now(page).unwrap_or(settings);
        }
        let content = self.scroll_content(page, settings.size);
        let bar_hot = !resizing && self.right_bar_input(ui, bounds, area, content, &mut view);
        self.ui.views.insert(page, view);
        let cx = crate::edit::Cx { area, view, page, settings };
        // A guide is dragged out of a ruler (`edit/drags/guides.rs`), but not in the window of a group, which shows none.
        if self.ui.show_rulers && self.group_on_view(page).is_none() {
            self.ruler_input(ui, bounds, &cx);
        } else {
            self.ui.edit.forget_ruler_drag();
        }
        if !magnifying && !resize.captured {
            self.touch_act(ui.ctx(), &cx);
            self.edit_canvas(ui, &response, &cx);
            // The menu a right click opens: Cut, Copy, Paste (at the click), Duplicate, a Group submenu, Container, Hyperlink..., Add Comment and the rest (`ribbon/spec/canvas_menus.rs`, `CANVAS_MENU`); a click on no shape opens the short `EMPTY_CANVAS_MENU`.
            // Shift+F10 and the Menu key open the same menu, at the shape selected (`edit/keyboard/keyboard_menu.rs`).
            // The mini toolbar of shapes opens with the menu a right click opens and stands beside it (`mini_toolbar.rs`).
            let popup = self.drawing_menu_popup(&response);
            let popup = self.mini_menu_popup(popup);
            let menu_id = popup.get_id();
            let menu = popup.show(|ui| self.canvas_menu_rows(ui));
            // A right click on the open text is the box's: its menu and its strip open as the drawing's do.
            let asked = std::mem::take(&mut self.ui.edit.text_asked);
            let opened = asked || response.secondary_clicked();
            let now = MenuNow { opened, id: menu_id, rect: menu.map(|menu| menu.response.rect), cx };
            self.mini_toolbar(ui.ctx(), &now);
        }
        magnifier::cursor(ui, &response);
        if let Some(cursor) = resize.cursor {
            ui.ctx().set_cursor_icon(cursor);
        }
        let (shown, view, settings) = self.page_shown(area, page, view, settings);
        let view = self.view_on_its_way(ui.ctx(), shown, view);
        self.paint_canvas(ui, &t, Where { bounds, area, page: shown }, &view, &settings);
        self.paint_right_bar(ui, &t, (bounds, area), self.scroll_content(shown, settings.size), &view, bar_hot);
        match resize.preview {
            Some(preview) => self.paint_page_resize(ui, area, &t, preview),
            None => self.ui.page_resize_label = None,
        }
        self.tell_of_the_drawing(ui, &response, page);
    }

    /// What is left of `bounds` for the drawing beside its rulers and the right scroll bar, never less than [`MIN_AREA`] wide and high.
    pub(crate) fn drawing_part(&self, bounds: Rect) -> Rect {
        self.drawing_part_with(bounds, self.ui.show_rulers)
    }

    /// The drawing area of the window in front as a window with or without `rulers` has it: the area as it is, with its rulers' room taken or given back.
    pub(crate) fn drawing_area_with(&self, rulers: bool) -> Option<Rect> {
        let area = self.ui.canvas_rect?;
        let room = |on: bool| if on { grid::RULER_THICKNESS } else { 0.0 };
        Some(Rect::from_min_max(area.min + egui::Vec2::splat(room(rulers) - room(self.ui.show_rulers)), area.max))
    }

    /// [`DiacraftApp::drawing_part`] of a window that shows rulers or does not.
    pub(crate) fn drawing_part_with(&self, bounds: Rect, rulers: bool) -> Rect {
        part_beside(bounds, if rulers { grid::RULER_THICKNESS } else { 0.0 }, self.ui.scroll.thickness())
    }

    /// The part of the drawing `area` that takes the pointer: all but the reach of the handles by which the panels to its left and above it are made larger. Those panels are drawn before the
    /// drawing, so the drawing would take the half of a handle that lies over it. To the right stands the scroll bar, which leaves the panel there its own reach.
    fn pressed_part(&self, ui: &Ui, area: Rect) -> Rect {
        if self.drawings.tiles.is_on() {
            return self.clear_of_the_panels(ui, area);
        }
        if self.ui.show_rulers { area } else { self.clear_of_the_handles(ui, area) }
    }

    /// The part of `rect` that is clear of the handles at its left and its top, by which the panels docked there are made larger. A strip, of the Shapes window that is minimised or of panes
    /// that are folded, has no handle.
    pub(crate) fn clear_of_the_handles(&self, ui: &Ui, rect: Rect) -> Rect {
        let reach = handle_reach(ui);
        let handles = &self.ui.panes.docks.frame.handles;
        let left = handles[Side::Left.index()].map_or(rect.left(), |at| at + reach);
        let top = handles[Side::Top.index()].map_or(rect.top(), |at| at + reach);
        Rect::from_min_max(pos2(rect.left().max(left).min(rect.right()), rect.top().max(top).min(rect.bottom())), rect.max)
    }

    /// The page the drawing area draws, with its view and settings: the page on view, or, while shapes being moved rest over another page's tab, that page (`page_tabs.rs`), which is only
    /// looked at: its edit marks and text editor are not drawn.
    fn page_shown(&self, area: Rect, page: u32, view: View, settings: PageSettings) -> (u32, View, PageSettings) {
        if self.is_moving_shapes(None)
            && let Some(target) = self.ui.tabs.transfer_preview(self.clock.now())
            && let Some(settings) = self.page_settings_now(target)
        {
            return (target, self.view_of(target, area, settings.size), settings);
        }
        (page, view, settings)
    }

    fn canvas_input(&mut self, ui: &Ui, response: &egui::Response, area: Rect, view: &mut View) {
        let middle = response.dragged_by(PointerButton::Middle).then(|| response.drag_delta());
        self.wheel_and_middle_input(ui.ctx(), area, view, middle, response.hovered(), response.id.with("wheel_rest"));
    }

    /// The input that only looks at the drawing: a drag with the middle button moves `view` while the button is down, and while `hovered` the wheel, Ctrl with the wheel and a pinch move and zoom it.
    /// `rest` is the key under which this window keeps what is left of a notch for its next frame.
    pub(crate) fn wheel_and_middle_input(&mut self, ctx: &egui::Context, area: Rect, view: &mut View, middle: Option<Vec2>, hovered: bool, rest: Id) {
        // The top of the zoom's range follows the page and the display: it is worked out each frame, and every control
        // and command holds the zoom to it.
        let size = self.current_page_size();
        view.set_top(size, ctx.pixels_per_point());
        // The primary button draws (`edit`): it selects, moves and joins. The middle button moves the page, and so do the wheel and `view.pan`.
        if let Some(by) = middle {
            view.pan_by(by);
            ctx.set_cursor_icon(CursorIcon::Grabbing);
        }
        if !hovered {
            return;
        }
        let zoom_with_wheel = self.zoom_with_wheel();
        let (scroll, pinched, turns, pointer) = ctx.input(|i| {
            let (turns, scroll) = view::wheel_gestures(i, zoom_with_wheel, area.height());
            (scroll, pinch(i), turns, i.pointer.hover_pos())
        });
        let anchor = pointer.unwrap_or(area.center());
        // Ctrl (Command on a Mac) with the wheel: the next preset a notch, about the pointer. What is left of a notch
        // waits in the window's own memory for the next frame.
        let rest_was = ctx.data(|d| d.get_temp::<f32>(rest)).unwrap_or(0.0);
        let (steps, rest_now) = view::wheel_steps(turns, rest_was);
        ctx.data_mut(|d| d.insert_temp(rest, rest_now));
        for _ in 0..steps.unsigned_abs() {
            view.zoom_about(area, anchor, view::preset_step(view.zoom, steps > 0, view.top));
        }
        // A pinch glides, by its own factor.
        if (pinched - 1.0).abs() > f32::EPSILON {
            view.zoom_about(area, anchor, view.zoom * f64::from(pinched));
        }
        if scroll != egui::Vec2::ZERO {
            view.pan_by(scroll);
        }
    }

    fn paint_canvas(&mut self, ui: &Ui, t: &Tokens, at: Where, view: &View, settings: &PageSettings) {
        let Where { bounds, area, page } = at;
        let painter = ui.painter_at(bounds);
        let in_area = painter.with_clip_rect(area);
        let frame = PageFrame { id: page, rect: view.page_rect(area, settings.size), scale: view.scale() };
        // The window of a group shows no page: its paper fills the area, and nothing of the page but the members is drawn.
        let group = self.group_on_view(page);
        let paper = if group.is_some() { paper_past(frame, area) } else { frame };
        // The paper, then the grid over it, then the drawing over the grid (a project rule: `page_drawing.rs`).
        paint_page_paper(&in_area, t, &paper);
        let mut report = CanvasReport { page: Some(frame.rect), ..CanvasReport::default() };
        if self.ui.show_grid {
            // The snap's grid, at the drawing's scale and the display's scaling (`edit/drags/snapping.rs`), so that what is drawn is what a drag snaps to.
            let [x, y] = self.grid_looks(page, view.scale());
            let lines = grid::GridLines { x, y, ppp: ui.ctx().pixels_per_point() };
            report.grid_lines = grid::paint_grid(&painter, t, view, area, &paper, settings, &lines);
            report.grid = [x, y];
        }
        // The back end's own limit on a texture's side: a picture past it panics in egui, and on the web there is nothing to catch that.
        let max_side = ui.ctx().input(|i| i.max_texture_side) as f32;
        let want = picture::Want { page, page_rect: frame.rect, scale: frame.scale, area, ppp: ui.ctx().pixels_per_point(), max_side };
        self.ui.pictures.show_group(group);
        self.ui.theme_preview.pictures.show_group(group);
        // The parts of a page whose shapes are on their way are drawn before its own picture (`glide.rs`).
        if !self.advance_shapes(ui.ctx(), &want)
            && let Some(failure) = self.update_picture(ui.ctx(), &want)
        {
            self.say_drawing_failed(&failure);
        }
        if self.current_page() == Some(page) {
            // The copy of the shapes that a drag moves goes over the picture of the page (`edit/drags/look.rs`).
            self.update_drag_look(ui.ctx(), &want);
        }
        // A theme or variant under the pointer is shown in place of the page's picture (`theme_preview.rs`); the page's own picture is not touched.
        let previewing = self.update_theme_preview(ui.ctx(), &want);
        let image = if previewing { self.ui.theme_preview.pictures.image(page) } else { self.ui.pictures.image(page) };
        if previewing || !self.paint_shapes_on_their_way(&in_area, t, &frame) {
            paint_page_picture(&in_area, t, image, &frame);
        }
        report.picture = image.map(|i| crate::state::PictureReport { size: i.size, lit: i.lit, rough: i.rough });
        report.preview = previewing && image.is_some();
        // The page breaks over the picture (View, Show, Page Breaks), dashed, where the page passes the printer paper (`features/relayout.rs`).
        if let Some(lines) = self.page_break_lines(page).filter(|_| group.is_none()) {
            report.page_breaks = crate::features::relayout::paint_page_breaks(&in_area, t, view, area, &frame, settings.size, &lines);
        }
        let cx = crate::edit::Cx { area, view: *view, page, settings: *settings };
        // The text edited in place, or just committed, over the picture and under every mark (`edit/typing/text_view.rs`).
        if self.current_page() == Some(page) {
            self.paint_text_editor(&in_area, t, &cx, PageFrame { id: page, rect: frame.rect, scale: frame.scale }, settings);
        }
        // The guides over the picture (they are never in it: the renderer leaves them out), and the editing layer over them.
        self.paint_guides(&in_area, t, &cx);
        if self.current_page() == Some(page) {
            // Shapes moved over a stencil leave no ghost on the page.
            let marks = !(report.preview && self.ui.theme_preview.shows_command()) && !self.ui.glide.holds_marks() && !self.ui.stencils.drops.over;
            self.paint_edit(&in_area, t, &cx, marks);
        }
        // A page that lost everything says so on the page, in words: a small mark in the status bar is not enough.
        let lost = self.ui.pictures.lost(page).map(str::to_owned);
        if let Some(words) = &lost {
            let rect = paint_page_lost(&in_area, t, &frame, words);
            self.note("canvas.lost", rect, true);
        }
        if self.ui.show_rulers {
            grid::paint_rulers(&painter, t, view, bounds, area, &paper, settings);
            self.paint_ruler_marks(&painter, t.accent, view, area);
            report.rulers = true;
        }
        self.ui.report = report;
    }

    /// Takes the pictures the render worker has finished, and asks it for one if the view needs one. → the message of a drawing that
    /// failed, if one did.
    pub(crate) fn update_picture(&mut self, ctx: &egui::Context, want: &picture::Want) -> Option<String> {
        let (views, revision, now) = (&self.ui.drawing_views, self.revision_on_view(), self.clock.now());
        let failure = if views.shows_the_active_document() {
            self.ui.pictures.update(ctx, &self.session, want, now)
        } else {
            let document = self.session.document_in(&views.document_held().to_string());
            document.and_then(|document| self.ui.pictures.update_doc(ctx, document, revision, want, now))
        };
        // A panic the renderer or its worker caught is a panic of this window: `ui.inspect` counts it, so a page that drew blank is never
        // reported as one with no panics.
        self.ui_panics = self.ui_panics.saturating_add(self.ui.pictures.take_panics());
        failure
    }

    /// The view of the page on view as the frame after this one draws it, and the drawing area it is drawn in (the last frame's: only a frame knows a new area).
    /// **The answer of a window command and `ui.inspect` read this, and not what the last frame painted**: a request is answered before the frame
    /// that draws what it changed, so the rectangle the last frame drew (`canvas_report`) is the page as it was before a `view.pan` or `view.zoom` that came in
    /// the same pass. A view in a fit mode follows the area, as `canvas` makes it each frame; a page with no view yet is fitted, as the frame makes it.
    pub fn shown_view(&self) -> Option<(View, Rect)> {
        let page = self.ui.page?;
        let area = self.ui.canvas_rect?;
        let size = self.page_settings_now(page).map_or(page_drawing::DEFAULT_PAGE_INCHES, |s| s.size);
        let view = self.view_of(page, area, size);
        Some((view, area))
    }

    /// Where the page on view is on the screen as the frame after this one draws it, in points: `[left, top, width, height]` (see [`DiacraftApp::shown_view`]).
    pub fn shown_page_rect(&self) -> Option<[f32; 4]> {
        let (view, area) = self.shown_view()?;
        let page = self.ui.page?;
        let size = self.page_settings_now(page).map_or(page_drawing::DEFAULT_PAGE_INCHES, |s| s.size);
        let r = view.page_rect(area, size);
        Some([r.min.x, r.min.y, r.width(), r.height()])
    }

    /// The picture of the page on view, for `ui.inspect`: how many pictures were asked for and came, and the one on the screen.
    pub fn picture_state(&self) -> serde_json::Value {
        let p = &self.ui.pictures;
        serde_json::json!({
            "requested": p.requested,
            "received": p.received,
            "busy": p.busy() || self.drag_look_is_being_made(),
            // Whether a render worker is held: a view that is not shown holds none.
            "worker": p.has_worker(),
            "tookMs": u64::try_from(p.last_took.as_millis()).unwrap_or(u64::MAX),
            "shown": self.ui.report.picture.map(|r| serde_json::json!({"width": r.size[0], "height": r.size[1], "litPixels": r.lit, "rough": r.rough})),
            // The words the page shows when its drawing failed, or null; and what the window has caught since it began (these also count in
            // `panics.ui`).
            "lost": self.ui.page.and_then(|page| p.lost(page)),
            "caughtPanics": {"framesLost": p.frames_lost, "shapesLost": p.shapes_lost},
        })
    }
}

/// How far the handle of a panel beside the drawing reaches over the drawing, in points, with one point to spare.
pub(crate) fn handle_reach(ui: &Ui) -> f32 {
    ui.style().interaction.resize_grab_radius_side + 1.0
}

/// What is left of `bounds` beside rulers `rulers` points thick at its left and its top and a scroll bar `bar` points thick at its right, never less than [`MIN_AREA`] wide and high.
fn part_beside(bounds: Rect, rulers: f32, bar: f32) -> Rect {
    let area = Rect::from_min_max(bounds.min + vec2(rulers, rulers), bounds.max - vec2(bar, 0.0));
    if area.width() < MIN_AREA || area.height() < MIN_AREA { Rect::from_min_size(area.min, vec2(MIN_AREA, MIN_AREA)) } else { area }
}

/// This frame's pinch, as a factor (1 is none): a trackpad's zoom gesture, and two fingers on a touch screen. Ctrl with the wheel is not in it.
fn pinch(i: &egui::InputState) -> f32 {
    let gesture: f32 = i.events.iter().filter_map(|e| if let egui::Event::Zoom(f) = e { Some(*f) } else { None }).product();
    let touch = i.multi_touch().map_or(1.0, |m| m.zoom_delta);
    let factor = gesture * touch;
    if factor.is_finite() && factor > 0.0 { factor } else { 1.0 }
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/ui-egui/src/canvas/kani_proofs.rs"]
mod kani_proofs;
