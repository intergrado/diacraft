//! The row of tabs along the top of the drawing area, one for each window of each open drawing.
//!
//! It stands in the look of the page tabs at the bottom, 28 points high, or taller once a finger has touched the window, and shows from two tabs on. The windows of one
//! drawing stand together, in the order of the row. A tab shows the star of its drawing's unsaved changes, its name, the folder that tells it from another drawing of
//! that name and the number of its window; a name too long for the tab is cut before the folder and the number. The tabs narrow as more open, then the row scrolls, with
//! the All tabs button at its right end (`all_tabs.rs`), and the tab of the window in front is brought into view when that window changes. A press on a tab shows its
//! window (`window.showView`), and a press on its cross or of the middle button on it closes it, and the drawing with its last window (`state/drawings/close.rs`). A
//! drag moves the drawing along the row (`tab_drag.rs`), a right click opens the tab's menu (`tab_menu.rs`), and a tab that has the keyboard takes its keys
//! (`tab_keys.rs`).

use diacraft_i18n::{filled, tl};
use egui::{
    Align2, CornerRadius, EventFilter, FontId, Frame, Id, PointerButton, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use super::ViewId;
use super::names;
use super::tab_drag::Places;
use crate::app::DiacraftApp;
use crate::canvas::touch::REACH;
use crate::help::ScreenTips as _;
use crate::state::drawings::{ALL_TABS, Tab, WindowName, fit_row, tabs_room};
use crate::window::page_tabs::ROW_H;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, text_width};

/// The room between two tabs, and before the first.
const GAP: f32 = 2.0;
const MARGIN: f32 = 8.0;

/// The room before a tab's name, which holds one small mark (none is drawn yet), and the width of the square the cross is pressed in.
const NAME_PAD: f32 = 13.0;
const CROSS_W: f32 = 28.0;

/// The room above a tab in the row.
const TAB_TOP: f32 = 3.0;

/// How far across and high what a finger presses is, once one has touched the window.
const FINGER: f32 = REACH * 2.0;

/// A tab, with what it shows and says.
struct TabButton {
    tab: Tab,
    /// The whole name with the star, for assistive technology.
    title: String,
    /// The whole name without the star, for the cross.
    name: String,
    /// The full path of the drawing's file, or its name when it has none.
    tip: String,
    /// The name as the tab shows it, cut to the room.
    shown: String,
    width: f32,
}

/// How a tab looks this frame.
struct Look {
    active: bool,
    hovered: bool,
    /// Its drawing follows the pointer.
    lifted: bool,
    /// It has the keyboard.
    focused: bool,
}

/// What the row's strip of tabs is drawn with.
struct Strip<'a> {
    /// The whole row.
    row: Rect,
    /// The part of the row the tabs scroll in.
    view: Rect,
    tabs: &'a [TabButton],
    /// The width of the cross.
    cross: f32,
    scrolls: bool,
}

impl DiacraftApp {
    /// Draws the row of tabs above the drawing area, when there are two windows or more. The panel takes its room from what is left for the drawing area, which is drawn
    /// after it.
    pub(crate) fn view_tabs(&mut self, ui: &mut Ui, t: Tokens) {
        self.drawings.set_row_rect(None);
        let windows = self.window_names();
        if windows.len() < 2 {
            self.drawings.tab_drag = None;
            return;
        }
        let finger = ui.input(|i| i.has_touch_screen());
        let height = if finger { FINGER + TAB_TOP } else { ROW_H };
        let frame = Frame::new().fill(t.top_bar_fill);
        let panel = egui::Panel::top("view_tabs").exact_size(height).show_separator_line(false).frame(frame).show(ui, |ui| {
            let cross = if finger { FINGER } else { CROSS_W };
            self.view_tab_row(ui, &t, windows, cross);
        });
        let rect = panel.response.rect;
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, t.separator));
        self.drawings.set_row_rect(Some(rect));
    }

    /// The tabs and, where the row scrolls, the All tabs button at its right end.
    fn view_tab_row(&mut self, ui: &mut Ui, t: &Tokens, windows: Vec<WindowName>, cross: f32) {
        let row = ui.max_rect();
        let area = Rect::from_min_max(pos2(row.left() + MARGIN, row.top()), pos2((row.right() - MARGIN).max(row.left() + MARGIN), row.bottom()));
        let room = area.width() - GAP * windows.len().saturating_sub(1) as f32;
        let (tabs, scrolls) = tab_buttons(ui, &theme::font(size::BAR), windows, room, cross);
        // The button is as wide as a cross; `tabs_room` takes the room of its narrowest.
        let width = if scrolls { tabs_room(area.width() - (cross - ALL_TABS), true) } else { area.width() };
        let view = Rect::from_min_size(area.min, vec2(width, area.height()));
        let mut child = ui.new_child(UiBuilder::new().max_rect(view));
        child.set_clip_rect(view);
        self.view_tab_strip(&mut child, t, &Strip { row, view, tabs: &tabs, cross, scrolls });
        if scrolls {
            let button = Rect::from_min_max(pos2(view.right(), area.top() + 2.0), pos2(area.right(), area.bottom() - 2.0));
            self.all_tabs_button(ui, t, button);
        }
    }

    fn view_tab_strip(&mut self, ui: &mut Ui, t: &Tokens, strip: &Strip<'_>) {
        let font = theme::font(size::BAR);
        let active = self.ui.drawing_views.active();
        let total = strip.tabs.iter().map(|tab| tab.width + GAP).sum::<f32>();
        egui::ScrollArea::horizontal()
            .id_salt("view_tab_scroll")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (space, _) = ui.allocate_exact_size(vec2(total.max(strip.view.width()), strip.view.height()), Sense::hover());
                let mut x = space.left();
                let mut places = Vec::with_capacity(strip.tabs.len());
                for tab in strip.tabs {
                    let tab_rect = Rect::from_min_size(pos2(x, space.top() + TAB_TOP), vec2(tab.width, space.height() - TAB_TOP));
                    x += tab.width + GAP;
                    places.push((tab.tab, tab_rect));
                    self.view_tab(ui, t, &font, tab, tab_rect, (tab.tab.view == active, strip.cross));
                }
                self.follow_tab_drag(ui, t, &Places { row: strip.row, view: strip.view, tabs: &places, scrolls: strip.scrolls });
            });
    }

    /// One tab and its cross.
    fn view_tab(&mut self, ui: &mut Ui, t: &Tokens, font: &FontId, tab: &TabButton, rect: Rect, (active, cross_w): (bool, f32)) {
        let cross = Rect::from_min_max(pos2(rect.right() - cross_w, rect.top()), rect.max);
        let body = Rect::from_min_max(rect.min, pos2(cross.left(), rect.bottom()));
        let id = tab.tab.view;
        let resp = ui.interact(body, tab_id(id), Sense::click_and_drag());
        resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, active, &tab.title));
        let close = ui.interact(cross, Id::unique(("view_tab_close", id)), Sense::click());
        // i18n: The name of the cross of a tab for a screen reader. {name}: the name of the drawing's window.
        let close_name = filled(tl!("Close {name}"), &[("name", &tab.name)]);
        widgets::name_button(&close, true, &close_name);
        self.note(format!("view-tab.{id}"), body, true);
        self.note(format!("view-tab.{id}.close"), cross, true);
        let lifted = self.drawings.tab_drag.as_ref().is_some_and(|drag| drag.lifts(tab.tab.drawing));
        let look = Look { active, hovered: resp.hovered() || close.hovered(), lifted, focused: resp.has_focus() };
        paint_tab(ui, t, rect, (&tab.shown, font), cross_w, &look);
        paint_cross(ui, t, cross, close.hovered());
        if look.focused {
            ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, EventFilter { horizontal_arrows: true, ..EventFilter::default() }));
        }
        // Brought into view once, when the window in front changes: a scroll asked for every frame can ask for what a narrow row can never give.
        if (active && self.drawings.scroll_to(id)) || resp.gained_focus() {
            ui.scroll_to_rect(rect, None);
        }
        self.tab_pointer(&resp, tab.tab);
        let resp = resp.screen_tip(tab.tip.clone());
        // The close keys close the tab in front, so its cross alone tells the key of the browser version, or who has it.
        let cross_tip = if active { self.tip_with_key(ui.ctx(), &close_name, true, "app.closeWindow") } else { close_name };
        let close = close.screen_tip(cross_tip);
        if close.clicked() || close.middle_clicked() || resp.middle_clicked() {
            self.close_window_of_person(ui.ctx(), id);
        } else if resp.clicked() {
            self.show_view_of_row(id);
        }
    }

    /// What the pointer does on a tab but for a click: a drag, a long press and the menu.
    fn tab_pointer(&mut self, resp: &Response, tab: Tab) {
        if resp.drag_started_by(PointerButton::Primary) {
            let finger = resp.ctx.input(|i| i.any_touches());
            self.begin_tab_drag(&resp.ctx, tab, finger);
        }
        if resp.long_touched() {
            self.hold_tab(&resp.ctx, tab);
        }
        self.tab_menu(resp, tab);
    }
}

/// The id of the tab of the window `view`, which the keys of the row name.
pub(super) fn tab_id(view: ViewId) -> Id {
    Id::unique(("view_tab", view))
}

/// The tabs of the windows, each as wide as its name wants, narrowed where the row of `room` points is full, and its name cut to that width. → them, and whether the
/// row scrolls.
fn tab_buttons(ui: &Ui, font: &FontId, windows: Vec<WindowName>, room: f32, cross: f32) -> (Vec<TabButton>, bool) {
    let titles: Vec<(String, WindowName)> = windows.into_iter().map(|w| (format!("{}{}", if w.unsaved { "*" } else { "" }, w.name), w)).collect();
    let natural: Vec<f32> = titles.iter().map(|(starred, w)| text_width(ui, &format!("{starred}{}", w.suffix), font) + NAME_PAD + cross).collect();
    let fit = fit_row(&natural, room);
    let tabs = titles
        .into_iter()
        .zip(fit.widths)
        .map(|((starred, w), width)| {
            let shown = names::fit(&starred, &w.suffix, width - NAME_PAD - cross, |text| text_width(ui, text, font));
            let tip = w.path.unwrap_or_else(|| w.name.clone());
            TabButton { tab: w.tab, title: format!("{starred}{}", w.suffix), name: format!("{}{}", w.name, w.suffix), tip, shown, width }
        })
        .collect();
    (tabs, fit.scrolls)
}

/// A tab's fill and name: the tab in front has the ribbon's fill and its normal text, the others the dim text and a tint under the pointer. A tab that follows the
/// pointer and one that has the keyboard have the accent.
fn paint_tab(ui: &Ui, t: &Tokens, rect: Rect, (text, font): (&str, &FontId), cross: f32, look: &Look) {
    let painter = ui.painter();
    let round = CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 };
    if look.lifted {
        painter.rect_filled(rect, round, t.accent_soft);
        painter.rect_stroke(rect, round, Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
    } else if look.active {
        painter.rect_filled(rect, round, t.ribbon_fill);
        painter.rect_stroke(rect, round, Stroke::new(1.0, t.ribbon_border), egui::StrokeKind::Inside);
    } else if look.hovered {
        painter.rect_filled(rect, round, t.top_bar_hover);
    }
    if look.focused {
        painter.rect_stroke(rect, round, Stroke::new(1.5, t.accent), egui::StrokeKind::Inside);
    }
    let clip = painter.with_clip_rect(Rect::from_min_max(rect.min, pos2(rect.right() - cross, rect.bottom())));
    let colour = if look.active { t.text } else { t.text_dim };
    clip.text(pos2(rect.left() + NAME_PAD, rect.center().y), Align2::LEFT_CENTER, text, font.clone(), colour);
}

/// The cross of a tab, with a tint behind it under the pointer.
fn paint_cross(ui: &Ui, t: &Tokens, rect: Rect, hovered: bool) {
    let c = rect.center();
    let painter = ui.painter();
    if hovered {
        painter.rect_filled(Rect::from_center_size(c, vec2(18.0, 18.0)), 3.0, t.hover);
    }
    let stroke = Stroke::new(1.25, t.text_dim);
    painter.line_segment([c + vec2(-3.5, -3.5), c + vec2(3.5, 3.5)], stroke);
    painter.line_segment([c + vec2(-3.5, 3.5), c + vec2(3.5, -3.5)], stroke);
}
