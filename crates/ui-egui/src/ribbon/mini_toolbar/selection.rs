//! The text strip that comes by itself: words selected by a drag, a double click or a triple click in the open text
//! show it with no menu, `DELAY` after the button came up, wherever the pointer goes meanwhile. It covers none of the selected words, takes no key from the box, and
//! goes when a person types, presses elsewhere or presses Escape. A selection made with the keyboard, or with Shift and a click, brings none. File, Options, General, Show Mini
//! Toolbar on selection turns it off.

use std::time::Duration;

use egui::{Context, Event, ImeEvent, LayerId, Order, PointerButton, Pos2};

use super::{MenuNow, Open, place, strip_size};
use crate::app::DiacraftApp;
use crate::edit::text_area_id;
use crate::host::typed_keys::is_modifier_key;

/// The pointer goes this far from its press, in points, before what it selected counts as selected by a drag: egui's own click slop.
const DRAGGED: f32 = 6.0;

/// The seconds between the button coming up and the strip.
const DELAY: f64 = 0.2;

/// What the pointer has done in the open text, while the strip waits.
#[derive(Default)]
pub(super) struct Words {
    /// Where the primary button went down on the text box, until it is let go.
    pressed: Option<Pos2>,
    waiting: Option<Waiting>,
}

/// The button came up after a press on the box of shape `text` that was a drag, a double click or a triple click, at `since` in the pass `pass`. `range` is what the box had selected in the
/// first pass after that one: by then the box has the selection the click made, which the pass of the release may not yet have.
struct Waiting {
    text: u32,
    since: f64,
    pass: u64,
    range: Option<(usize, usize)>,
}

/// What one frame says of the pointer.
struct Frame {
    /// A button went down.
    down: bool,
    pressed: bool,
    released: bool,
    /// The release ends a double or a triple click, with no Shift held.
    several: bool,
    at: Option<Pos2>,
    time: f64,
}

impl DiacraftApp {
    /// Show Mini Toolbar on selection (File, Options, General; `window.miniToolbarOnSelection`): the person's setting, or this window's own for a window with no settings.
    pub(crate) fn mini_on_selection(&self) -> bool {
        self.prefs().map_or(!self.ui.no_profile.mini_selection_off, |profile| profile.get().interface.mini_toolbar_on_selection)
    }

    /// Sets [`DiacraftApp::mini_on_selection`].
    pub(crate) fn set_mini_on_selection(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.mini_toolbar_on_selection = on);
            }
            None => self.ui.no_profile.mini_selection_off = !on,
        }
        if !on {
            self.ui.mini.words = Words::default();
        }
    }

    /// Whether the strip that is open came by itself: it takes no key from the box.
    pub(crate) fn mini_is_quiet(&self) -> bool {
        self.ui.mini.open.as_ref().is_some_and(|open| open.quiet)
    }

    /// Whether this frame typed into the open text: a key, words or a composition, with no other text field holding the keyboard (the strip's own font and size boxes among them).
    pub(super) fn mini_typed(&self, ctx: &Context) -> bool {
        let elsewhere = ctx.text_edit_focused() && ctx.memory(|memory| memory.focused()) != self.text_box_field();
        !elsewhere && ctx.input(|i| i.events.iter().any(typed))
    }

    /// Follows the pointer over the open text, and opens the strip [`DELAY`] after a release that selected words.
    pub(super) fn mini_watch_words(&mut self, ctx: &Context, now: &MenuNow) {
        // While the painter works in the text, what the pointer selects is painted and brings no strip.
        if !self.mini_on_selection() || self.presenting() || self.is_modal_open() || self.painter_words_on() {
            self.ui.mini.words = Words::default();
            return;
        }
        let frame = ctx.input(|i| Frame {
            down: i.pointer.any_pressed(),
            pressed: i.pointer.primary_pressed(),
            released: i.pointer.primary_released(),
            several: !i.modifiers.shift
                && (i.pointer.button_double_clicked(PointerButton::Primary) || i.pointer.button_triple_clicked(PointerButton::Primary)),
            at: i.pointer.interact_pos(),
            time: i.time,
        });
        self.mini_follow_press(ctx, &frame);
        self.mini_wait_after_release(ctx, &frame, now);
    }

    /// A press ends a wait. A release, after a press on the box that dragged or that ends a double or a triple click, starts one.
    fn mini_follow_press(&mut self, ctx: &Context, frame: &Frame) {
        let on_box = |at: Pos2| ctx.layer_id_at(at) == Some(LayerId::new(Order::Foreground, text_area_id()));
        let text = self.open_box_id();
        let state = &mut self.ui.mini.words;
        if frame.down {
            state.waiting = None;
        }
        if frame.pressed {
            state.pressed = frame.at.filter(|at| on_box(*at));
        }
        if !frame.released {
            return;
        }
        let selects = |&(from, to): &(Pos2, Pos2)| from.distance(to) > DRAGGED || frame.several;
        state.waiting = state.pressed.take().zip(frame.at).filter(selects).and(text).map(|text| Waiting {
            text,
            since: frame.time,
            pass: ctx.cumulative_pass_nr(),
            range: None,
        });
    }

    /// Waits for [`DELAY`] after the release, while the box keeps the words the click selected and nothing is typed, and then opens the strip.
    fn mini_wait_after_release(&mut self, ctx: &Context, frame: &Frame, now: &MenuNow) {
        let typed = self.mini_typed(ctx);
        let words = self.open_box_id().zip(self.box_selection()).filter(|(_, (from, to))| from < to);
        let pass = ctx.cumulative_pass_nr();
        let Some(waiting) = self.ui.mini.words.waiting.as_mut() else { return };
        let selected = words.filter(|(text, _)| *text == waiting.text).map(|(_, range)| range);
        let later = pass > waiting.pass;
        if later {
            waiting.range = waiting.range.or(selected);
        }
        if typed || (later && (selected.is_none() || selected != waiting.range)) {
            self.ui.mini.words.waiting = None;
            return;
        }
        let left = waiting.since + DELAY - frame.time;
        if left > 0.0 {
            ctx.request_repaint_after(Duration::from_secs_f64(left.min(DELAY)));
            return;
        }
        self.ui.mini.words.waiting = None;
        if self.ui.mini.open.is_none() && !egui::Popup::is_any_open(ctx) {
            self.mini_open_over_words(ctx, now);
        }
    }

    /// Opens the strip above the words selected, or below them, with no menu; nothing where it would cover them.
    fn mini_open_over_words(&mut self, ctx: &Context, now: &MenuNow) {
        let Some(words) = self.box_selected_rows() else { return };
        let seen = self.mini_sees(&now.cx);
        let size = strip_size(ctx, seen.table());
        let Some(at) = place::over_words(ctx.content_rect(), words, size) else { return };
        self.ui.mini.shut = false;
        self.ui.mini.keys.clear();
        self.ui.mini.open = Some(Open {
            age: 1,
            last_pass: ctx.cumulative_pass_nr(),
            menu_up: false,
            seen,
            at: Some(at),
            moved: None,
            drawn: None,
            finger: false,
            quiet: true,
            painted: false,
            adopt: false,
        });
        ctx.request_repaint();
    }
}

/// Whether `event` types into a text: a key, words, a paste, a cut or a composition.
fn typed(event: &Event) -> bool {
    match event {
        Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(ImeEvent::Commit(_)) => true,
        Event::Ime(ImeEvent::Preedit { text, .. }) => !text.is_empty(),
        Event::Key { key, pressed: true, .. } => !is_modifier_key(*key),
        _ => false,
    }
}
