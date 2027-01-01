//! The list beside Undo: the steps that one press takes back, from the newest down to the last one marked.

use diacraft_help::tables::Place;
use diacraft_i18n::{tl, tn};
use egui::accesskit::Role;
use egui::style::ScrollAnimation;
use egui::{Align2, Area, Context, Event, Frame, Id, Key, Modifiers, Order, Pos2, Rect, ScrollArea, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};
use serde_json::{Value, json};

use super::QAT_BUTTON;
use crate::app::DiacraftApp;
use crate::commands::label::command_label;
use crate::commands::shortcuts::consume_exact;
use crate::ribbon::keytips::Target;
use crate::window::icons;
use crate::window::status_bar::elided;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, live_region, room_of_rows, rows_in_view};

const ARROW_WIDTH: f32 = 14.0;
const WIDTH: f32 = 220.0;
const ROW: f32 = 22.0;
/// The most rows the list shows at once; a longer list scrolls.
const MOST_ROWS: usize = 12;
const PAD: f32 = 8.0;

/// The list beside Undo: closed, or open with rows marked.
#[derive(Debug, Default)]
pub(crate) struct UndoList {
    open: Option<Open>,
}

/// The open list.
#[derive(Debug)]
struct Open {
    /// The steps' names, the newest first, as the history held them when the list opened.
    names: Vec<String>,
    /// The drawing they are of.
    of: Of,
    /// How many rows are marked, from the first.
    marked: usize,
    /// The last marked row is to be scrolled into view.
    reveal: bool,
    /// How many rows the list last showed: what Page Up and Page Down move by.
    shown: usize,
}

/// What names the drawing and the steps a list shows: the drawing in front, its revision and how many steps it holds. A change by anything else changes one of them.
type Of = (u64, u64, usize);

impl UndoList {
    /// Shuts the list.
    pub(crate) fn close(&mut self) {
        self.open = None;
    }

    /// What `window.state` says of the list: `null` while it is closed.
    pub(crate) fn state(&self) -> Value {
        self.open.as_ref().map_or(Value::Null, |open| json!({"marked": open.marked, "rows": open.names.len()}))
    }
}

impl DiacraftApp {
    /// Draws the arrow beside Undo at `x` and, while it is open, the list under it. → where the next button starts.
    pub(super) fn undo_list_arrow(&mut self, ui: &mut Ui, t: &Tokens, x: f32, bar: Rect) -> f32 {
        let enabled = self.command_enabled("edit.undo").is_ok();
        let rect = Rect::from_min_size(pos2(x, bar.center().y - QAT_BUTTON / 2.0), vec2(ARROW_WIDTH, QAT_BUTTON));
        let resp = ui.interact(rect, ui.scope_id().with(("qat", "Undo.list")), if enabled { Sense::click() } else { Sense::hover() });
        // i18n: The button beside Undo that opens the list of steps to take back.
        let words = tl!("Undo several steps");
        widgets::name_button(&resp, enabled, words);
        let open = self.ui.undo_list.open.is_some();
        widgets::paint_button_bg(ui, rect, &resp, enabled, open, t, 4);
        icons::chevron(ui.painter(), rect.center(), 2.5, if enabled { t.top_bar_text } else { t.text_disabled });
        self.note("qat.Undo.list", rect, enabled);
        // The KeyTip opens the list with its first row marked; a press opens it with none marked, or shuts it.
        let keyed = self.keytips_take(Target::UndoList) && enabled;
        let clicked = resp.clicked();
        // No tip over the open list.
        if !open {
            self.command_tip(&resp, words, Some("window.undoList"), &[Place::Command("window.undoList".to_owned())], enabled);
        }
        if keyed {
            self.open_undo_list(1);
        } else if clicked && open {
            self.ui.undo_list.close();
        } else if clicked {
            self.open_undo_list(0);
        }
        self.draw_undo_list(ui.ctx(), t, rect);
        rect.right() + 1.0
    }

    /// The key and the list of Undo while its button is in More Controls: the list opens under `under`.
    pub(super) fn undo_list_without_arrow(&mut self, ui: &mut Ui, t: &Tokens, under: Rect) {
        if self.keytips_take(Target::UndoList) && self.command_enabled("edit.undo").is_ok() {
            self.open_undo_list(1);
        }
        self.draw_undo_list(ui.ctx(), t, under);
    }

    /// Opens the list with `marked` rows marked from the first, at most as many as it has. The text being edited is sent first, so that its step is the first row.
    /// With nothing to take back the list stays closed.
    fn open_undo_list(&mut self, marked: usize) {
        self.commit_pending_text();
        let names: Vec<String> = self.session.history().map_or_else(Vec::new, |h| h.undo_labels().map(str::to_owned).collect());
        if names.is_empty() {
            return;
        }
        let marked = marked.min(names.len());
        let of = self.undo_list_of();
        self.ui.undo_list.open = Some(Open { names, of, marked, reveal: marked > 0, shown: MOST_ROWS });
    }

    /// `window.undoList {open, mark}`: opens the list (`open`, or shuts it) and marks `mark` rows of it. A mark past the last row is refused, with nothing done.
    pub(crate) fn set_undo_list(&mut self, open: bool, mark: Option<usize>) -> Result<(), String> {
        if !open {
            self.ui.undo_list.close();
            return Ok(());
        }
        self.close_stale_undo_list();
        if self.ui.undo_list.open.is_none() {
            self.commit_pending_text();
        }
        let held = self.session.history().map_or(0, |h| h.undo_len());
        if let Some(mark) = mark.filter(|mark| *mark > held) {
            // i18n: A step is one step of the undo history: what one Undo takes back.
            return Err(format!("the history holds {held} steps to undo, fewer than the {mark} marked"));
        }
        if self.ui.undo_list.open.is_none() {
            self.open_undo_list(mark.unwrap_or(0));
        } else if let (Some(mark), Some(list)) = (mark, self.ui.undo_list.open.as_mut()) {
            (list.marked, list.reveal) = (mark, mark > 0);
        }
        Ok(())
    }

    /// Whether the window command `window.undoList` can open the list: there is a step to take back and nothing covers the window.
    pub(crate) fn undo_list_enabled(&self) -> Result<(), String> {
        if self.ui.backstage.is_some() {
            Err("the File view is open".to_owned())
        } else if self.presenting() {
            Err("the drawing is being presented".to_owned())
        } else if self.is_modal_open() {
            Err("a dialog is open".to_owned())
        } else if !self.undo_button_shown() {
            Err("Undo is not on the Quick Access Toolbar".to_owned())
        } else {
            self.command_enabled("edit.undo")
        }
    }

    fn undo_list_of(&self) -> Of {
        (self.ui.generation, self.session.revision(), self.session.history().map_or(0, |h| h.undo_len()))
    }

    /// Shuts the list once it no longer shows the steps of the drawing in front, or something else covers the window: a change by anything else, the File view,
    /// a dialog, Presentation Mode or the boxes of the KeyTips.
    fn close_stale_undo_list(&mut self) {
        let Some(list) = self.ui.undo_list.open.as_ref() else { return };
        let covered = self.ui.backstage.is_some() || self.is_modal_open() || self.presenting() || self.keytips_showing();
        if covered || list.of != self.undo_list_of() {
            self.ui.undo_list.close();
        }
    }

    /// The open list's keys, taken before the window draws: Escape shuts it; Up, Down, Page Up, Page Down, Home and End move the last marked row; Enter takes the
    /// marked rows back. What is typed goes nowhere while the list has the keyboard.
    pub(crate) fn run_undo_list_keys(&mut self, ctx: &Context) {
        self.close_stale_undo_list();
        let Some(list) = self.ui.undo_list.open.as_mut() else { return };
        let (last, page) = (list.names.len(), list.shown.max(1));
        let (mut to, mut moved, mut escape, mut enter) = (list.marked, false, false, false);
        ctx.input_mut(|i| {
            let mut press = |key| consume_exact(i, Modifiers::NONE, key);
            escape = press(Key::Escape);
            enter = press(Key::Enter);
            let steps = [
                (Key::ArrowDown, to.saturating_add(1)),
                (Key::ArrowUp, to.saturating_sub(1)),
                (Key::PageDown, to.saturating_add(page)),
                (Key::PageUp, to.saturating_sub(page)),
                (Key::Home, 1),
                (Key::End, last),
            ];
            for (key, row) in steps {
                if press(key) {
                    (to, moved) = (row, true);
                }
            }
            i.events.retain(|e| !matches!(e, Event::Text(_)));
        });
        if moved {
            (list.marked, list.reveal) = (to.clamp(1, last), true);
        }
        let marked = list.marked;
        if escape {
            self.ui.undo_list.close();
        } else if enter && marked > 0 {
            self.take_back(marked);
        }
    }

    /// Shuts the list and takes back `steps` steps in one command: the Undo of a person, by the button, its list or the key. The window of a master whose Update it takes back opens again,
    /// which a program asks for itself.
    pub(crate) fn take_back(&mut self, steps: usize) {
        self.ui.undo_list.close();
        let params = if steps == 1 { json!({"window": true}) } else { json!({"steps": steps, "window": true}) };
        if let Err(e) = self.execute("edit.undo", &params) {
            self.say_failure(&e);
        }
    }

    /// Draws the open list under `arrow`, and takes what a press on it or away from it asks.
    fn draw_undo_list(&mut self, ctx: &Context, t: &Tokens, arrow: Rect) {
        self.close_stale_undo_list();
        // Taken while it is drawn, so that the rows can be noted; put back below.
        let Some(mut list) = self.ui.undo_list.open.take() else { return };
        let (at, width, shown) = place(ctx, arrow, list.names.len());
        list.shown = shown;
        let mut pressed = None;
        let area = Area::new(Id::unique("diacraft.undo_list"))
            .order(Order::Foreground)
            .fixed_pos(at)
            .constrain(false)
            // i18n: The name a screen reader gives that list.
            .accessible_name(tl!("Steps to undo"))
            .role(Role::ListBox)
            .show(ctx, |ui| {
                Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    pressed = self.undo_rows(ui, t, &mut list);
                    self.undo_count(ui, t, list.marked);
                });
            });
        self.ui.undo_list.open = Some(list);
        let away = |p: Pos2| !area.response.rect.contains(p) && !arrow.contains(p);
        if let Some(steps) = pressed {
            self.take_back(steps);
        } else if ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(away)) {
            self.ui.undo_list.close();
        }
    }

    /// The rows in view, scrolling. → how many steps a press on one of them asks to take back.
    #[expect(clippy::cast_precision_loss, reason = "at most twelve rows")]
    fn undo_rows(&mut self, ui: &mut Ui, t: &Tokens, list: &mut Open) -> Option<usize> {
        let height = list.shown as f32 * ROW;
        let mut pressed = None;
        ScrollArea::vertical().id_salt("undo_list").max_height(height).min_scrolled_height(height).auto_shrink([false, true]).show(ui, |ui| {
            if list.reveal && !ui.is_sizing_pass() {
                reveal(ui, list.marked);
                list.reveal = false;
            }
            let range = rows_in_view(ui, ROW, list.names.len());
            room_of_rows(ui, ROW, range.start);
            let wide = ui.available_width();
            let rows: Vec<_> = range
                .clone()
                .map(|i| {
                    let (_, rect) = ui.allocate_space(vec2(wide, ROW));
                    (i, rect, ui.interact(rect, ui.scope_id().with(("row", i)), Sense::CLICK))
                })
                .collect();
            room_of_rows(ui, ROW, list.names.len().saturating_sub(range.end));
            // The pointer marks only when it has moved, so that a list that scrolls under it leaves the keys' mark alone.
            if ui.input(|i| i.pointer.delta() != Vec2::ZERO)
                && let Some((i, ..)) = rows.iter().find(|(.., resp)| resp.hovered())
            {
                list.marked = i.saturating_add(1);
            }
            for (i, rect, resp) in rows {
                let name = list.names.get(i).map_or("", |step| command_label(step));
                let marked = i < list.marked;
                paint_row(ui, t, rect, name, marked);
                resp.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, marked, name));
                self.note(format!("qat.undo.step.{}", i.saturating_add(1)), rect, true);
                if resp.clicked() {
                    pressed = Some(i.saturating_add(1));
                }
            }
        });
        pressed
    }

    /// The foot: how many steps a press would take back. A screen reader hears it when the mark moves.
    fn undo_count(&mut self, ui: &mut Ui, t: &Tokens, marked: usize) {
        let words = match marked {
            // i18n: The foot of the list of steps beside Undo while no row is marked.
            0 => tl!("Undo").to_owned(),
            // i18n: The foot of that list: how many steps a press would take back.
            n => tn!(u64::try_from(n).unwrap_or(u64::MAX), "Undo {n} Action", "Undo {n} Actions"),
        };
        let (_, rect) = ui.allocate_space(vec2(ui.available_width(), ROW));
        ui.painter().text(pos2(rect.left() + PAD, rect.center().y), Align2::LEFT_CENTER, &words, theme::font(size::LABEL), t.text_dim);
        self.note("qat.undo.count", rect, true);
        live_region(ui.ctx(), "qat.undo.count", rect.min, &words);
    }
}

/// Where the list of `rows` rows goes under `arrow`, how wide its inside is and how many rows it shows: it never passes the window's edges.
fn place(ctx: &Context, arrow: Rect, rows: usize) -> (Pos2, f32, usize) {
    let window = ctx.content_rect();
    let margin = Frame::popup(&ctx.global_style()).total_margin().sum();
    let width = WIDTH.min(window.width() - margin.x).max(1.0);
    let left = arrow.left().min(window.right() - width - margin.x).max(window.left());
    let top = arrow.bottom() + 2.0;
    // The room for the rows is what is left under the arrow once the frame and the foot have theirs.
    let room = window.bottom() - top - margin.y - ROW;
    (pos2(left, top), width, rows_that_fit(room, rows.min(MOST_ROWS)))
}

/// How many rows, of `rows` at most, lie in `room` points; one at the least.
fn rows_that_fit(room: f32, rows: usize) -> usize {
    std::iter::successors(Some(ROW), |height| Some(height + ROW)).take(rows).take_while(|height| *height <= room).count().max(1)
}

/// Scrolls the list's view, whose rows begin at the cursor of `ui`, to the row `marked` (from 1).
#[expect(clippy::cast_precision_loss, reason = "a place in a list of at most a thousand rows")]
fn reveal(ui: &mut Ui, marked: usize) {
    let top = ui.cursor().top() + marked.saturating_sub(1) as f32 * ROW;
    let row = Rect::from_min_size(pos2(ui.cursor().left(), top), vec2(ui.available_width(), ROW));
    ui.scroll_to_rect_animation(row, None, ScrollAnimation::none());
    ui.ctx().request_repaint();
}

/// One row: its name, cut short with an ellipsis where it is long, over the mark's ground.
fn paint_row(ui: &Ui, t: &Tokens, rect: Rect, name: &str, marked: bool) {
    if marked {
        ui.painter().rect_filled(rect, 3, t.accent_soft);
    }
    let galley = elided(ui, name, &theme::font(size::LABEL), t.text, rect.width() - 2.0 * PAD);
    ui.painter().galley(pos2(rect.left() + PAD, rect.center().y - galley.size().y / 2.0), galley, t.text);
}
