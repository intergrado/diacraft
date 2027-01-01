//! The phases of `draw_text_box`: the box's menu and layout, its keyboard, its look and the words to mark.

mod painter_words;
mod rich_paste;
mod selected_rows;

use std::sync::Arc;

use diacraft_engine::draw::MAX_TEXT_CHARS;
use egui::text::{CCursor, CCursorRange, LayoutJob};
use egui::{Context, Event, FontId, Frame, Id, Key, Margin, Order, Rect, Stroke, TextBuffer, TextEdit, Ui, vec2};

use super::super::bidi_text::{self, EditorLook};
use super::super::text_copy::{self, Asked, Taken, Watch};
use super::super::text_menu;
use super::super::text_view::{self, Source, Target};
use super::chips::field_chips;
use super::corrections::undo_a_raise;
use super::spelling::{follow_menu_asking, loading_line, undoes};
use super::{Shown, TextEditing, finite_rect, galley_is_finite, shows_caret, text_field_id};
use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::edit::geom::P;
use crate::window::theme::{Tokens, size};

/// What one drawing of the text box carries from one phase to the next.
pub(super) struct TextBoxState {
    menu_up: bool,
    in_a_menu: bool,
    by_finger: bool,
    t: Tokens,
    target: Target,
    field: Id,
    handed: Option<Event>,
    review: bool,
    block: Rect,
    /// The block with the lines that stand out of it at its sides: where the text edit is.
    reach: Rect,
    look: Option<EditorLook>,
    other_text_field: bool,
    first_frame: bool,
    watch: Option<Watch>,
    ppi: f32,
    pressed_at: Option<(usize, usize)>,
    taken: Option<Taken>,
    /// A copy or a cut of a box whose selection is its fields alone, which egui copies nothing of.
    whole_copy: Option<Asked>,
    shown_rect: Option<Rect>,
    chips: Vec<Rect>,
    /// Whether the box took a change of its text in this frame.
    changed: bool,
    /// Where a paste of this frame goes in the box, before the box takes it.
    pasting_at: Option<usize>,
}

impl DiacraftApp {
    /// What the box needs of this frame before it is drawn: the menus that are up, the input by finger, the tokens and the edit's target and field; `None` when no words
    /// are being edited. A menu a KeyTip opened has the keyboard while it is open, for its arrows (`keytips.rs`), and so do the menu of the words and the mini toolbar.
    pub(super) fn text_box_start(&self, ctx: &Context) -> Option<TextBoxState> {
        let menu_up = self.text_menu_up(ctx);
        let in_a_menu = self.keytips_in_menu() || menu_up || self.mini_has_focus(ctx);
        let by_finger = self.ui.touch.in_use();
        let t = Tokens::get(ctx);
        let editing = self.ui.edit.text.as_ref()?;
        let target = editing.target();
        let field = text_field_id(editing.id);
        Some(TextBoxState {
            menu_up,
            in_a_menu,
            by_finger,
            t,
            target,
            field,
            handed: None,
            review: false,
            block: Rect::NOTHING,
            reach: Rect::NOTHING,
            look: None,
            other_text_field: false,
            first_frame: false,
            watch: None,
            ppi: 0.0,
            pressed_at: None,
            taken: None,
            whole_copy: None,
            shown_rect: None,
            chips: Vec::new(),
            changed: false,
            pasting_at: None,
        })
    }

    /// Lays out the block of the words and puts into `state` what the box is drawn with. It hands the box the event of a Home > Copy or Cut that asked, before anything
    /// here reads the input (`text_copy.rs`).
    pub(super) fn text_box_prepare(&mut self, ctx: &Context, cx: &Cx, bounds: (P, P), state: &mut TextBoxState) {
        let field = state.field;
        let target = state.target;
        let Some(editing) = self.ui.edit.text.as_mut() else { return };
        let handed = editing.asked.take().map(|asked| asked.hand_over(ctx, field, editing.selection));
        let review = editing.review;
        if !review && !editing.fresh && ctx.input(|i| shows_caret(i, editing.rect)) {
            editing.armed = true;
        }
        let fallback = finite_rect(Rect::from_two_pos(cx.screen_at(bounds.0), cx.screen_at(bounds.1)), cx.area);
        let source = Source { session: &self.session, fonts: self.ui.format.shared.as_ref(), generation: self.ui.generation };
        let placed = self.ui.edit.text_canvas.lay_out(&source, target, editing.typed.changes());
        let (block, reach) =
            placed.map_or((fallback, fallback), |placed| (finite_rect(placed.block(cx), cx.area), finite_rect(placed.text_area(cx), cx.area)));
        let look = editing.look;
        state.handed = handed;
        state.review = review;
        state.block = block;
        state.reach = reach;
        state.look = look;
    }

    /// Gives the box the keyboard, or takes it while a menu is up or the words are only read, and sets the selection of a box just opened, which `state.first_frame`
    /// then says. egui leaves a caret in a box that loses the keyboard: the words selected are given back to it.
    pub(super) fn text_box_focus_and_fresh(&mut self, ctx: &Context, state: &mut TextBoxState) {
        let Some(editing) = self.ui.edit.text.as_mut() else { return };
        let (field, menu_up, review, other_text_field, in_a_menu) =
            (state.field, state.menu_up, state.review, state.other_text_field, state.in_a_menu);
        if !editing.fresh
            && !ctx.memory(|m| m.has_focus(field))
            && let Some(kept) = editing.selection
        {
            text_menu::select_again(ctx, field, kept);
        }
        ctx.memory_mut(|m| {
            if menu_up || review {
                m.surrender_focus(field);
            } else if m.focused() != Some(field) && !other_text_field && !in_a_menu {
                m.request_focus(field);
            }
        });
        let first_frame = editing.fresh;
        if editing.fresh {
            // A box that opens starts its own undo history: what an earlier box of this shape could take back is a step of the drawing now.
            let mut text_state = egui::text_edit::TextEditState::default();
            let range = match editing.initial {
                Some((from, to)) => CCursorRange::two(CCursor::new(from), CCursor::new(to)),
                None => CCursorRange::select_all_str(&editing.text),
            };
            let [from, to] = range.sorted_cursors();
            editing.selection = Some((from.index.0, to.index.0));
            text_state.cursor.set_char_range(Some(range));
            text_state.store(ctx, field);
            editing.fresh = false;
        }
        state.first_frame = first_frame;
    }

    /// Home and End go to the first and the last character of the row, whichever side of it each is on (`bidi_text.rs`). Ctrl+Z takes back a correction that only raised letters.
    pub(super) fn text_box_home_end(&mut self, ctx: &Context, state: &TextBoxState) {
        let Some(editing) = self.ui.edit.text.as_mut() else { return };
        let (field, look) = (state.field, state.look);
        if let (Some(_), Some(shown)) = (look, editing.shown.as_ref()) {
            bidi_text::logical_home_and_end(ctx, field, &shown.galley);
        }
        follow_menu_asking(ctx, editing);
        undo_a_raise(ctx, field, editing);
    }

    /// A copy or a cut of the box's characters gives the system clipboard their rich form too (`text_copy.rs`), a new box's as well, and a paste into the box
    /// takes the formats of its words (`rich_paste.rs`).
    pub(super) fn text_box_watch(&mut self, ctx: &Context, cx: &Cx, state: &mut TextBoxState) {
        state.pasting_at = self.paste_place(ctx);
        // The drawing the picture is made from holds the characters of the box as the frame finds them.
        let drawn = self.ui.edit.text_canvas.placed().map(|placed| (Arc::clone(&placed.doc), placed.shape));
        let Some(editing) = self.ui.edit.text.as_mut() else { return };
        let watch = Watch::of(ctx, &editing.text, drawn);
        // egui copies nothing from a box with no characters: where the fields are what is selected, the window copies them.
        let whole_copy = (!state.other_text_field && editing.selects_only_fields()).then(|| Asked::of_the_frame(ctx)).flatten();
        let ppi = cx.view.scale() as f32;
        let shown = editing.shown.as_ref().map(|shown| (&*shown.galley, shown.at));
        let pressed_at = text_menu::selection_after_right_press(ctx, editing.rect, shown, editing.selection);
        state.watch = watch;
        state.whole_copy = whole_copy;
        state.ppi = ppi;
        state.pressed_at = pressed_at;
    }

    /// Draws the box in its own area over the block, and puts into `state` where it was drawn, its field chips and what a copy took. The reading view stands under the
    /// Spelling window's card, which is in the foreground.
    pub(super) fn text_box_area(&mut self, ctx: &Context, cx: &Cx, state: &mut TextBoxState) {
        let (label, cell_box) = (self.text_box_label(), self.is_cell_box());
        let Some(editing) = self.ui.edit.text.as_mut() else { return };
        let canvas = &mut self.ui.edit.text_canvas;
        let source = Source { session: &self.session, fonts: self.ui.format.shared.as_ref(), generation: self.ui.generation };
        let order = if state.review { Order::Middle } else { Order::Foreground };
        egui::Area::new(text_menu::text_area_id()).order(order).fixed_pos(state.reach.left_top()).constrain(false).fade_in(false).show(ctx, |ui| {
            ui.set_clip_rect(cx.area);
            let width = state.reach.width().max(1.0);
            ui.set_min_width(width);
            ui.set_max_width(width);
            // egui paints the teal caret. The canvas paints the selection under the letters.
            let visuals = ui.visuals_mut();
            visuals.text_cursor.stroke = text_view::caret_stroke(&state.t, editing.armed);
            visuals.selection.bg_fill = state.t.control_idle_fill;
            visuals.selection.stroke = Stroke::NONE;
            let mut light: Arc<[bool]> = Arc::from(Vec::new());
            let undoing = ctx.input(|i| i.events.iter().any(undoes));
            let out = {
                let typed = &mut editing.typed;
                let mut layouter = |ui: &Ui, text: &dyn TextBuffer, wrap_width: f32| {
                    // egui lays the text out after each change of a frame, and before it says where the cursor went.
                    typed.step(text.as_str(), undoing);
                    if let Some(placed) = canvas.lay_out(&source, state.target, typed.changes()) {
                        let layout = text_view::galley(ui, text.as_str(), placed, state.look.as_ref(), state.ppi, state.t.control_idle_fill);
                        if galley_is_finite(&layout.galley) {
                            light = layout.light;
                            return layout.galley;
                        }
                    }
                    // A block that cannot be laid out: egui's own layout, seen.
                    ui.fonts_mut(|fonts| {
                        fonts.layout_job(LayoutJob::simple(text.as_str().to_owned(), FontId::proportional(size::LABEL), state.t.text, wrap_width))
                    })
                };
                TextEdit::multiline(&mut editing.text)
                    .id(state.field)
                    .frame(Frame::NONE)
                    .margin(Margin::ZERO)
                    .desired_width(width)
                    .desired_rows(1)
                    .char_limit(MAX_TEXT_CHARS)
                    // Tab in a cell of a table goes to the next cell, and the box keeps the keyboard until then.
                    .lock_focus(cell_box)
                    .interactive(!state.review)
                    .layouter(&mut layouter)
                    .show(ui)
            };
            follow_typing(ui.ctx(), editing, out.state.cursor.char_range());
            state.changed = out.response.changed();
            state.taken = state.watch.take().and_then(|watch| watch.taken(ui.ctx(), &editing.text, out.cursor_range));
            // The frame that opens the box holds what opened it, which places no caret.
            if !state.other_text_field && !state.first_frame {
                follow_whole(ui.ctx(), editing, out.response.rect);
            }
            out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, &label));
            // (Kept when the box is not focused for a frame, as it is in the one where a press on the ribbon takes the keyboard.)
            if let Some(range) = out.cursor_range {
                editing.keep_selection(ui.ctx(), range);
            }
            if let Some((from, to)) = state.pressed_at {
                editing.keep_selection(ui.ctx(), CCursorRange::two(CCursor::new(from), CCursor::new(to)));
                text_menu::select_again(ui.ctx(), state.field, (from, to));
            }
            editing.proof.follow(&editing.text, editing.selection, !undoing);
            // The block as it stands with what the box holds now: a block sized from its text moves as it is typed into.
            let (after, reach) = canvas.placed().map_or((state.block, state.reach), |placed| {
                (finite_rect(placed.block(cx), state.block), finite_rect(placed.text_area(cx), state.reach))
            });
            if after != state.block || reach != state.reach {
                ui.ctx().request_repaint();
            }
            // Where the galley's own origin is: the text edit paints it at `galley_pos` less the left of the galley's rectangle.
            let origin = out.galley_pos - vec2(out.galley.rect.left(), 0.0) + (reach.left_top() - state.reach.left_top());
            let caret = out.cursor_range.map(|range| range.primary);
            if ui.is_sizing_pass()
                && editing.armed
                && let Some(caret) = caret
            {
                paint_first_caret(ui, cx.area, out.galley.pos_from_cursor(caret).translate(origin.to_vec2()));
            }
            editing.shown = Some(Shown { galley: Arc::clone(&out.galley), at: origin, caret, light });
            crate::test_support::edit::text_block_drawn(&out.galley, after);
            ui.add_space(4.0);
            state.chips = field_chips(ui, &state.t, &editing.fields);
            loading_line(ui, &state.t, &editing.proof);
            state.shown_rect = Some(ui.min_rect().union(reach).expand2(vec2(4.0, 2.0)));
        });
        editing.rect = state.shown_rect;
    }

    /// Puts right what the person typed in this frame (`corrections.rs`), now that the box has taken it and before its picture is made. The reading view takes no typing.
    pub(super) fn text_box_correct(&mut self, ctx: &Context, state: &TextBoxState) {
        if state.changed && !state.review {
            self.correct_typed(ctx, state.field);
        }
    }

    /// Ends the box's frame: notes where it and its field chips are, hands a copy's words to the clipboard and marks the words for Spelling. The words to mark are of
    /// the drawing as it will be once what the box holds now is sent: the one the letters are drawn from.
    pub(super) fn text_box_finish(&mut self, ctx: &Context, state: &mut TextBoxState) {
        let (target, field, by_finger, first_frame, block) = (state.target, state.field, state.by_finger, state.first_frame, state.block);
        let handed = state.handed.take();
        let drawn = {
            let Some(editing) = self.ui.edit.text.as_mut() else { return };
            let source = Source { session: &self.session, fonts: self.ui.format.shared.as_ref(), generation: self.ui.generation };
            self.ui.edit.text_canvas.lay_out(&source, target, editing.typed.changes()).map(|placed| (Arc::clone(&placed.doc), placed.shape))
        };
        text_copy::take_back(ctx, handed);
        // The reading view takes no typing, so it asks for no keyboard.
        if first_frame && by_finger && !state.review {
            crate::canvas::touch::hold_keyboard(ctx, field, block);
        }
        if let Some(rect) = state.shown_rect {
            self.note("shape.text", rect, true);
        }
        let chips = std::mem::take(&mut state.chips);
        for (n, rect) in chips.into_iter().enumerate() {
            self.note(format!("shape.text.field.{n}"), rect, false);
        }
        if let Some(taken) = state.taken.take() {
            self.copy_label_text(ctx, &taken);
        }
        if let Some(from) = state.pasting_at.filter(|_| state.changed) {
            self.ask_paste_formats(ctx, from);
        }
        self.apply_paste_formats(ctx);
        self.mark_the_text(ctx, drawn);
        // A cut of the fields opens the box again over what is left, and so does a paint of the Format Painter over the words.
        if let Some(asked) = state.whole_copy.take() {
            self.copy_the_fields(ctx, asked);
        }
        self.painter_words_input(ctx);
    }
}

/// Says in `state` whether another text field has the keyboard. The box has the keyboard for as long as it is open (an area's first frame is a sizing pass that cannot
/// take it), unless another text field has it: the list of fonts has a box to type a name in, and the box would take the keyboard back.
pub(super) fn text_box_other_field(ctx: &Context, state: &mut TextBoxState) {
    let field = state.field;
    state.other_text_field = ctx.text_edit_focused() && ctx.memory(|m| m.focused()) != Some(field);
}

/// Brings what the text is made of up to date with the box, now that it is drawn and its `cursor` is known. Where that puts the letters typed elsewhere among letters like them than the
/// picture has them, the next frame draws them there.
fn follow_typing(ctx: &Context, editing: &mut TextEditing, cursor: Option<CCursorRange>) {
    // What a middle click pastes comes after the last layout.
    editing.typed.step(&editing.text, false);
    if editing.typed.settle(cursor.map(|range| range.primary.index.0)) {
        ctx.request_repaint();
    }
}

/// Follows whether the box's whole label is selected, which its characters cannot say where it holds none: Select All takes it, and a click in the text, a caret key or
/// typing ends it. A copy leaves it as it was.
fn follow_whole(ctx: &Context, editing: &mut TextEditing, within: Rect) {
    let was = editing.whole;
    editing.whole = ctx.input(|i| i.events.iter().any(selects_all) || (was && !shows_caret(i, Some(within))));
    if editing.whole != was {
        ctx.request_repaint();
    }
}

/// Whether `event` is the key that selects all in a text edit.
fn selects_all(event: &Event) -> bool {
    matches!(event, Event::Key { key: Key::A, pressed: true, modifiers, .. } if modifiers.command)
}

/// The area's first sizing pass hides its widgets: the insertion point at `rect` alone is painted on the area's layer until the text edit can paint it.
fn paint_first_caret(ui: &Ui, area: Rect, rect: Rect) {
    let painter = ui.ctx().layer_painter(ui.layer_id()).with_clip_rect(area);
    egui::text_selection::visuals::paint_text_cursor(ui, &painter, rect, 0.0);
}
