//! The scroll bars of the drawing window at work: the pair of the window in front with their input, and those of a window behind, painted only.

use std::time::Duration;

use diacraft_i18n::tl;
use egui::{Id, Pos2, Rect, Sense, Ui};

use super::axis::Axis;
use super::bar::{Bar, Dir, Part};
use super::content::Content;
use super::look::paint_bar;
use super::row::Row;
use super::state::Press;
use super::thumb::Thumb;
use crate::app::DiacraftApp;
use crate::canvas::view::View;
use crate::state::drawings::DrawingId;
use crate::window::drawing_views::ViewId;
use crate::window::theme::Tokens;

/// How far one press of an arrow moves the view, in points of the screen.
pub(super) const ARROW_STEP: f64 = 64.0;
/// How long a press is held before it goes on, and how often it then moves.
const REPEAT_AFTER: Duration = Duration::from_millis(400);
const REPEAT_EVERY: Duration = Duration::from_millis(50);
/// A bar that ends this near the window's right edge, in points, or nearer, has no panel beside it.
const AT_THE_EDGE: f32 = 5.0;

/// One bar and what it scrolls.
#[derive(Clone, Copy)]
pub(super) struct Scrolled {
    pub(super) bar: Bar,
    pub(super) window: Window,
    /// The box it goes over, in paper inches.
    pub(super) content: Content,
    /// The drawing area of the window.
    pub(super) area: Rect,
}

/// The window a bar belongs to: the drawing and the view.
pub(super) type Window = (Option<DrawingId>, ViewId);

impl DiacraftApp {
    /// The column at the right of the drawing area `area` that the right bar takes, in a window whose body ends at `bounds`.
    pub(crate) fn right_bar_column(bounds: Rect, area: Rect) -> Rect {
        Rect::from_min_max(Pos2::new(area.right(), area.top()), Pos2::new(bounds.right(), area.bottom()))
    }

    /// The window the fields hold.
    fn front_window(&self) -> Window {
        (self.drawings.front(), self.ui.drawing_views.active())
    }

    /// The window whose state is in the fields: the one in front, or one lent to them to be painted.
    fn window_held(&self) -> Window {
        (self.drawings.held(), self.ui.drawing_views.held())
    }

    /// The right bar of the window in front in the column of `bounds` beside `area`: its input, which moves `view`. → whether the pointer is over or holds it, for the painting.
    pub(crate) fn right_bar_input(&mut self, ui: &mut Ui, bounds: Rect, area: Rect, content: Content, view: &mut View) -> bool {
        let bar = Bar { dir: Dir::Down, rect: Self::right_bar_column(bounds, area) };
        let scrolled = Scrolled { bar, window: self.front_window(), content, area };
        self.bar_input(ui, &scrolled, view, "canvas.scroll.y")
    }

    /// The right bar of a window, painted over `view`: `hot` while the pointer is over the one in front or holds it.
    pub(crate) fn paint_right_bar(&mut self, ui: &Ui, t: &Tokens, at: (Rect, Rect), content: Content, view: &View, hot: bool) {
        let (bounds, area) = at;
        let column = Self::right_bar_column(bounds, area);
        if !column.is_positive() {
            return;
        }
        // The ruler's strip above the column is filled with the ruler's colour, so that the corner reads as part of the frame.
        ui.painter().rect_filled(Rect::from_min_max(Pos2::new(column.left(), bounds.top()), column.right_top()), 0.0, t.ruler_fill);
        let axis = scroll_axis(content, view, area, Dir::Down);
        paint_bar(ui.painter(), t, &Bar { dir: Dir::Down, rect: column }, &axis, hot, self.ui.scroll.thumb_inset());
    }

    /// The lower bar of the window in front at the right end of its row of page tabs, the whole of `ui`, after a divider: its input, which moves the view of the page on view, and its painting.
    /// → what of the row is the tabs'.
    pub(crate) fn lower_bar_in_row(&mut self, ui: &mut Ui, t: &Tokens) -> Rect {
        let parts = Row::split(ui.max_rect(), self.ui.scroll.lower_thickness());
        let Some((rect, area, page, size)) = self.lower_bar_of(parts) else { return parts.tabs };
        let (mut view, content) = (self.view_of(page, area, size), self.scroll_content(page, size));
        let before = view;
        let scrolled = Scrolled { bar: Bar { dir: Dir::Across, rect }, window: self.front_window(), content, area };
        let hot = self.bar_input(ui, &scrolled, &mut view, "canvas.scroll.x");
        if view != before {
            self.ui.views.insert(page, view);
        }
        self.paint_lower_bar(ui, t, &scrolled, parts.divider, &view, hot);
        parts.tabs
    }

    /// The lower bar of a window behind, painted only, whose parts take the pointer under the names they have in front, so that a press on one is that window's when it comes to the
    /// front. → what of the row is the tabs'.
    pub(crate) fn lower_bar_in_row_behind(&mut self, ui: &mut Ui, t: &Tokens) -> Rect {
        let parts = Row::split(ui.max_rect(), self.ui.scroll.lower_thickness());
        let Some((rect, area, page, size)) = self.lower_bar_of(parts) else { return parts.tabs };
        let (view, content) = (self.view_of(page, area, size), self.scroll_content(page, size));
        let scrolled = Scrolled { bar: Bar { dir: Dir::Across, rect }, window: self.window_held(), content, area };
        self.take_presses_of(ui, scrolled.window, scrolled.bar);
        self.paint_lower_bar(ui, t, &scrolled, parts.divider, &view, false);
        parts.tabs
    }

    /// What the lower bar of the window in the fields scrolls: its place in the row, the drawing area, the page on view and its size. `None` when the row has no bar or nothing to scroll.
    fn lower_bar_of(&self, row: Row) -> Option<(Rect, Rect, u32, (f64, f64))> {
        let (rect, area, page) = (row.bar?, self.ui.canvas_rect?, self.page_on_view()?);
        Some((rect, area, page, self.page_settings_now(page)?.size))
    }

    fn paint_lower_bar(&mut self, ui: &Ui, t: &Tokens, scrolled: &Scrolled, divider: Option<f32>, view: &View, hot: bool) {
        if let Some(x) = divider {
            ui.painter().vline(x, scrolled.bar.rect.y_range(), egui::Stroke::new(1.0, t.separator));
        }
        let axis = scroll_axis(scrolled.content, view, scrolled.area, Dir::Across);
        paint_bar(ui.painter(), t, &scrolled.bar, &axis, hot, self.ui.scroll.thumb_inset());
    }

    /// The right bar of a window behind takes the pointer where the one in front does and under the same names, so that a press on it is that window's when it comes to the front.
    pub(crate) fn take_bar_presses_behind(&self, ui: &Ui, window: Window, bounds: Rect, area: Rect) {
        self.take_presses_of(ui, window, Bar { dir: Dir::Down, rect: Self::right_bar_column(bounds, area) });
    }

    fn take_presses_of(&self, ui: &Ui, window: Window, bar: Bar) {
        for part in [Part::Less, Part::Track, Part::More] {
            let rect = self.clear_of_the_panels(ui, bar.part(part));
            if rect.is_positive() {
                ui.interact(rect, part_id(window, bar.dir, part), Sense::CLICK | Sense::DRAG);
            }
        }
    }

    /// The input of one bar, which moves `view`, and its elements, named after `name`. → whether the pointer is over it or holds it.
    fn bar_input(&mut self, ui: &mut Ui, scrolled: &Scrolled, view: &mut View, name: &str) -> bool {
        let mut hot = false;
        let axis = scroll_axis(scrolled.content, view, scrolled.area, scrolled.bar.dir);
        for (part, suffix) in [(Part::Less, ".less"), (Part::Track, ""), (Part::More, ".more")] {
            let rect = self.bar_reach(ui, scrolled.bar.rect, scrolled.bar.part(part));
            if !rect.is_positive() {
                continue;
            }
            let response = ui.interact(rect, part_id(scrolled.window, scrolled.bar.dir, part), Sense::CLICK | Sense::DRAG);
            describe(ui, &response, scrolled.bar.dir, part, &axis);
            self.note(format!("{name}{suffix}"), rect, true);
            hot |= response.hovered() || response.is_pointer_button_down_on();
            self.act_on_part(ui, scrolled, part, &response, view);
        }
        let thumb = Thumb::of(&axis, scrolled.bar.track_length());
        self.note(format!("{name}.thumb"), scrolled.bar.thumb_face(&thumb, self.ui.scroll.thumb_inset()), true);
        hot
    }

    /// What of the part `rect` of the bar `bar` takes the pointer: all but the reach of the handle of a panel that stands beside the window, where the part ends at the bar's right end.
    fn bar_reach(&self, ui: &Ui, bar: Rect, rect: Rect) -> Rect {
        if self.drawings.tiles.is_on() {
            return self.clear_of_the_panels(ui, rect);
        }
        let beside_a_panel = bar.right() + AT_THE_EDGE < ui.ctx().content_rect().right();
        if !beside_a_panel || rect.right() + 0.5 < bar.right() {
            return rect;
        }
        Rect::from_min_max(rect.min, Pos2::new(rect.right() - crate::canvas::handle_reach(ui), rect.bottom()))
    }

    /// What a press on `part` does: an arrow moves the view by 64 points, a press beside the thumb by one view, and the thumb is dragged. A press that is held goes on.
    fn act_on_part(&mut self, ui: &Ui, scrolled: &Scrolled, part: Part, response: &egui::Response, view: &mut View) {
        let window = (scrolled.window.0, scrolled.window.1, scrolled.bar.dir);
        let held = self.ui.scroll.press.filter(|press| press.window == window && press.part == part);
        let now = self.clock.now();
        let pointer = response.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.latest_pos()));
        if response.is_pointer_button_down_on() {
            // A press whose release this bar never saw, because it was not drawn then, is over.
            match held.filter(|_| !ui.input(|i| i.pointer.primary_pressed())) {
                None => self.begin_press(ui, scrolled, part, pointer, view),
                Some(press) if press.grab.is_some() => self.drag_thumb(scrolled, press, pointer, view),
                Some(press) if now.saturating_sub(press.since) >= REPEAT_AFTER && now.saturating_sub(press.last) >= REPEAT_EVERY => {
                    self.ui.scroll.press = Some(Press { last: now, ..press });
                    self.press_step(scrolled, part, pointer, view);
                }
                Some(_) => {}
            }
            ui.ctx().request_repaint_after(REPEAT_EVERY);
            return;
        }
        // A press and its release in one frame, and an arrow pressed by a screen reader.
        if response.clicked() && held.is_none() {
            self.press_step(scrolled, part, pointer, view);
        }
        if held.is_some() {
            self.ui.scroll.press = None;
        }
    }

    /// The first frame of a press: it takes the thumb, or moves the view once.
    fn begin_press(&mut self, ui: &Ui, scrolled: &Scrolled, part: Part, pointer: Option<Pos2>, view: &mut View) {
        let axis = scroll_axis(scrolled.content, view, scrolled.area, scrolled.bar.dir);
        let thumb = Thumb::of(&axis, scrolled.bar.track_length());
        let on_thumb = pointer.map(|p| scrolled.bar.along(p) - thumb.at).filter(|at| part == Part::Track && (0.0..=thumb.length).contains(at));
        let now = self.clock.now();
        let window = (scrolled.window.0, scrolled.window.1, scrolled.bar.dir);
        self.ui.scroll.press = Some(Press { window, part, since: now, last: now, grab: on_thumb, axis });
        if on_thumb.is_none() {
            self.press_step(scrolled, part, pointer, view);
        }
        ui.ctx().request_repaint();
    }

    /// One step of a press on `part`: an arrow by 64 points, the track by one view toward the pointer, until the thumb is under it.
    fn press_step(&mut self, scrolled: &Scrolled, part: Part, pointer: Option<Pos2>, view: &mut View) {
        let axis = scroll_axis(scrolled.content, view, scrolled.area, scrolled.bar.dir);
        let arrow = ARROW_STEP / view.scale();
        let by = match part {
            Part::Less => -arrow,
            Part::More => arrow,
            Part::Track => {
                let thumb = Thumb::of(&axis, scrolled.bar.track_length());
                match pointer.map(|p| scrolled.bar.along(p)) {
                    Some(at) if at < thumb.at => -axis.view_length,
                    Some(at) if at > thumb.at + thumb.length => axis.view_length,
                    _ => 0.0,
                }
            }
        };
        scroll_by(view, scrolled.bar.dir, axis.step(by));
    }

    /// The thumb held at `press.grab` follows the pointer. The range is the one it was taken in, so that the thumb stays under the pointer.
    fn drag_thumb(&mut self, scrolled: &Scrolled, press: Press, pointer: Option<Pos2>, view: &mut View) {
        let (Some(at), Some(grab)) = (pointer, press.grab) else { return };
        let thumb = Thumb::of(&press.axis, scrolled.bar.track_length());
        let start = press.axis.start_at(thumb.fraction_at(scrolled.bar.along(at) - grab));
        let now = scroll_axis(scrolled.content, view, scrolled.area, scrolled.bar.dir).view_start;
        scroll_by(view, scrolled.bar.dir, start - now);
    }
}

/// The range and the place of `view` in the drawing area `area` along `dir`. The range is `content` with its room, and the view where it lies farther.
pub(super) fn scroll_axis(content: Content, view: &View, area: Rect, dir: Dir) -> Axis {
    let ((left, bottom), (right, top)) = view.visible(area);
    let (low, size) = (content.corner, content.size);
    match dir {
        Dir::Across => Axis::of((left, right - left), (low.0, low.0 + size.0), size.0),
        // Downwards grows with the screen, so the page's y is turned about.
        Dir::Down => Axis::of((-top, top - bottom), (-(low.1 + size.1), -low.1), size.1 * 0.75),
    }
}

/// Moves the view by `inches` to the right or downwards. A move of nothing leaves a fitted view fitted, and a move down keeps Page Width.
pub(super) fn scroll_by(view: &mut View, dir: Dir, inches: f64) {
    if inches == 0.0 || !inches.is_finite() {
        return;
    }
    let (x, y) = view.center;
    match dir {
        Dir::Across => view.center_on((x + inches, y)),
        Dir::Down => view.center_on((x, y - inches)),
    }
}

/// The name of a part of a bar of a window.
fn part_id(window: Window, dir: Dir, part: Part) -> Id {
    Id::unique(("scroll", window.0.map(|drawing| drawing.0), window.1, dir, part))
}

/// What a screen reader is told of a part: the arrows are buttons, and the track is a scroll bar with its place as a share from 0 to 100.
fn describe(ui: &Ui, response: &egui::Response, dir: Dir, part: Part, axis: &Axis) {
    let label = match (dir, part) {
        // i18n: A screen reader's name of the arrow at the left end of the lower scroll bar.
        (Dir::Across, Part::Less) => tl!("Scroll the drawing left"),
        // i18n: A screen reader's name of the arrow at the right end of the lower scroll bar.
        (Dir::Across, Part::More) => tl!("Scroll the drawing right"),
        // i18n: A screen reader's name of the arrow at the top of the right scroll bar.
        (Dir::Down, Part::Less) => tl!("Scroll the drawing up"),
        // i18n: A screen reader's name of the arrow at the bottom of the right scroll bar.
        (Dir::Down, Part::More) => tl!("Scroll the drawing down"),
        // i18n: A screen reader's name of the lower scroll bar.
        (Dir::Across, Part::Track) => tl!("Horizontal scroll bar"),
        // i18n: A screen reader's name of the scroll bar at the right of the drawing.
        (Dir::Down, Part::Track) => tl!("Vertical scroll bar"),
    };
    if part == Part::Track {
        let percent = (axis.fraction() * 100.0).round();
        response.widget_info(|| egui::WidgetInfo::slider(true, percent, label));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(egui::Role::ScrollBar);
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(100.0);
        });
    } else {
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    }
}
