//! The grid of the External Data window: a line for each row of the data set
//! in front, in the order it is arranged in (`sort.rs`), and a column for each column that shows. Nothing in it can be edited.
//!
//! A heading's right edge is dragged to size its column, and letting go sends the width by `data.columns`, as Column Settings does.
//! Which rows are selected is the window's, one selection a tab and no command. Who has the keyboard, and what its keys do, are `grid_keys.rs`.
//! A drag of a line starts `drag.rs`. Only the lines in view are drawn, and the work for all the rows (their order, how many shapes
//! each is linked to) is done once for a drawing and its arrangement (`Work`).

pub(crate) mod selection;

use selection::Selection;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_engine::doc::data_sets::{Column, DataSet, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH, Row};
use diacraft_i18n::{tl, tn};
use egui::{Color32, CursorIcon, Id, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2};
use serde_json::json;

use super::{HEADINGS_H, LINE_H, SHOWN_CHARS, drag, elided, sort};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::help::tips::TipThing;
use crate::window::icons::{self, Base, Icon};
use crate::window::theme::Tokens;

/// The room between a cell's edge and its text.
const CELL_PAD: f32 = 6.0;
/// The width of the first column, which holds the link icon, and the side of the icon.
pub(super) const LINK_W: f32 = 24.0;
const LINK_ICON: f32 = 14.0;
/// The most characters of a value a tooltip shows.
const TIP_CHARS: usize = 2_048;
/// How far each side of a heading's right edge a drag takes hold of it.
const EDGE_GRAB: f32 = 4.0;

/// A heading's right edge being dragged: the data set, the column's place among a row's values, the width it had when the drag began and the width it has now.
#[derive(Clone, Copy)]
struct Resize {
    set: u32,
    at: usize,
    from: f32,
    to: f32,
}

/// What a press on a line, or a key, asks of the selection.
#[derive(Clone, Copy)]
pub(super) enum Press {
    Only,
    Toggle,
    /// With `add`, the run joins what is selected (Ctrl and Shift).
    Run {
        add: bool,
    },
    /// Shift with a key: a run to the row, which becomes the focus row. It begins at `from`, the current row, where there is nothing to run from.
    Extend {
        from: u32,
        add: bool,
    },
    /// Ctrl with a key: the row is the focus row and the selection stays.
    Stay,
    Context,
    /// A drag of the line began.
    Drag,
}

/// A column that shows: its place among a row's values, and its width in points.
pub(super) struct Shown<'a> {
    at: usize,
    column: &'a Column,
    pub(super) width: f32,
}

/// How the lines of a grid are laid out: the columns that show, and the width of a line.
struct Layout<'a> {
    columns: Vec<Shown<'a>>,
    width: f32,
}

/// How a line stands in the selection and the keyboard.
#[derive(Clone, Copy)]
struct Marks {
    selected: bool,
    focus: bool,
    current: bool,
    /// Whether the grid has the keyboard.
    held: bool,
    /// Whether a finger is down, which the line leaves its drag to the list for.
    finger: bool,
}

/// What takes work for all the rows of a data set.
pub(super) struct Work {
    of: WorkOf,
    /// The places of the rows in the data set, as the lines show them.
    lines: Vec<usize>,
    /// The ids of those rows, in the same order.
    pub(super) ids: Vec<u32>,
    /// How many shapes each linked row has.
    links: HashMap<u32, usize>,
}

/// A row to bring into view, when the grid next draws its data set: in the middle of the view, or with `least` by no more scrolling than it takes.
#[derive(Clone, Copy)]
pub(super) struct ScrollTo {
    pub(super) set: u32,
    pub(super) row: u32,
    pub(super) least: bool,
}

/// What the lines showed when they were last drawn: the data set, where they were scrolled to, their view on the screen and the size of them all.
#[derive(Clone, Copy)]
pub(super) struct Scrolled {
    pub(super) set: u32,
    pub(super) offset: Vec2,
    pub(super) view: Rect,
    pub(super) content: Vec2,
}

/// What the window keeps of the grid.
#[derive(Default)]
pub(crate) struct GridState {
    /// The rows selected, by data set.
    selected: HashMap<u32, Selection>,
    pub(super) scroll_to: Option<ScrollTo>,
    /// Where a key asked the columns of a data set to be scrolled to.
    pub(super) across: Option<(u32, f32)>,
    pub(super) scrolled: Option<Scrolled>,
    /// Whether the grid has the keyboard: a press gave it, or Tab brought it there.
    pub(super) keys: bool,
    /// Whether the keyboard was given back, until egui's focus has been taken off the grid.
    pub(super) release: bool,
    /// Where the grid was drawn in this frame, until the end of the frame takes it.
    pub(super) area: Option<Rect>,
    /// Whether the grid was drawn in the last frame: it has no keyboard while it is not on the screen.
    pub(super) drawn: bool,
    /// The widget of the current row, as this frame drew it, for what a screen reader is told.
    pub(super) current_line: Option<Id>,
    work: Option<Arc<Work>>,
    /// A heading's edge in hand.
    resizing: Option<Resize>,
}

/// What a work for all the rows was done for: the drawing, its revision, the data set, and the column the rows are arranged by with the way they run. `data.view` moves no
/// revision, so the sort is part of it.
type WorkOf = (u64, u64, u32, Option<(Arc<str>, bool)>);

impl GridState {
    /// The rows selected on the tab of data set `set`, in the order of their ids, and the focus row.
    pub(super) fn selection_of(&self, set: u32) -> (Vec<u32>, Option<u32>) {
        self.selected.get(&set).map_or_else(Default::default, |s| (s.rows.iter().copied().collect(), s.focus))
    }

    /// The focus row of the tab of data set `set`.
    pub(super) fn focus_of(&self, set: u32) -> Option<u32> {
        self.selected.get(&set).and_then(|s| s.focus)
    }

    /// Selects `row` alone on the tab of data set `set`, and asks for it to be brought into view.
    pub(super) fn go_to(&mut self, set: u32, row: u32) {
        self.selected.entry(set).or_default().only(row);
        self.scroll_to = Some(ScrollTo { set, row, least: false });
    }

    /// Selects exactly the rows `rows` on the tab of data set `set`. The focus row stays when it is one of them, else the first of them is.
    pub(super) fn select_rows(&mut self, set: u32, rows: &[u32]) {
        self.selected.entry(set).or_default().take(rows);
    }

    /// Takes the selection of the tab of data set `set` away.
    pub(super) fn clear_selection(&mut self, set: u32) {
        self.selected.remove(&set);
    }

    /// A press elsewhere, or a drop of rows on the drawing, gives the keyboard back to the drawing.
    pub(super) fn give_back_keys(&mut self) {
        self.keys = false;
        self.release = true;
    }

    /// Drops what belongs to the data sets of a drawing that has been replaced.
    pub(super) fn forget_drawing(&mut self) {
        self.selected.clear();
        self.scroll_to = None;
        self.across = None;
        self.scrolled = None;
        self.work = None;
        self.resizing = None;
    }
}

impl DiacraftApp {
    /// The order and the links of the rows of `set`, worked out again when the drawing or the way the rows are arranged has changed. The selection of the set is
    /// brought in line with the rows that are there then.
    pub(super) fn external_data_work(&mut self, set: &DataSet) -> Arc<Work> {
        let by = self.session.document().and_then(|doc| doc.data_sets.sort_of(set.id())).cloned();
        let of: WorkOf = (self.ui.generation, self.session.revision(), set.id(), by.as_ref().map(|s| (Arc::clone(&s.column), s.ascending)));
        if let Some(work) = self.ui.external_data.grid.work.as_ref().filter(|w| w.of == of) {
            return Arc::clone(work);
        }
        crate::work::count(|w| w.grid_works += 1);
        let links = set.shapes_by_row().into_iter().map(|(row, shapes)| (row, shapes.len())).collect();
        let lines = sort::order_of(set, by.as_ref());
        let ids: Vec<u32> = lines.iter().filter_map(|&at| set.rows().get(at).map(|r| r.id)).collect();
        if let Some(selection) = self.ui.external_data.grid.selected.get_mut(&set.id()) {
            selection.keep(&ids);
        }
        let work = Arc::new(Work { of, lines, ids, links });
        self.ui.external_data.grid.work = Some(Arc::clone(&work));
        work
    }

    /// The headings and the lines of `set` in `area`. → whether it drew them.
    pub(super) fn external_data_grid(&mut self, ui: &mut Ui, t: &Tokens, area: Rect, set: &DataSet) -> bool {
        // The menu of the right dock's pane can move the window below the drawing, which is drawn later in the same frame. The grid has one id in both docks, so it
        // is drawn once a frame, and the new dock shows it in the next one.
        if self.ui.external_data.grid.area.is_some() {
            ui.ctx().request_repaint();
            return false;
        }
        self.ui.external_data.grid.area = Some(area);
        let mut columns = shown_columns(set);
        // A column whose edge is in hand is as wide as the hand has it.
        if let Some(resize) = self.ui.external_data.grid.resizing.filter(|r| r.set == set.id()) {
            columns.iter_mut().filter(|c| c.at == resize.at).for_each(|c| c.width = resize.to);
        }
        let width = LINK_W + columns.iter().map(|c| c.width).sum::<f32>();
        let layout = Layout { columns, width };
        let work = self.external_data_work(set);
        let headings = Rect::from_min_size(area.min, vec2(area.width(), HEADINGS_H.min(area.height())));
        let list = Rect::from_min_max(pos2(area.left(), headings.bottom()), area.max);
        // The grid has an id of its own, whichever dock holds it, so that moving the window keeps where it is scrolled to.
        let mut inner = ui.new_child(UiBuilder::new().scope_id(Id::unique("external_data_grid")).max_rect(list));
        inner.set_clip_rect(list);
        inner.spacing_mut().item_spacing = Vec2::ZERO;
        let scroll = self.external_data_scroll_area(set, &work, list.height());
        // A data set with no column that shows has an empty grid.
        let count = if layout.columns.is_empty() { 0 } else { work.lines.len() };
        let mut selection = self.ui.external_data.grid.selected.remove(&set.id()).unwrap_or_default();
        place_focus(&mut selection, &work);
        let held = self.external_data_keys_held();
        let mut pressed = None;
        // A finger decides at the press: the line it comes down on senses a click alone, and its drag is the list's.
        let finger = self.ui.touch.finger_on_a_widget();
        let mut finger_on_line = false;
        let scrolled = scroll.show_rows(&mut inner, LINE_H, count, |ui, range| {
            for line in range {
                let Some(row) = work.lines.get(line).and_then(|&at| set.rows().get(at)) else { break };
                let shapes = work.links.get(&row.id).copied().unwrap_or(0);
                // The current row is the focus row, and the first one until there is a focus row.
                let current = selection.focus.map_or(line == 0, |focus| focus == row.id);
                let marks = Marks { selected: selection.rows.contains(&row.id), focus: selection.focus == Some(row.id), current, held, finger };
                let (id, press, down) = self.external_data_line(ui, t, &layout, row, shapes, marks);
                finger_on_line |= finger && down;
                if current {
                    self.ui.external_data.grid.current_line = Some(id);
                }
                pressed = press.map(|press| (row.id, press)).or(pressed);
            }
        });
        self.ui.external_data.grid.selected.insert(set.id(), selection);
        // egui gave the drag to the line at the press, as the line sensed it in the frame before: the list takes it, so that it scrolls.
        if finger_on_line && inner.input(|i| i.pointer.any_pressed()) {
            inner.ctx().set_dragged_id(scrolled.id.with("area"));
        }
        let (offset, view, content) = (scrolled.state.clamped_offset(), scrolled.inner_rect, scrolled.content_size);
        self.ui.external_data.grid.scrolled = Some(Scrolled { set: set.id(), offset, view, content });
        // The blank space under the last line, where a right click opens the row menu with no row selected. Only the space itself is registered, after the lines.
        let lines_end = list.top() + count as f32 * LINE_H - scrolled.state.unclamped_offset().y;
        let blank = ui.interact(
            Rect::from_min_max(pos2(list.left(), lines_end.clamp(list.top(), list.bottom())), list.max),
            ui.scope_id().with("external_data_blank"),
            Sense::CLICK,
        );
        // The headings stay at the top, and move sideways with the lines under them.
        let offset = scrolled.state.unclamped_offset().x;
        let heading_menu = self.external_data_headings(ui, t, headings, &layout.columns, offset, set.id());
        self.external_data_edges(ui, headings, &layout.columns, offset, set);
        if let Some((row, press)) = pressed {
            self.external_data_press(set, &work, row, press);
            ui.ctx().request_repaint();
        }
        // A right click opens a menu: on a row, on the blank space under the rows, or on a heading (`row_menu.rs`).
        let on_row = matches!(pressed, Some((_, Press::Context)));
        let on_blank = blank.interact_pointer_pos().filter(|_| blank.secondary_clicked());
        self.external_data_right_click(ui, set.id(), on_row, on_blank, heading_menu);
        self.external_data_menu(ui, t, set);
        true
    }

    /// The scroll area of the lines, `height` points high, scrolled to what was asked: a row to be seen, or the columns a key moved.
    fn external_data_scroll_area(&mut self, set: &DataSet, work: &Work, height: f32) -> egui::ScrollArea {
        let mut scroll = egui::ScrollArea::both().id_salt(("external_data_lines", set.id())).auto_shrink([false, false]);
        if let Some(offset) = self.external_data_scroll_to(set, work, height) {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        if let Some((_, across)) = self.ui.external_data.grid.across.take_if(|(wanted, _)| *wanted == set.id()) {
            scroll = scroll.horizontal_scroll_offset(across);
        }
        scroll
    }

    /// Where the grid has to be scrolled to for the row asked for to be in view, when this is its data set's turn: in the middle of the `height` the lines have, or by no
    /// more than it takes.
    fn external_data_scroll_to(&mut self, set: &DataSet, work: &Work, height: f32) -> Option<f32> {
        let ScrollTo { row, least, .. } = self.ui.external_data.grid.scroll_to.take_if(|to| to.set == set.id())?;
        let line = work.ids.iter().position(|&id| id == row)?;
        if !least {
            return Some((line as f32 * LINE_H - (height - LINE_H) / 2.0).max(0.0));
        }
        let shown = self.ui.external_data.grid.scrolled.filter(|s| s.set == set.id());
        let (offset, height) = shown.map_or((0.0, height), |s| (s.offset.y, s.view.height()));
        Some(revealed(line, offset, height))
    }

    /// One line: the link icon of a row linked to a shape, and a value in each column that shows. Gives its widget, what a press on it asks and whether it is held down.
    fn external_data_line(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        layout: &Layout<'_>,
        row: &Row,
        shapes: usize,
        marks: Marks,
    ) -> (Id, Option<Press>, bool) {
        // A line is no stop of the Tab key: the grid is one, as a whole (`grid_keys.rs`). A finger links a row by a hold and the menu, so it takes no drag.
        let sense = if marks.finger { Sense::CLICK } else { Sense::CLICK | Sense::DRAG };
        let (rect, resp) = ui.allocate_exact_size(vec2(layout.width.max(ui.available_width()), LINE_H), sense);
        crate::work::count(|w| w.grid_lines_drawn += 1);
        if marks.selected {
            ui.painter().rect_filled(rect, 0.0, t.accent_soft);
        } else if resp.hovered() {
            ui.painter().rect_filled(rect, 0.0, t.hover);
        }
        let pointer = resp.hover_pos();
        let link = Rect::from_min_size(rect.min, vec2(LINK_W, LINE_H));
        if shapes > 0 {
            icons::paint(ui.painter(), Rect::from_center_size(link.center(), Vec2::splat(LINK_ICON)), Icon::of(Base::Link), t, true);
            self.note(format!("externaldata.link.{}", row.id), link, true);
        }
        let cut = line_cells(ui, t, &layout.columns, row, link.right_top(), pointer);
        let tip = if shapes > 0 && pointer.is_some_and(|p| link.contains(p)) { Some(linked_words(shapes)) } else { cut };
        ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, t.separator));
        // The ring of the current row, while the grid has the keyboard; the thinner one of a selected focus row otherwise.
        if marks.current && marks.held {
            ui.painter().rect_stroke(rect, 0.0, Stroke::new(2.0, t.accent), StrokeKind::Inside);
            self.note("externaldata.current".to_owned(), rect, true);
        } else if marks.selected && marks.focus {
            ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }
        resp.widget_info(|| line_info(&layout.columns, row, shapes, marks.selected));
        // A screen reader says "selected" of a row by this, not by the toggled state the words above set.
        ui.ctx().accesskit_node_builder(resp.id, |node| node.set_selected(marks.selected));
        self.note(format!("externaldata.line.{}", row.id), rect, true);
        let press = press_of(ui, &resp);
        let (id, down) = (resp.id, resp.is_pointer_button_down_on());
        if let Some(tip) = tip {
            resp.drawing_tip(TipThing::Cell, tip);
        }
        (id, press, down)
    }

    /// The names of the columns over the lines, which are scrolled `offset` points to the left. A name cut short is whole in its tooltip. A left click on one arranges the rows by its
    /// column, as Arrange by does. Gives where a right click on a heading was, for its menu.
    fn external_data_headings(&mut self, ui: &Ui, t: &Tokens, headings: Rect, columns: &[Shown<'_>], offset: f32, set: u32) -> Option<Pos2> {
        let painter = ui.painter_at(headings);
        painter.rect_filled(headings, 0.0, t.panel_header_fill);
        let mut left = headings.left() - offset + LINK_W;
        let mut menu_at = None;
        painter.vline(left - 0.5, headings.y_range(), Stroke::new(1.0, t.separator));
        for shown in columns {
            let cell = Rect::from_min_size(pos2(left, headings.top()), vec2(shown.width, headings.height()));
            left = cell.right();
            painter.vline(left - 0.5, headings.y_range(), Stroke::new(1.0, t.separator));
            let seen = cell.intersect(headings);
            if !seen.is_positive() {
                continue;
            }
            let name = &*shown.column.display_name;
            let cut = cell_text(ui, &painter, cell, name, t.text_dim);
            let resp = ui.interact(seen, ui.scope_id().with(("external_data_heading", shown.at)), Sense::click());
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::ColumnHeader, true, name.chars().take(SHOWN_CHARS).collect::<String>()));
            self.note(format!("externaldata.heading.{}", shown.at), cell, true);
            if resp.secondary_clicked() {
                menu_at = resp.interact_pointer_pos();
            }
            // A left click arranges the rows by the column, as Arrange by does. A press on the grab zone of a heading's edge is the edge's, which is drawn after the
            // headings and senses the drag: no click reaches the heading at the end of a drag of a width, or from a click on the edge (pinned by a test).
            if resp.clicked() {
                let column = &*shown.column.identity;
                if let Err(e) = self.execute("window.externalDataArrange", &json!({"set": set, "column": column})) {
                    self.say_failure(&e);
                }
                ui.ctx().request_repaint();
            }
            if cut {
                resp.drawing_tip(TipThing::Cell, whole(name));
            }
        }
        painter.hline(headings.x_range(), headings.bottom() - 0.5, Stroke::new(1.0, t.separator));
        menu_at
    }

    /// The right edge of each heading, which a drag makes the column wider or narrower with. The width follows the pointer, between 16 and 2,000 pixels, and letting go sends it.
    fn external_data_edges(&mut self, ui: &Ui, headings: Rect, columns: &[Shown<'_>], offset: f32, set: &DataSet) {
        let mut right = headings.left() - offset + LINK_W;
        let mut released = None;
        for shown in columns {
            right += shown.width;
            let edge = Rect::from_min_max(pos2(right - EDGE_GRAB, headings.top()), pos2(right + EDGE_GRAB, headings.bottom())).intersect(headings);
            if !edge.is_positive() {
                continue;
            }
            // A drag alone, and no stop of the Tab key: a width is typed in Column Settings.
            let resp = ui.interact(edge, ui.scope_id().with(("external_data_edge", shown.at)), Sense::DRAG);
            let name: String = shown.column.display_name.chars().take(SHOWN_CHARS).collect();
            // i18n: what the right edge of a column's heading is, which a drag makes wider: {name} is the column
            let words = || tl!("Width of {name}").replace("{name}", &name);
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::Splitter, true, words()));
            self.note(format!("externaldata.edge.{}", shown.at), edge, true);
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
            }
            let grid = &mut self.ui.external_data.grid;
            if resp.drag_started() {
                grid.resizing = Some(Resize { set: set.id(), at: shown.at, from: shown.width, to: shown.width });
            }
            let Some(mut resize) = grid.resizing.filter(|r| r.set == set.id() && r.at == shown.at) else { continue };
            if resp.dragged() || resp.drag_stopped() {
                let moved = ui.input(|i| i.pointer.press_origin().zip(i.pointer.latest_pos())).map(|(from, to)| to.x - from.x);
                // The frame that lets go may know no press origin any more: the width of the last frame stands.
                if let Some(moved) = moved.filter(|m| m.is_finite()) {
                    resize.to = (resize.from + moved).round().clamp(MIN_COLUMN_WIDTH as f32, MAX_COLUMN_WIDTH as f32);
                }
                grid.resizing = Some(resize);
                ui.ctx().request_repaint();
            }
            if resp.drag_stopped() {
                grid.resizing = None;
                released = Some((Arc::clone(&shown.column.identity), resize.to));
            }
        }
        // A drag that ended where no edge was drawn to see it end leaves nothing in hand.
        if !ui.input(|i| i.pointer.any_down()) {
            self.ui.external_data.grid.resizing = None;
        }
        // The same width is no step of Undo.
        if let Some((column, width)) = released
            && let Err(e) = self.execute("data.columns", &json!({"set": set.id(), "column": &*column, "width": width as u32}))
        {
            self.say_failure(&e);
        }
    }

    /// Selects as a press on the line of row `row`, or a key, asks.
    pub(super) fn external_data_press(&mut self, set: &DataSet, work: &Work, row: u32, press: Press) {
        let selection = self.ui.external_data.grid.selected.entry(set.id()).or_default();
        match press {
            Press::Only => selection.only(row),
            Press::Toggle => selection.toggle(row),
            Press::Run { add } => selection.run_to(&work.ids, row, add),
            Press::Extend { from, add } => selection.extend_to(&work.ids, from, row, add),
            Press::Stay => selection.move_to(row),
            Press::Context => selection.context(row),
            Press::Drag => {
                // A drag that starts on a row that is not selected takes that row alone; one that starts on a selected row carries all of them, as the lines show them.
                if !selection.rows.contains(&row) {
                    selection.only(row);
                }
                let carried: Vec<u32> = work.ids.iter().copied().filter(|id| selection.rows.contains(id)).collect();
                self.ui.external_data.drag = Some(drag::RowDrag::new(set.id(), carried));
            }
        }
    }
}

/// The columns that show, left to right (by their place, and by their order among a row's values where two have one place), their widths held to the range a command holds them
/// to: a file may hold any.
pub(super) fn shown_columns(set: &DataSet) -> Vec<Shown<'_>> {
    let mut shown: Vec<Shown<'_>> = set
        .columns()
        .iter()
        .enumerate()
        .filter(|(_, column)| column.visible)
        .map(|(at, column)| Shown { at, column, width: column.width.clamp(MIN_COLUMN_WIDTH, MAX_COLUMN_WIDTH) as f32 })
        .collect();
    shown.sort_by_key(|c| (c.column.order, c.at));
    shown
}

/// Notes which line the focus row stands on, once for each focus row: where the nearest row is taken from when it is gone.
fn place_focus(selection: &mut Selection, work: &Work) {
    let Some(focus) = selection.focus else { return };
    if selection.place.is_none_or(|(row, _)| row != focus) {
        selection.place = work.ids.iter().position(|&id| id == focus).map(|line| (focus, line));
    }
}

/// How far down the lines, `height` points of them in view, are scrolled so that line `line` is in view: `offset`, where it is in view already.
pub(super) fn revealed(line: usize, offset: f32, height: f32) -> f32 {
    let top = line as f32 * LINE_H;
    if top < offset {
        top
    } else if top + LINE_H > offset + height {
        (top + LINE_H - height).max(0.0)
    } else {
        offset
    }
}

fn linked_words(shapes: usize) -> String {
    let count = u64::try_from(shapes).unwrap_or(u64::MAX);
    tn!(count, "Linked to {n} shape", "Linked to {n} shapes")
}

/// The text of a tooltip: the whole of a value, as far as a tooltip goes.
fn whole(text: &str) -> String {
    let mut cut: String = text.chars().take(TIP_CHARS).collect();
    if text.chars().nth(TIP_CHARS).is_some() {
        cut.push('\u{2026}');
    }
    cut
}

/// `text` in the cell `cell`, cut with an ellipsis where it is longer than the cell. Gives whether it was cut.
fn cell_text(ui: &Ui, painter: &Painter, cell: Rect, text: &str, colour: Color32) -> bool {
    let galley = elided(ui, text, colour, cell.width() - 2.0 * CELL_PAD);
    let cut = galley.elided || text.chars().nth(SHOWN_CHARS).is_some();
    painter.galley(pos2(cell.left() + CELL_PAD, cell.center().y - galley.size().y / 2.0), galley, colour);
    cut
}

/// What a row shows in a column that shows.
fn value_shown(shown: &Shown<'_>, row: &Row) -> String {
    diacraft_engine::data_cell_shown(shown.column, row.values.get(shown.at).and_then(|v| v.as_deref()))
}

/// Writes the values of `row` in the cells that start at `from`. Gives the whole of the value under `pointer` when it was cut short.
fn line_cells(ui: &Ui, t: &Tokens, columns: &[Shown<'_>], row: &Row, from: Pos2, pointer: Option<Pos2>) -> Option<String> {
    let mut left = from.x;
    let mut cut = None;
    for shown in columns {
        let cell = Rect::from_min_size(pos2(left, from.y), vec2(shown.width, LINE_H));
        left = cell.right();
        // A column off the side of the grid is not written.
        if !ui.is_rect_visible(cell) {
            continue;
        }
        let text = value_shown(shown, row);
        if cell_text(ui, ui.painter(), cell, &text, t.text) && pointer.is_some_and(|p| cell.contains(p)) {
            cut = Some(whole(&text));
        }
    }
    cut
}

/// What a line says to assistive technology: its values, left to right, and how many shapes it is linked to; and whether it is selected.
fn line_info(columns: &[Shown<'_>], row: &Row, shapes: usize, selected: bool) -> WidgetInfo {
    let mut words: Vec<String> = columns.iter().map(|c| value_shown(c, row).chars().take(SHOWN_CHARS).collect()).collect();
    if shapes > 0 {
        words.push(linked_words(shapes));
    }
    WidgetInfo::selected(egui::Role::ListBoxOption, true, selected, words.join(", "))
}

/// What a press on a line asks, with the keys held.
fn press_of(ui: &Ui, resp: &Response) -> Option<Press> {
    if resp.drag_started() {
        return Some(Press::Drag);
    }
    if resp.secondary_clicked() {
        return Some(Press::Context);
    }
    if !resp.clicked() {
        return None;
    }
    let keys = ui.input(|i| i.modifiers);
    Some(if keys.shift {
        Press::Run { add: keys.command }
    } else if keys.command {
        Press::Toggle
    } else {
        Press::Only
    })
}
