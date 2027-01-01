//! The Format Painter over the open text (`docs/commands/format.md`): the look of its characters, and the words the pointer or the keys select to paint.
//! A click paints the word under the pointer once no second click can follow, a drag or a double or triple click what it selected, and Shift with the arrows what is
//! selected when the keys are let go.

use diacraft_engine::formatting::{look_of_range, text_settings};
use diacraft_i18n::nc_;
use egui::text::{CCursor, Galley};
use egui::{Context, CursorIcon, Event, ImeEvent, Key, LayerId, Order, PointerButton, Pos2};
use serde_json::{Map, Value, json};

use super::super::storable;
use crate::app::DiacraftApp;
use crate::edit::text_area_id;
use crate::painter::Gesture;

/// A pointer that moved farther than this from its press, in points, has selected by a drag: egui's own click slop.
const DRAGGED: f32 = 6.0;

/// What one frame says of the pointer, for the painter.
struct Pointer {
    pressed: bool,
    released: bool,
    at: Option<Pos2>,
    shift: bool,
    /// The release ends a double or a triple click.
    several: bool,
    time: f64,
    pass: u64,
}

impl DiacraftApp {
    /// The page and the shape of the open text the painter works in, the shape 0 for a new box; `None` with no box that is typed into.
    pub(crate) fn painter_box(&self) -> Option<(u32, u32)> {
        let editing = self.ui.edit.text.as_ref().filter(|editing| !editing.review)?;
        Some((editing.page, editing.id))
    }

    /// Whether the open text is a cell's of a table.
    pub(crate) fn table_cell_open(&self) -> bool {
        self.is_cell_box()
    }

    /// The letter keys of `text.format` that make characters look as the ones selected in the open text do, of the first of them, and of the run before a caret as
    /// the ribbon shows it: `None` where the text cannot be read.
    pub(crate) fn painter_words_look(&mut self) -> Option<Map<String, Value>> {
        let (from, to) = self.box_selection().unwrap_or_default();
        let total = self.ui.edit.text.as_ref()?.text.chars().count();
        let at = if from < to { from } else { from.saturating_sub(1) };
        let start = at.min(total.saturating_sub(1));
        let end = if total == 0 { 0 } else { start.saturating_add(1) };
        // The drawing the picture of the box is made from holds what was typed.
        let boxed = self.open_box_drawing()?;
        let look = look_of_range(&boxed.doc, boxed.page, &[boxed.shape], start, end).ok()?.look;
        let set = text_settings(&boxed.doc, boxed.page, &[boxed.shape], Some(start)).ok()?.into_iter().next()?;
        let round = |n: f64| (n * 1.0e6).round() / 1.0e6;
        let mut format = diacraft_engine::json_object(
            [
                ("size", json!(round(look.size))),
                ("bold", json!(look.bold)),
                ("italic", json!(look.italic)),
                ("underline", json!(look.underline)),
                ("double_underline", json!(look.double_underline)),
                ("strike", json!(look.strike)),
                ("double_strike", json!(look.double_strike)),
                ("color", json!(look.color.hex())),
                ("case", json!(look.case.word())),
                ("position", json!(look.position.word())),
                ("transparency", json!(round(set.transparency))),
                ("scale", json!(round(set.scale))),
                ("spacing", json!(round(set.spacing))),
            ]
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value)),
        );
        if let Some(font) = look.font {
            format.insert("font".to_owned(), json!(font));
        }
        Some(format)
    }

    /// Follows the pointer and the keys over the open text while the painter is on, and paints what they select when they are let go.
    pub(super) fn painter_words_input(&mut self, ctx: &Context) {
        if !self.painter_words_on() {
            return;
        }
        let pointer = read_pointer(ctx);
        self.painter_words_press(ctx, &pointer);
        self.painter_words_keys(ctx);
        self.painter_words_let_go(ctx, &pointer);
        // The pointer over the text shows what it shows on the page: the text edit set its own before.
        if ctx.input(|i| i.pointer.latest_pos()).is_some_and(|at| on_the_box(ctx, at)) {
            ctx.set_cursor_icon(CursorIcon::Copy);
        }
    }

    fn gesture(&mut self) -> Option<&mut Gesture> {
        self.ui.edit.painter.as_mut().and_then(|painter| painter.words.as_mut()).map(|words| &mut words.gesture)
    }

    /// A press on the text, and its release.
    fn painter_words_press(&mut self, ctx: &Context, pointer: &Pointer) {
        let on_text = pointer.at.is_some_and(|at| on_the_box(ctx, at) && self.text_box_rect().is_some_and(|rect| rect.contains(at)));
        let Some(gesture) = self.gesture() else { return };
        if pointer.pressed && on_text {
            *gesture = Gesture::Pressed { at: pointer.at.unwrap_or_default(), shift: pointer.shift };
        }
        if pointer.released
            && let Gesture::Pressed { at, shift } = *gesture
        {
            let dragged = shift || pointer.at.is_some_and(|end| at.distance(end) > DRAGGED);
            *gesture = Gesture::Released { at, time: pointer.time, pass: pointer.pass, dragged, several: pointer.several };
        }
    }

    /// Keys that select: Shift with an arrow, Home, End or a page key, and Ctrl+A. Typing takes the wait back.
    fn painter_words_keys(&mut self, ctx: &Context) {
        if ctx.memory(|memory| memory.focused()) != self.text_box_field() {
            return;
        }
        let (selects, typed) = ctx.input(|i| (i.events.iter().any(selects_by_keys), i.events.iter().any(types)));
        let Some(gesture) = self.gesture() else { return };
        if typed {
            *gesture = Gesture::Idle;
        } else if selects {
            *gesture = Gesture::Keys;
        }
    }

    /// Paints what the gesture selected once it is over: a drag in the pass after the release, a click once the time for a second one is past, and the keys once Shift,
    /// Ctrl and Command are up with no key of a selection held.
    fn painter_words_let_go(&mut self, ctx: &Context, pointer: &Pointer) {
        let held = ctx.input(|i| i.modifiers.shift || i.modifiers.command || i.modifiers.ctrl || i.keys_down.iter().any(|key| is_selecting(*key)));
        let delay = ctx.options(|options| options.input_options.max_double_click_delay);
        let Some(gesture) = self.gesture() else { return };
        let click = match *gesture {
            Gesture::Released { at, time, pass, dragged, several } => {
                let left = time + delay - pointer.time;
                if dragged && pointer.pass <= pass {
                    ctx.request_repaint();
                    return;
                }
                if !dragged && left > 0.0 {
                    ctx.request_repaint_after(std::time::Duration::from_secs_f64(left.min(delay)));
                    return;
                }
                (!dragged && !several).then_some(at)
            }
            Gesture::Keys if !held => None,
            _ => return,
        };
        *gesture = Gesture::Idle;
        let range = match click {
            Some(at) => self.word_under(at),
            None => self.box_selection().filter(|(from, to)| from < to),
        };
        if let Some((from, to)) = range {
            self.paint_words(from, to);
        }
    }

    /// The word of the open text under the screen point `at`, `None` on white space and past the end of a row.
    fn word_under(&self, at: Pos2) -> Option<(usize, usize)> {
        let shown = self.ui.edit.text.as_ref()?.shown.as_ref()?;
        let at = at - shown.at.to_vec2();
        word_at(&shown.galley, at)
    }

    /// Gives the characters `from..to` of the open text the look the painter holds, as one step, the way Bold goes in the open box.
    fn paint_words(&mut self, from: usize, to: usize) {
        let Some(painter) = self.ui.edit.painter.as_ref() else { return };
        let Some(words) = painter.words.as_ref() else { return };
        let (mut params, keep) = (words.format.clone(), painter.keeps());
        params.insert("label".to_owned(), json!(nc_!("command", "Paste Format")));
        let Some(editing) = self.ui.edit.text.as_mut() else { return };
        // The range counts the characters the shape holds once what was typed is sent.
        let stored = |n: usize| match editing.new {
            Some(_) => n,
            None => storable(&editing.text.chars().take(n).collect::<String>()).chars().count(),
        };
        let range = (stored(from), stored(to));
        if range.0 >= range.1 {
            return;
        }
        editing.selection = Some(range);
        match self.format_text(&params) {
            Ok(()) => {
                if !keep {
                    self.ui.edit.painter = None;
                }
                self.mini_painted();
            }
            Err(e) => self.say_failure(&e),
        }
    }
}

fn read_pointer(ctx: &Context) -> Pointer {
    let pass = ctx.cumulative_pass_nr();
    ctx.input(|i| Pointer {
        pressed: i.pointer.primary_pressed(),
        released: i.pointer.primary_released(),
        at: i.pointer.interact_pos(),
        shift: crate::edit::held_keys(i).shift,
        several: i.pointer.button_double_clicked(PointerButton::Primary) || i.pointer.button_triple_clicked(PointerButton::Primary),
        time: i.time,
        pass,
    })
}

/// Whether the screen point `at` is on the open text's own layer, not on the ribbon, a menu or the mini toolbar.
fn on_the_box(ctx: &Context, at: Pos2) -> bool {
    ctx.layer_id_at(at) == Some(LayerId::new(Order::Foreground, text_area_id()))
}

fn is_selecting(key: Key) -> bool {
    matches!(key, Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown | Key::Home | Key::End | Key::PageUp | Key::PageDown | Key::A)
}

/// Whether `event` selects characters with the keyboard.
fn selects_by_keys(event: &Event) -> bool {
    let Event::Key { key, pressed: true, modifiers, .. } = event else { return false };
    (modifiers.shift && is_selecting(*key) && *key != Key::A) || (modifiers.command && *key == Key::A)
}

/// Whether `event` writes into the text.
fn types(event: &Event) -> bool {
    matches!(event, Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(ImeEvent::Commit(_)))
}

/// The word of `galley` under the point `at` of its own coordinates, `None` on white space and where no character stands there.
fn word_at(galley: &Galley, at: Pos2) -> Option<(usize, usize)> {
    let text = galley.text();
    let count = text.chars().count();
    let near = galley.cursor_from_pos(at.to_vec2()).index.0;
    let index = [near.checked_sub(1), Some(near)].into_iter().flatten().find(|k| *k < count && covers(galley, *k, at))?;
    if text.chars().nth(index).is_none_or(char::is_whitespace) {
        return None;
    }
    let from = egui::text_selection::text_cursor_state::ccursor_previous_word(text, CCursor::new(index.saturating_add(1)));
    let to = egui::text_selection::text_cursor_state::ccursor_next_word(text, CCursor::new(index));
    Some((from.index.0, to.index.0))
}

/// Whether the character `index` of `galley` stands under `at`.
fn covers(galley: &Galley, index: usize, at: Pos2) -> bool {
    let mut before = CCursor::new(index);
    before.prefer_next_row = true;
    let (from, to) = (galley.pos_from_cursor(before), galley.pos_from_cursor(CCursor::new(index.saturating_add(1))));
    (from.top() - to.top()).abs() < 0.5
        && (from.top()..=from.bottom()).contains(&at.y)
        && (from.left().min(to.left())..=from.right().max(to.right())).contains(&at.x)
}
