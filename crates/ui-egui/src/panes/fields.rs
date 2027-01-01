//! The number and text fields of the panes: what a field shows while it is not typed in, what is typed, and when the value is let go of.
//!
//! A field sends its value once, on Enter or when the pointer or Tab leaves it, only if something was typed and
//! the text differs from what it shows; Esc keeps the old value. It sends to the shapes it showed when it took the focus, not to what is
//! selected when it lets go: a press on the page or on another field moves the selection or the focus first. So each field keeps its own
//! [`Edit`], and the text is copied from the box whenever it changes, focused or not. [`DiacraftApp::flush_edits`] finishes the edits at the
//! top of the frame, before the title bar, the ribbon or the File view act, so that a Save, an Undo or an Open of the same click finds the value
//! in the drawing. A box that was only passed through never sends, so that it cannot undo what the ribbon, Undo or a drag changed meanwhile,
//! and it follows the drawing, with its whole text selected again. A field the selection does not agree on shows nothing.

mod box_look;
mod field_state;

pub(crate) use field_state::FieldState;

pub(crate) use box_look::BoxLook;
use diacraft_i18n::reason;
use egui::accesskit::{Action, TreeId};
use egui::text::{CCursor, CCursorRange};
use egui::{Event, Id, Key, Rect, Ui, vec2};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::inner_window::Window;
use crate::window::theme::{self, Tokens, size};

/// The width of the labels in front of the boxes of a pane, in points.
pub(crate) const LABEL_W: f32 = 80.0;

/// The narrowest a box or a list beside a label goes, in points: what a long label leaves it. A list shows a word such as "Nenhuma" in it whole, before its arrow.
const NARROWEST_CONTROL: f32 = 82.0;

/// The most lines a label takes before it ends in an ellipsis: a label of the Shape Data window, and a label of a pane that is
/// too long for its row.
const LABEL_LINES: usize = 3;

/// The shapes a field shows: what a value typed in it is sent to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Target<'a> {
    pub page: u32,
    /// The shapes, or none for the page itself (its Shape Data, with nothing selected).
    pub ids: &'a [u32],
}

/// A field that has the focus, or has just lost it and has not yet been finished.
#[derive(Clone, Debug)]
pub(crate) struct Edit {
    /// The name of the field (`pane.size.x`).
    pub name: String,
    id: Id,
    /// Where the box was when it was last drawn: a click outside it ends the edit.
    rect: Rect,
    /// What the box holds: typed text, or what the field shows while nothing is typed.
    text: String,
    /// What the field shows now (as long as it shows the shapes the edit is for): typed text equal to it is not sent, unless `send_same`.
    current: String,
    /// The shapes do not all hold what the field shows, so that the same text typed is sent too.
    send_same: bool,
    /// Something was typed in the box: only then is anything sent.
    typed: bool,
    /// The box was seen without the focus by the pane: it was let go of in an earlier frame, not as this one began.
    left: bool,
    /// The window outside the program's that the box is in, whose pointer and focus end the edit; `None` for the program's window.
    window: Option<Window>,
    /// The shapes it showed, and their page.
    pub page: u32,
    pub ids: Vec<u32>,
}

/// A value to be sent: the text, and the shapes it is for.
pub(crate) struct Typed {
    pub name: String,
    pub text: String,
    pub page: u32,
    pub ids: Vec<u32>,
}

/// Why a typed value was refused, and which field and which shapes it was for.
#[derive(Clone, Debug)]
pub struct Refusal {
    pub field: String,
    pub words: String,
    page: u32,
    ids: Vec<u32>,
}

/// What a field shows and whether it works.
pub struct Field<'a> {
    /// The label in front of it, and its name in `ui.elements` (`pane.size.x`).
    pub label: &'a str,
    pub name: &'a str,
    /// What it shows while it is not being typed in: `None` is blank (the shapes differ).
    pub shown: Option<String>,
    pub enabled: bool,
    /// Why it cannot be changed, for the hover text of a quiet field.
    pub why_not: Option<&'a str>,
    /// The shapes it shows: what a value typed in it is for.
    pub target: Option<Target<'a>>,
}

/// A box of a pane and its row: its field, tip, look and the room left for a button after it.
pub(crate) struct BoxRow<'a> {
    pub(crate) field: Field<'a>,
    pub(crate) tip: Option<&'a str>,
    pub(crate) look: BoxLook<'a>,
    pub(crate) room: f32,
}

/// One box being drawn: its row's values read out, and the text it shows while nothing was typed.
#[derive(Clone, Copy)]
struct BoxFace<'a> {
    label: &'a str,
    name: &'a str,
    shown_text: &'a str,
    enabled: bool,
    why_not: Option<&'a str>,
    target: Option<Target<'a>>,
    tip: Option<&'a str>,
    look: BoxLook<'a>,
    room: f32,
}

impl DiacraftApp {
    /// Draws a labelled field and keeps what is typed in it. The value is sent by [`DiacraftApp::flush_edits`], at the top of a later frame.
    pub(crate) fn pane_field(&mut self, ui: &mut Ui, t: &Tokens, field: Field<'_>) {
        self.pane_field_tip(ui, t, field, None);
    }

    /// [`DiacraftApp::pane_field`] with a tip for the box (the prompt of a Shape Data field): the text shown while the pointer rests on it.
    pub(crate) fn pane_field_tip(&mut self, ui: &mut Ui, t: &Tokens, field: Field<'_>, tip: Option<&str>) {
        self.pane_box(ui, t, field, tip, BoxLook::LINE);
    }

    /// [`DiacraftApp::pane_field_tip`] for a box that is not the common one-line number box: several lines, ghost text, its own limit, its label above (`look`). **Everything else is
    /// the same machinery**: the value is sent when the box lets go of the focus, by [`DiacraftApp::flush_edits`], to the shapes the box showed.
    pub(crate) fn pane_box(&mut self, ui: &mut Ui, t: &Tokens, field: Field<'_>, tip: Option<&str>, look: BoxLook<'_>) {
        self.pane_box_then(ui, t, BoxRow { field, tip, look, room: 0.0 }, |_, _, _| {});
    }

    /// [`DiacraftApp::pane_box`] with something more in the box's row, which `after` draws at the right of the box with the box's own response: the button of the date picker. The box
    /// leaves `room` points of the row for it.
    pub(crate) fn pane_box_then(&mut self, ui: &mut Ui, t: &Tokens, row: BoxRow<'_>, after: impl FnOnce(&mut DiacraftApp, &mut Ui, &egui::Response)) {
        let BoxRow { field, tip, look, room } = row;
        let Field { label, name, shown, enabled, why_not, target } = field;
        let shown_text = shown.unwrap_or_default();
        let face = BoxFace { label, name, shown_text: &shown_text, enabled, why_not, target, tip, look, room };
        // Read before the box is added: the box takes the key for itself when it has the focus.
        let (escape, held) = self.pane_box_before(ui, name);
        // A box nothing was typed in follows the drawing.
        let mut buffer = Self::pane_box_buffer(held, &shown_text);
        ui.horizontal(|ui| {
            let out = self.pane_box_draw(ui, t, &face, &mut buffer, after);
            self.pane_box_greyed(ui, &out, &face);
            self.pane_box_focus(ui, &out, &face);
            self.pane_box_edit(ui, &out, &face, &buffer, escape);
        });
        if let Some(refusal) = &self.ui.panes.fields.error
            && refusal.field == name
        {
            ui.add(egui::Label::new(egui::RichText::new(reason(&refusal.words)).font(theme::font(size::LABEL - 1.0)).color(t.notice_text)).wrap());
        }
    }

    /// Read before the box is added: the box takes the key for itself when it has the focus. → whether Escape was pressed, and the text of a typed edit.
    fn pane_box_before(&self, ui: &Ui, name: &str) -> (bool, Option<String>) {
        let escape = ui.input(|i| i.key_pressed(Key::Escape));
        let held = self.ui.panes.fields.edits.iter().find(|e| e.name == name && e.typed).map(|e| e.text.clone());
        (escape, held)
    }

    /// A box nothing was typed in follows the drawing.
    fn pane_box_buffer(held: Option<String>, shown_text: &str) -> String {
        held.unwrap_or_else(|| shown_text.to_owned())
    }

    /// Draws the label, the box, its tips and what follows it in the row. → the box's response.
    fn pane_box_draw(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        face: &BoxFace<'_>,
        buffer: &mut String,
        after: impl FnOnce(&mut DiacraftApp, &mut Ui, &egui::Response),
    ) -> egui::Response {
        let BoxFace { label, name, enabled, why_not, tip, look, room, .. } = *face;
        let id = field_id(name);
        if !look.stacked {
            if look.label_lines {
                label_column_lines(ui, t, label, enabled);
            } else {
                label_column(ui, t, label, enabled);
            }
        }
        let width = if look.stacked { ui.available_width() - room } else { (ui.available_width() - 6.0 - room).clamp(60.0, 170.0) };
        let edit = match look.rows {
            Some(rows) => egui::TextEdit::multiline(buffer).desired_rows(rows),
            None => egui::TextEdit::singleline(buffer),
        };
        let edit = edit
            .id(id)
            .desired_width(width)
            // A box that cannot be changed takes no keys, even while it still holds the focus from a frame in which it could (egui's `add_enabled` greys
            // a box and leaves its keys on: a value typed in the frame the selection stopped being the page on view's reached the shapes it showed).
            .interactive(enabled)
            .char_limit(look.limit)
            .font(theme::font(size::LABEL))
            .text_color(t.text);
        let edit = match look.hint {
            Some(hint) => edit.hint_text(egui::RichText::new(hint).font(theme::font(size::LABEL)).color(t.text_dim)),
            None => edit,
        };
        let out = ui.add_enabled(enabled, edit);
        let role = if look.rows.is_some() { egui::Role::MultilineTextInput } else { egui::Role::TextInput };
        out.widget_info(|| egui::WidgetInfo::labeled(role, enabled, label));
        self.note(name.to_owned(), out.rect, enabled);
        self.note_shown(name, buffer.as_str());
        let out = match why_not.filter(|_| !enabled) {
            Some(why) => out.disabled_screen_tip(reason(why).into_owned()),
            None => out,
        };
        let out = match tip.filter(|_| enabled) {
            Some(tip) => out.screen_tip(tip),
            None => out,
        };
        // A box turned from a drop-down takes the keyboard at once.
        if self.ui.panes.fields.focus_next.as_deref() == Some(name) {
            self.ui.panes.fields.focus_next = None;
            out.request_focus();
        }
        after(self, ui, &out);
        out
    }

    /// A click on a box that cannot be changed: the box takes no keys, and they are not the drawing's either, which would write them into the shape selected.
    fn pane_box_greyed(&mut self, ui: &Ui, out: &egui::Response, face: &BoxFace<'_>) {
        if face.enabled {
            return;
        }
        let clicked = ui.input(|i| i.pointer.any_click()) && ui.rect_contains_pointer(out.rect);
        let fields = &mut self.ui.panes.fields;
        if clicked {
            fields.greyed = Some(face.name.to_owned());
        }
        if fields.greyed.as_deref() == Some(face.name) {
            fields.greyed_drawn = true;
        }
    }

    /// The greyed box that was clicked on lets go of the keys at the next click, at Escape, and when it is no longer drawn greyed.
    fn let_go_of_the_greyed_box(&mut self, ctx: &egui::Context) {
        // Whether it was drawn is asked once a frame, for the program's window: a pane outside it has its own keys and clicks.
        let outside = self.ui.panes.outside.here().is_some();
        let fields = &mut self.ui.panes.fields;
        let drawn = outside || std::mem::take(&mut fields.greyed_drawn);
        if fields.greyed.is_none() {
            return;
        }
        let (clicked, escape) = ctx.input(|i| (i.pointer.any_click(), i.key_pressed(Key::Escape)));
        if clicked || escape || !drawn {
            fields.greyed = None;
            fields.took_escape = escape;
        }
    }

    /// A box that has the focus has an edit: one that took the focus now, and one whose edit was finished or dropped while the box kept the focus (a click
    /// that egui did not count as leaving it, a drawing that replaced the open one).
    fn pane_box_focus(&mut self, ui: &Ui, out: &egui::Response, face: &BoxFace<'_>) {
        let name = face.name;
        let id = field_id(name);
        let has_edit = self.ui.panes.fields.edits.iter().any(|e| e.name == name);
        if out.gained_focus() || (out.has_focus() && !has_edit) {
            if out.gained_focus() {
                select_all(ui.ctx(), id, face.shown_text.chars().count());
            }
            let (page, ids) = face.target.map_or((0, Vec::new()), |t| (t.page, t.ids.to_vec()));
            let window = self.ui.panes.outside.here();
            let edits = &mut self.ui.panes.fields.edits;
            edits.retain(|e| e.name != name);
            edits.push(Edit {
                name: name.to_owned(),
                id,
                rect: out.rect,
                text: face.shown_text.to_owned(),
                current: face.shown_text.to_owned(),
                send_same: face.look.send_same,
                typed: false,
                left: false,
                window,
                page,
                ids,
            });
        }
    }

    /// Updates the box's edit: what was typed, the drawing's new value, and whether the box has the focus.
    fn pane_box_edit(&mut self, ui: &Ui, out: &egui::Response, face: &BoxFace<'_>, buffer: &str, escape: bool) {
        let name = face.name;
        let id = field_id(name);
        let Some(edit) = self.ui.panes.fields.edits.iter_mut().find(|e| e.name == name) else { return };
        edit.rect = out.rect;
        if out.changed() {
            // Everything typed up to now, in whatever frame the box lets go of the focus in.
            edit.typed = true;
            edit.text = buffer.to_owned();
        }
        let same_shapes = face.target.is_some_and(|t| t.page == edit.page && t.ids == edit.ids.as_slice());
        if out.has_focus() && !edit.typed && (edit.current != face.shown_text || !same_shapes) {
            // Nothing typed and the drawing changed under the box (a command, Undo, a drag, a Tab from a field that sent): it shows the new value with
            // all of it selected, and is for the shapes that are shown now.
            edit.current = face.shown_text.to_owned();
            edit.send_same = face.look.send_same;
            edit.text = face.shown_text.to_owned();
            if let Some(t) = face.target {
                edit.page = t.page;
                edit.ids = t.ids.to_vec();
            }
            select_all(ui.ctx(), id, face.shown_text.chars().count());
        } else if same_shapes {
            edit.current = face.shown_text.to_owned();
            edit.send_same = face.look.send_same;
        }
        if out.has_focus() {
            edit.left = false;
            if escape {
                // Esc leaves the old value in the box.
                edit.typed = false;
                ui.memory_mut(|m| m.surrender_focus(id));
            }
        } else {
            // Let go of, by Enter, Tab, a click elsewhere or Esc: it is finished at the top of the next frame.
            edit.left = true;
            ui.ctx().request_repaint();
        }
    }

    /// Finishes the edits whose box has let go of the focus, and those a click lands outside of: each sends what was typed in it to the shapes it showed, or
    /// sends nothing when nothing was typed. **Run at the top of the frame, before anything else acts**, whether or not a pane is open.
    ///
    /// A box in a pane outside the program's window is finished in the pass of its own window, whose focus it has, and by a press in the program's window, before that press acts.
    pub(crate) fn flush_edits(&mut self, ctx: &egui::Context) {
        self.ui.panes.fields.took_escape = false;
        self.let_go_of_the_greyed_box(ctx);
        self.flush_table_cell(ctx);
        self.flush_ticking(ctx);
        if self.ui.panes.fields.edits.is_empty() {
            return;
        }
        let clicked = ctx.input(|i| if i.pointer.any_click() { i.pointer.interact_pos() } else { None });
        // egui counts a click within its interact radius of a box as a click on it, and the box keeps the focus: so does the edit.
        let reach = ctx.global_style().interaction.interact_radius;
        let here = self.ui.panes.outside.here();
        let pressed_here = here.is_none() && ctx.input(|i| i.pointer.any_pressed() || i.pointer.any_click());
        let floats = &self.ui.panes.floats;
        let (finished, still): (Vec<Edit>, Vec<Edit>) = std::mem::take(&mut self.ui.panes.fields.edits).into_iter().partition(|e| {
            let elsewhere = e.window != here && e.window.is_some_and(|window| here.is_some() || floats.is_outside(window));
            if elsewhere || (e.window.is_none() && here.is_some()) {
                return pressed_here;
            }
            !ctx.memory(|m| m.has_focus(e.id)) || clicked.is_some_and(|p| !e.rect.expand(reach).contains(p)) || pressed_away_from(ctx, e.id)
        });
        self.ui.panes.fields.edits = still;
        self.send_finished(ctx, finished);
    }

    /// Sends what was typed in the boxes that let go of the focus, in the window that is drawn now.
    fn send_finished(&mut self, ctx: &egui::Context, finished: Vec<Edit>) {
        let escape = ctx.input(|i| i.key_pressed(Key::Escape));
        for edit in finished {
            // Esc takes the focus from the box it is pressed in as the frame begins: the box was let go of in this frame, not in an earlier one. A box that
            // was let go of by Tab, Enter or a click in an earlier frame is not the Esc's.
            let by_escape = escape && !edit.left && !ctx.memory(|m| m.has_focus(edit.id));
            if by_escape {
                self.ui.panes.fields.took_escape = true;
            }
            if by_escape || !edit.typed || (!edit.send_same && edit.text.trim() == edit.current.trim()) {
                continue;
            }
            let typed = Typed { name: edit.name, text: edit.text, page: edit.page, ids: edit.ids };
            self.send_typed(typed);
        }
    }

    /// Finishes the boxes of `window`, which stands outside the program's window and is taken away: what was typed is sent as when the box is left.
    pub(crate) fn finish_edits_of(&mut self, ctx: &egui::Context, window: Window) {
        let (finished, still) = std::mem::take(&mut self.ui.panes.fields.edits).into_iter().partition(|e| e.window == Some(window));
        self.ui.panes.fields.edits = still;
        self.send_finished(ctx, finished);
    }

    /// A desktop Open, or a switch to another drawing, can arrive without a click in this window. Leave the pane field as a click on File would,
    /// so its value is sent to the current drawing before Open checks for unsaved changes, or the drawing goes to the back.
    pub(crate) fn finish_pane_edits_for_open(&mut self, ctx: &egui::Context) {
        ctx.memory_mut(|m| {
            for edit in &self.ui.panes.fields.edits {
                m.surrender_focus(edit.id);
            }
        });
        self.flush_edits(ctx);
        let outside: Vec<Window> = self.ui.panes.floats.outside().map(|(window, _)| window).collect();
        for window in outside {
            self.finish_edits_of(ctx, window);
        }
    }

    /// Drops the edits that wait: a drawing replaced the open one, and a value typed for the old one is not for the new.
    pub(crate) fn forget_edits(&mut self) {
        self.ui.panes.fields.edits.clear();
        self.ui.panes.fields.error = None;
        self.ui.panes.fields.took_escape = false;
        self.ui.panes.fields.greyed = None;
    }

    /// Whether a field holds the keyboard in this frame, in the window that is asked: it has the focus, it is greyed and was clicked on, or an Escape has just ended its edit.
    pub(crate) fn pane_keys_held(&self) -> bool {
        let fields = &self.ui.panes.fields;
        let here = self.ui.panes.outside.here();
        fields.took_escape || fields.greyed.is_some() || fields.edits.iter().any(|e| e.window == here)
    }

    /// Sends a value typed in a pane's field to the shapes it was typed for.
    fn send_typed(&mut self, typed: Typed) {
        match typed.name.as_str() {
            name if name.starts_with("pane.size.") => self.send_size_typed(typed),
            name if name.starts_with("pane.format.") => self.send_format_typed(typed),
            name if name.starts_with("pane.data.") => self.send_data_typed(typed),
            name if name.starts_with("pane.alttext.") => self.send_alt_typed(typed),
            name if name.starts_with("simulation.value.") => self.send_simulation_typed(typed),
            _ => {}
        }
    }

    /// Says why the value typed in field `name` was refused: under the field while the shapes it was for are still selected, and in the status bar.
    pub(crate) fn field_refused(&mut self, name: &str, words: String, page: u32, ids: &[u32]) {
        self.set_notice(&words);
        self.ui.panes.fields.error = Some(Refusal { field: name.to_owned(), words, page, ids: ids.to_vec() });
    }

    /// Forgets a refusal: the field was typed in again and the value was taken.
    pub(crate) fn field_accepted(&mut self) {
        self.ui.panes.fields.error = None;
    }

    /// Forgets a refusal that was about shapes that are not the selection now.
    pub(crate) fn forget_stale_refusal(&mut self) {
        let page = self.ui.page;
        // A refusal for a guide is for the guide selected.
        let selected = |ids: &[u32]| ids == self.ui.edit.selection() || (self.ui.edit.selection().is_empty() && ids == self.ui.edit.guides());
        let stale = self.ui.panes.fields.error.as_ref().is_some_and(|r| Some(r.page) != page || !selected(&r.ids));
        if stale {
            self.ui.panes.fields.error = None;
        }
    }

    /// Keeps what the field or list box `name` shows in this frame, for `pane_field_text`.
    pub(crate) fn note_shown(&mut self, name: &str, text: &str) {
        if self.ui.panes.fields.now.len() < 256 {
            self.ui.panes.fields.now.push((name.to_owned(), text.to_owned()));
        }
    }

    /// What the field `name` of a pane showed in the last frame: its text, or nothing when it was blank or not drawn. For tests and `ui.inspect`.
    pub fn pane_field_text(&self, name: &str) -> Option<&str> {
        // The frame drawn last: while the dock draws a frame its fields are in `now`, and when the frame is done they are the last drawn.
        let fields = &self.ui.panes.fields;
        let drawn = if fields.now.is_empty() { &fields.last } else { &fields.now };
        drawn.iter().find(|(n, _)| n == name).map(|(_, text)| text.as_str())
    }

    /// The words under the field `name`, if its last value was refused. For tests.
    pub fn pane_field_refusal(&self, name: &str) -> Option<&str> {
        self.ui.panes.fields.error.as_ref().filter(|r| r.field == name).map(|r| r.words.as_str())
    }
}

/// The id of the box of the field `name`, which is what takes the keyboard in it.
pub(super) fn field_id(name: &str) -> Id {
    Id::unique(("pane_field", name))
}

/// Whether an assistive program pressed a control in this frame without a pointer, on another accessibility node than the box `box_id`.
pub(crate) fn pressed_away_from(ctx: &egui::Context, box_id: Id) -> bool {
    let box_node = box_id.accesskit_id();
    ctx.input(|input| {
        input.events.iter().any(|event| {
            matches!(event, Event::AccessKitActionRequest(request)
                if request.action == Action::Click && request.target_tree == TreeId::ROOT && request.target_node != box_node)
        })
    })
}

/// A label in a column of the width every label of a pane has, so that the boxes, swatches and drop-downs of a pane line up. A longer label pushes its control along while
/// the control keeps [`NARROWEST_CONTROL`]; a label longer than that, as another language's can be in a narrow pane, breaks onto more lines like a
/// [`label_column_lines`].
pub(crate) fn label_column(ui: &mut Ui, t: &Tokens, label: &str, enabled: bool) {
    let room = (ui.available_width() - NARROWEST_CONTROL - ui.spacing().item_spacing.x).max(LABEL_W);
    let colour = if enabled { t.text } else { t.text_disabled };
    if ui.painter().layout_no_wrap(label.to_owned(), theme::font(size::LABEL), colour).size().x > room {
        return label_in_lines(ui, label, colour, room);
    }
    ui.allocate_ui_with_layout(vec2(LABEL_W, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_size(vec2(LABEL_W, 22.0));
        ui.label(egui::RichText::new(label).font(theme::font(size::LABEL)).color(colour));
    });
}

/// [`label_column`] for a label of any length, which the fields of a shape have: it breaks at spaces onto more lines in the
/// same column, [`LABEL_LINES`] at most, and then ends in an ellipsis. The tip of the field holds the whole label.
pub(crate) fn label_column_lines(ui: &mut Ui, t: &Tokens, label: &str, enabled: bool) {
    label_in_lines(ui, label, if enabled { t.text } else { t.text_disabled }, LABEL_W);
}

/// `label` in a column `width` wide: it breaks at spaces onto more lines, [`LABEL_LINES`] at most, and then ends in an ellipsis, with the whole label as its tip.
fn label_in_lines(ui: &mut Ui, label: &str, colour: egui::Color32, width: f32) {
    ui.allocate_ui_with_layout(vec2(width, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_size(vec2(LABEL_W, 22.0));
        let mut job = egui::text::LayoutJob::simple(label.to_owned(), theme::font(size::LABEL), colour, width);
        job.wrap.max_rows = LABEL_LINES;
        job.break_on_newline = false;
        ui.add(egui::Label::new(job).wrap());
    });
}

/// Selects the whole of the text of the box `id`, which holds `chars` characters.
fn select_all(ctx: &egui::Context, id: Id, chars: usize) {
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(chars))));
    state.store(ctx, id);
}
